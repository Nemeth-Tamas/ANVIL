//! Host admission is independent of the worker's enforced cgroup limits.

use std::{fs, path::Path, process::Command};

use anyhow::{Context, Result, bail};

pub const MIB: u64 = 1024 * 1024;
pub const GIB: u64 = 1024 * MIB;
pub const WORKER_MEMORY: u64 = 256 * MIB;
pub const WORKSPACE_LIMIT: u64 = 64 * MIB;
pub const RAM_RESERVE: u64 = GIB;
pub const DISK_RESERVE: u64 = 20 * GIB;

pub fn check_capacity(memory_available: u64, disk_available: u64) -> Result<()> {
    if memory_available < RAM_RESERVE + WORKER_MEMORY {
        bail!("insufficient available physical memory");
    }
    if disk_available < DISK_RESERVE {
        bail!("insufficient free disk reserve");
    }
    Ok(())
}

pub fn parse_memory_available(meminfo: &str) -> Result<u64> {
    let line = meminfo
        .lines()
        .find(|line| line.starts_with("MemAvailable:"))
        .context("MemAvailable missing")?;
    let mut fields = line.split_whitespace();
    let _ = fields.next();
    let value: u64 = fields.next().context("missing memory value")?.parse()?;
    if fields.next() != Some("kB") {
        bail!("unexpected memory units");
    }
    value.checked_mul(1024).context("memory value overflow")
}

pub fn filesystem_bytes(path: &Path, column: &str) -> Result<u64> {
    let output = Command::new("/usr/bin/df")
        .args(["--block-size=1", &format!("--output={column}"), "--"])
        .arg(path)
        .env("LC_ALL", "C")
        .output()
        .context("reading filesystem capacity")?;
    if !output.status.success() {
        bail!("filesystem capacity unavailable");
    }
    let text = std::str::from_utf8(&output.stdout)?;
    Ok(text
        .lines()
        .last()
        .context("empty df output")?
        .trim()
        .parse()?)
}

pub fn admit(data_dir: &Path) -> Result<()> {
    let memory = parse_memory_available(&fs::read_to_string("/proc/meminfo")?)?;
    let disk = filesystem_bytes(data_dir, "avail")?;
    check_capacity(memory, disk)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_pressure_and_reserves_host_headroom() {
        assert!(check_capacity(RAM_RESERVE + WORKER_MEMORY, DISK_RESERVE).is_ok());
        assert!(check_capacity(RAM_RESERVE + WORKER_MEMORY - 1, DISK_RESERVE).is_err());
        assert!(check_capacity(8 * GIB, DISK_RESERVE - 1).is_err());
        assert!(check_capacity(0, 0).is_err());
    }

    #[test]
    fn physical_memory_parser_does_not_count_swap() -> Result<()> {
        assert_eq!(
            parse_memory_available("MemTotal: 8192 kB\nMemAvailable: 1024 kB\nSwapFree: 4096 kB")?,
            MIB
        );
        assert!(parse_memory_available("SwapFree: 4096 kB").is_err());
        assert!(parse_memory_available("MemAvailable: 10 MB").is_err());
        Ok(())
    }
}
