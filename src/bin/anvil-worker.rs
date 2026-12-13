//! Fixed synthetic protocol over a systemd-accepted Unix socket.
//! No path, command, upload, or untrusted payload is accepted.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    net::TcpListener,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use anvil::admission::{MIB, WORKER_MEMORY, WORKSPACE_LIMIT, filesystem_bytes};
use anyhow::{Context, Result, bail, ensure};

const WORKSPACE: &str = "/mnt";
const LOCK: &str = "/run/anvil-worker.lock";
const READY: u8 = b'Y';
const SUCCESS: u8 = 200;
const CANCELED: u8 = 201;
const FAILED: u8 = 202;
const DISK_LIMIT: u8 = 203;

fn verify_isolation() -> Result<()> {
    let cgroups = fs::read_to_string("/proc/self/cgroup")?;
    let relative = cgroups
        .lines()
        .find_map(|line| line.strip_prefix("0::/"))
        .filter(|path| !path.is_empty())
        .context("dedicated cgroup v2 is required")?;
    let group = Path::new("/sys/fs/cgroup").join(relative);
    let read = |name| -> Result<u64> { Ok(fs::read_to_string(group.join(name))?.trim().parse()?) };
    let memory = read("memory.max")?;
    let tasks = read("pids.max")?;
    ensure!(
        memory > 0 && memory <= WORKER_MEMORY,
        "unsafe memory ceiling"
    );
    ensure!(
        read("memory.swap.max")? == 0,
        "worker swap must be disabled"
    );
    ensure!(tasks > 0 && tasks <= 8, "unsafe task ceiling");
    let cpu = fs::read_to_string(group.join("cpu.max"))?;
    let mut fields = cpu.split_whitespace();
    let quota: u64 = fields.next().context("missing CPU quota")?.parse()?;
    let period: u64 = fields.next().context("missing CPU period")?.parse()?;
    ensure!(
        quota > 0 && period > 0 && quota <= period.saturating_mul(2),
        "unsafe CPU ceiling"
    );

    let mounts = fs::read_to_string("/proc/self/mountinfo")?;
    let tmpfs = mounts.lines().any(|line| {
        line.split_whitespace().nth(4) == Some(WORKSPACE)
            && line
                .split_once(" - ")
                .is_some_and(|(_, rest)| rest.split_whitespace().next() == Some("tmpfs"))
    });
    ensure!(tmpfs, "bounded private tmpfs workspace is required");
    let capacity = filesystem_bytes(Path::new(WORKSPACE), "size")?;
    ensure!(
        capacity > 0 && capacity <= WORKSPACE_LIMIT,
        "unsafe workspace capacity"
    );
    ensure!(
        TcpListener::bind(("127.0.0.1", 0)).is_err(),
        "IP socket isolation is not enforced"
    );
    Ok(())
}

fn send(byte: u8) -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(&[byte])?;
    out.flush()
}

fn run_synthetic() -> Result<u8> {
    let cancel = Arc::new(AtomicBool::new(false));
    let signal = cancel.clone();
    thread::spawn(move || {
        let mut byte = [0];
        // Either a cancellation byte or loss of the coordinator stops work.
        let _ = io::stdin().read_exact(&mut byte);
        signal.store(true, Ordering::Release);
    });

    let path = Path::new(WORKSPACE).join("synthetic.bin");
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    let result = (|| -> Result<u8> {
        let block = vec![0x5a; MIB as usize];
        for step in 1..=16 {
            if cancel.load(Ordering::Acquire) {
                return Ok(CANCELED);
            }
            file.write_all(&block)?;
            send(step * 6)?;
            thread::sleep(Duration::from_millis(500));
        }
        Ok(if cancel.load(Ordering::Acquire) {
            CANCELED
        } else {
            SUCCESS
        })
    })();
    drop(file);
    fs::remove_file(path)?;
    result
}

fn disk_probe() -> Result<u8> {
    let path = Path::new(WORKSPACE).join("disk-pressure.bin");
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    let block = vec![0x33; MIB as usize];
    let mut result = FAILED;
    for _ in 0..=64 {
        match file.write_all(&block) {
            Ok(()) => {}
            Err(error) if error.raw_os_error() == Some(28) => {
                result = DISK_LIMIT;
                break;
            }
            Err(error) => return Err(error.into()),
        }
    }
    drop(file);
    fs::remove_file(path)?;
    Ok(result)
}

fn memory_probe() -> Result<u8> {
    // CI-only protocol command, never routed from the HTTP API.
    // Touch and retain each allocation to trigger the actual cgroup ceiling.
    send(b'Z')?;
    let mut blocks = Vec::new();
    for _ in 0..320 {
        blocks.push(vec![0xa5; MIB as usize]);
        std::hint::black_box(&blocks);
    }
    Ok(FAILED)
}

fn main() -> Result<()> {
    // Independent kernel lock, held until process exit, supplements the
    // socket unit's MaxConnections=1 even if the socket unit is restarted.
    let lock = File::open(LOCK)?;
    lock.try_lock()
        .map_err(|error| anyhow::anyhow!("worker busy: {error}"))?;
    verify_isolation()?;
    send(READY)?;

    let mut command = [0];
    io::stdin().read_exact(&mut command)?;
    let outcome = match command[0] {
        b'P' => SUCCESS,
        b'R' => run_synthetic()?,
        b'D' => disk_probe()?,
        b'M' => memory_probe()?,
        _ => bail!("invalid worker command"),
    };
    send(outcome)?;
    Ok(())
}
