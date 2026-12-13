//! Exclusive on-demand synthetic coordinator. A successful worker probe
//! proves the previous worker released its independent kernel lock.

use std::{
    fs::File,
    io::{ErrorKind, Read, Write},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU8, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};

use crate::{
    admission,
    jobs::{JobStore, Lease, Outcome},
};

const DISABLED: u8 = 0;
const CHECKING: u8 = 1;
const READY: u8 = 2;
const RUNNING: u8 = 3;
const BLOCKED: u8 = 4;
const RECOVERING: u8 = 5;

#[derive(Clone)]
pub struct WorkerStatus(Arc<AtomicU8>);

impl WorkerStatus {
    pub fn new(enabled: bool) -> Self {
        Self(Arc::new(AtomicU8::new(if enabled {
            CHECKING
        } else {
            DISABLED
        })))
    }

    pub fn label(&self) -> &'static str {
        match self.0.load(Ordering::Acquire) {
            CHECKING => "checking",
            READY => "ready",
            RUNNING => "running",
            BLOCKED => "blocked",
            RECOVERING => "recovering",
            _ => "disabled",
        }
    }

    pub fn accepting(&self) -> bool {
        matches!(self.0.load(Ordering::Acquire), READY | RUNNING)
    }

    fn set(&self, status: u8) -> u8 {
        self.0.swap(status, Ordering::AcqRel)
    }
}

/// Keep this handle alive until the supervisor has stopped. A second web
/// process must not recover or drive the same database concurrently.
pub fn lock_owner(data_dir: &Path) -> Result<File> {
    let file = File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(data_dir.join("coordinator.lock"))?;
    file.try_lock()
        .map_err(|error| anyhow::anyhow!("another coordinator owns this instance: {error}"))?;
    Ok(file)
}

pub struct SupervisorHandle {
    pub stop: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

impl SupervisorHandle {
    pub fn shutdown(self) -> Result<()> {
        self.stop.store(true, Ordering::Release);
        self.thread
            .join()
            .map_err(|_| anyhow::anyhow!("coordinator thread panicked"))
    }
}

pub fn start(
    database: PathBuf,
    data_dir: PathBuf,
    socket: PathBuf,
    status: WorkerStatus,
) -> Result<SupervisorHandle> {
    let mut store = JobStore::open(&database)?;
    let stop = Arc::new(AtomicBool::new(false));
    let signal = stop.clone();
    let thread = thread::Builder::new()
        .name("anvil-coordinator".to_owned())
        .spawn(move || {
            while !signal.load(Ordering::Acquire) {
                let result = tick(&mut store, &socket, &status, &signal, || {
                    admission::admit(&data_dir)
                });
                if let Err(error) = result {
                    if status.set(BLOCKED) != BLOCKED {
                        tracing::warn!(%error, "coordinator blocked; no new work admitted");
                    }
                    thread::sleep(Duration::from_secs(1));
                } else {
                    thread::sleep(Duration::from_millis(250));
                }
            }
        })?;
    Ok(SupervisorHandle { stop, thread })
}

fn connect_ready(socket: &Path) -> Result<UnixStream> {
    let mut stream = UnixStream::connect(socket).context("connecting isolated worker")?;
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    let mut byte = [0];
    stream.read_exact(&mut byte)?;
    ensure!(byte[0] == b'Y', "worker did not verify isolation");
    Ok(stream)
}

fn probe(socket: &Path) -> Result<()> {
    let mut stream = connect_ready(socket)?;
    stream.write_all(b"P")?;
    let mut byte = [0];
    stream.read_exact(&mut byte)?;
    ensure!(byte[0] == 200, "worker probe failed");
    Ok(())
}

fn wait_for_cleanup(socket: &Path, stop: &AtomicBool) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(50);
    loop {
        if stop.load(Ordering::Acquire) {
            bail!("coordinator stopping; recovery lease retained");
        }
        if probe(socket).is_ok() {
            return Ok(());
        }
        if Instant::now() >= deadline {
            bail!("worker cleanup could not be verified; lease retained");
        }
        thread::sleep(Duration::from_millis(250));
    }
}

fn execute(
    store: &JobStore,
    lease: &Lease,
    stream: &mut UnixStream,
    stop: &AtomicBool,
) -> Result<Outcome> {
    stream.set_read_timeout(Some(Duration::from_millis(250)))?;
    stream.write_all(b"R")?;
    let deadline = Instant::now() + Duration::from_secs(40);
    let mut canceled = false;
    loop {
        if stop.load(Ordering::Acquire) {
            bail!("coordinator stopping");
        }
        if Instant::now() >= deadline {
            bail!("worker timed out");
        }
        if store
            .cancellation_requested(lease)?
            .context("execution lease no longer valid")?
            && !canceled
        {
            stream.write_all(b"C")?;
            canceled = true;
        }

        let mut byte = [0];
        match stream.read_exact(&mut byte) {
            Ok(()) => match byte[0] {
                1..=99 => {
                    ensure!(store.progress(lease, byte[0])?, "lease lost");
                }
                200 => return Ok(Outcome::Succeeded),
                201 => return Ok(Outcome::Canceled),
                202 => return Ok(Outcome::Failed),
                _ => bail!("invalid worker response"),
            },
            Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(error) => return Err(error.into()),
        }
    }
}

fn tick(
    store: &mut JobStore,
    socket: &Path,
    status: &WorkerStatus,
    stop: &AtomicBool,
    capacity: impl FnOnce() -> Result<()>,
) -> Result<()> {
    if let Some(lease) = store.running_lease()? {
        status.set(RECOVERING);
        probe(socket)?;
        ensure!(
            store.interrupt_after_cleanup(&lease)?,
            "recovery lease lost"
        );
        status.set(READY);
        return Ok(());
    }

    if !store.has_queued()? {
        if !status.accepting() {
            probe(socket)?;
            status.set(READY);
        }
        return Ok(());
    }

    capacity()?;
    // The worker has verified its kernel limits and holds its own lock
    // before the database claim. It cannot execute until we send RUN.
    let mut stream = connect_ready(socket)?;
    if stop.load(Ordering::Acquire) {
        return Ok(());
    }
    let Some(lease) = store.claim()? else {
        return Ok(());
    };
    status.set(RUNNING);
    let outcome = match execute(store, &lease, &mut stream, stop) {
        Ok(outcome) => outcome,
        Err(error) => {
            tracing::warn!(%error, "synthetic worker did not finish normally");
            Outcome::Failed
        }
    };
    drop(stream);
    // Never release on EOF, timeout, cancellation, or even a success
    // marker alone. A fresh isolated worker must acquire the shared lock.
    wait_for_cleanup(socket, stop)?;
    ensure!(store.finish(&lease, outcome)?, "completion lease lost");
    status.set(READY);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    // This test uses the real production systemd worker; only admission is
    // injected because hosted CI runners need not have the 20 GiB reserve.
    #[test]
    #[ignore = "requires installed Linux systemd worker socket"]
    fn real_worker_lifecycle() -> Result<()> {
        let socket = PathBuf::from("/run/anvil-worker.sock");
        let dir = tempfile::tempdir()?;
        let path = crate::db::initialize(dir.path())?;
        let mut store = JobStore::open(&path)?;
        let _owner = lock_owner(dir.path())?;
        let status = WorkerStatus::new(true);
        let stop = AtomicBool::new(false);
        let ready = || -> Result<()> {
            wait_for_cleanup(&socket, &stop)?;
            thread::sleep(Duration::from_millis(500));
            Ok(())
        };

        ready()?;
        let first = store.enqueue_synthetic()?;
        let second = store.enqueue_synthetic()?;
        tick(&mut store, &socket, &status, &stop, || Ok(()))?;
        let jobs = store.list()?;
        assert_eq!(
            jobs.iter().find(|job| job.id == first).unwrap().state,
            "succeeded"
        );
        assert_eq!(
            jobs.iter().find(|job| job.id == second).unwrap().state,
            "queued"
        );

        thread::sleep(Duration::from_millis(500));
        let cancellation_db = path.clone();
        let canceler = thread::spawn(move || -> Result<()> {
            let store = JobStore::open(&cancellation_db)?;
            let deadline = Instant::now() + Duration::from_secs(10);
            while Instant::now() < deadline {
                if store.running_lease()?.is_some() {
                    ensure!(store.request_cancel(second)?, "running cancellation failed");
                    return Ok(());
                }
                thread::sleep(Duration::from_millis(50));
            }
            bail!("running job was not observed")
        });
        tick(&mut store, &socket, &status, &stop, || Ok(()))?;
        canceler.join().expect("cancellation thread")?;
        assert_eq!(store.list()?[0].state, "canceled");

        thread::sleep(Duration::from_millis(500));
        let interrupted = store.enqueue_synthetic()?;
        let stop_signal = Arc::new(AtomicBool::new(false));
        let signal = stop_signal.clone();
        let stopper_db = path.clone();
        let stopper = thread::spawn(move || -> Result<()> {
            let store = JobStore::open(&stopper_db)?;
            let deadline = Instant::now() + Duration::from_secs(10);
            while Instant::now() < deadline {
                if store
                    .list()?
                    .iter()
                    .any(|job| job.id == interrupted && job.progress > 0)
                {
                    signal.store(true, Ordering::Release);
                    return Ok(());
                }
                thread::sleep(Duration::from_millis(50));
            }
            bail!("worker progress was not observed")
        });
        assert!(tick(&mut store, &socket, &status, &stop_signal, || Ok(())).is_err());
        stopper.join().expect("stopper thread")?;
        assert_eq!(
            store.running_lease()?.expect("retained lease").id,
            interrupted
        );
        drop(store);
        let mut store = JobStore::open(&path)?;
        ready()?;
        tick(&mut store, &socket, &status, &stop, || Ok(()))?;
        assert!(store.running_lease()?.is_none());
        assert_eq!(store.list()?[0].state, "interrupted");
        Ok(())
    }

    #[test]
    fn exclusive_supervisor_owner() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let owner = lock_owner(dir.path())?;
        assert!(lock_owner(dir.path()).is_err());
        drop(owner);
        assert!(lock_owner(dir.path()).is_ok());
        Ok(())
    }

    #[test]
    fn unavailable_worker_does_not_claim() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = crate::db::initialize(dir.path())?;
        let mut store = JobStore::open(&path)?;
        store.enqueue_synthetic()?;
        let status = WorkerStatus::new(true);
        assert!(
            tick(
                &mut store,
                &dir.path().join("missing.sock"),
                &status,
                &AtomicBool::new(false),
                || Ok(()),
            )
            .is_err()
        );
        assert!(store.running_lease()?.is_none());
        assert_eq!(store.list()?[0].state, "queued");
        Ok(())
    }

    #[test]
    fn capacity_rejection_does_not_claim() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = crate::db::initialize(dir.path())?;
        let mut store = JobStore::open(&path)?;
        store.enqueue_synthetic()?;
        assert!(
            tick(
                &mut store,
                &dir.path().join("missing.sock"),
                &WorkerStatus::new(true),
                &AtomicBool::new(false),
                || bail!("disk reserve"),
            )
            .is_err()
        );
        assert!(store.running_lease()?.is_none());
        Ok(())
    }

    #[test]
    fn successful_job_requires_fresh_cleanup_probe() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = crate::db::initialize(dir.path())?;
        let mut store = JobStore::open(&path)?;
        let socket = dir.path().join("test.sock");
        let listener = UnixListener::bind(&socket)?;
        store.enqueue_synthetic()?;
        let worker = thread::spawn(move || -> Result<()> {
            let (mut stream, _) = listener.accept()?;
            stream.write_all(b"Y")?;
            let mut command = [0];
            stream.read_exact(&mut command)?;
            assert_eq!(command[0], b'R');
            stream.write_all(&[25, 50, 200])?;
            drop(stream);
            let (mut probe, _) = listener.accept()?;
            probe.write_all(b"Y")?;
            probe.read_exact(&mut command)?;
            assert_eq!(command[0], b'P');
            probe.write_all(&[200])?;
            Ok(())
        });
        tick(
            &mut store,
            &socket,
            &WorkerStatus::new(true),
            &AtomicBool::new(false),
            || Ok(()),
        )?;
        worker.join().expect("mock worker")?;
        assert_eq!(store.list()?[0].state, "succeeded");
        assert_eq!(store.list()?[0].progress, 100);
        Ok(())
    }
}
