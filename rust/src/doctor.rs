//! Passive capability inventory. Presence of an interface is not a compatibility claim.
use std::fs;

fn os_pretty_name(input: &str) -> Option<&str> {
    input.lines().find_map(|line| {
        let name = line.strip_prefix("PRETTY_NAME=")?;
        Some(name.trim_matches('"'))
    })
}

fn readable(path: &str) -> bool {
    fs::File::open(path).is_ok()
}

fn describe_presence(path: &str) -> &'static str {
    match fs::metadata(path) {
        Ok(_) => "present",
        Err(_) => "not detected",
    }
}

fn device_count(path: &str) -> Option<usize> {
    let entries = fs::read_dir(path).ok()?;
    entries
        .map(|entry| entry.map(|_| 1usize))
        .try_fold(0, |sum, value| value.map(|n| sum + n))
        .ok()
}

pub fn report_lines() -> Vec<String> {
    let mut lines = vec![
        "SafeHalt Next: passive capability inventory".into(),
        format!("OS: {}", std::env::consts::OS),
    ];
    if let Ok(release) = fs::read_to_string("/etc/os-release") {
        lines.push(format!(
            "Distribution: {}",
            os_pretty_name(&release).unwrap_or("unknown")
        ));
    }
    if let Ok(init) = fs::read_to_string("/proc/1/comm") {
        lines.push(format!("PID 1: {}", init.trim()));
    }
    if let Ok(kernel) = fs::read_to_string("/proc/sys/kernel/osrelease") {
        lines.push(format!("Kernel: {}", kernel.trim()));
    }
    for (label, path) in [
        ("Memory statistics", "/proc/meminfo"),
        ("CPU statistics", "/proc/stat"),
        ("Load averages", "/proc/loadavg"),
        ("CPU pressure", "/proc/pressure/cpu"),
        ("Memory pressure", "/proc/pressure/memory"),
        ("I/O pressure", "/proc/pressure/io"),
    ] {
        let status = if readable(path) {
            "readable"
        } else {
            "unavailable"
        };
        lines.push(format!("{label}: {status}"));
    }
    for (label, path) in [
        (
            "cgroups v2 controller interface",
            "/sys/fs/cgroup/cgroup.controllers",
        ),
        ("Graphics class", "/sys/class/drm"),
        ("Hardware monitor class", "/sys/class/hwmon"),
    ] {
        lines.push(format!("{label}: {}", describe_presence(path)));
    }
    for (label, path) in [
        (
            "Network interfaces (including virtual ones)",
            "/sys/class/net",
        ),
        ("Bluetooth class entries", "/sys/class/bluetooth"),
    ] {
        lines.push(match device_count(path) {
            Some(count) => format!("{label}: {count}"),
            None => format!("{label}: not detected"),
        });
    }
    lines.push("Read-only inventory; no active compatibility or hardware stress test performed.".into());
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_distribution_name_as_data() {
        assert_eq!(
            os_pretty_name("ID=fedora\nPRETTY_NAME=\"Fedora Linux\"\n"),
            Some("Fedora Linux")
        );
        assert_eq!(os_pretty_name("ID=arch"), None);
    }
}
