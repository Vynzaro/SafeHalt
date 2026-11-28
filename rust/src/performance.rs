//! Passive snapshots, independent of any universal utilization threshold.
use std::fs;

#[derive(Debug, PartialEq, Eq)]
pub struct Memory {
    pub total_kib: u64,
    pub available_kib: Option<u64>,
}

pub fn parse_meminfo(input: &str) -> Option<Memory> {
    fn field(input: &str, key: &str) -> Option<u64> {
        let value = input.lines().find_map(|line| line.strip_prefix(key))?;
        let mut tokens = value.split_whitespace();
        let number = tokens.next()?.parse().ok()?;
        if tokens.next()? != "kB" || tokens.next().is_some() {
            return None;
        }
        Some(number)
    }
    let total_kib = field(input, "MemTotal:")?;
    if total_kib == 0 {
        return None;
    }
    let available_kib = field(input, "MemAvailable:").filter(|value| *value <= total_kib);
    Some(Memory {
        total_kib,
        available_kib,
    })
}

fn parse_loadavg(input: &str) -> Option<[f64; 3]> {
    let mut tokens = input.split_whitespace();
    let values = [
        tokens.next()?.parse::<f64>().ok()?,
        tokens.next()?.parse::<f64>().ok()?,
        tokens.next()?.parse::<f64>().ok()?,
    ];
    values
        .iter()
        .all(|value| value.is_finite() && *value >= 0.0)
        .then_some(values)
}

pub fn memory_snapshot() -> Option<Memory> {
    fs::read_to_string("/proc/meminfo").ok().and_then(|input| parse_meminfo(&input))
}

pub fn report_lines() -> Vec<String> {
    let mut lines = vec!["Passive performance snapshot (no load generated)".into()];
    lines.push(match std::thread::available_parallelism() {
        Ok(threads) => format!("Logical CPU capacity available to this process: {threads}"),
        Err(_) => "Logical CPU capacity: unavailable".into(),
    });
    match fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|input| parse_meminfo(&input))
    {
        Some(memory) => {
            lines.push(format!("System memory total: {} KiB", memory.total_kib));
            lines.push(match memory.available_kib {
                Some(value) => format!("System memory available: {value} KiB"),
                None => "System memory available: unavailable".into(),
            });
        }
        None => lines.push("System memory: unavailable".into()),
    }
    match fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|input| parse_loadavg(&input))
    {
        Some([one, five, fifteen]) => {
            lines.push(format!("System load average (1/5/15 min): {one:.2} {five:.2} {fifteen:.2}"));
        }
        None => lines.push("System load averages: unavailable".into()),
    }
    lines.push("Calibration: not implemented; no performance mode selected from this sample.".into());
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_memory_availability_without_guessing() {
        assert_eq!(
            parse_meminfo("MemTotal: 8000000 kB\nMemAvailable: 3000000 kB\n"),
            Some(Memory {
                total_kib: 8_000_000,
                available_kib: Some(3_000_000),
            })
        );
        assert_eq!(
            parse_meminfo("MemTotal: 8000000 kB\n").unwrap().available_kib,
            None
        );
    }

    #[test]
    fn rejects_missing_units_and_invalid_memory_values() {
        assert!(parse_meminfo("MemTotal: 8000\n").is_none());
        assert!(parse_meminfo("MemTotal: 0 kB\n").is_none());
        assert_eq!(
            parse_meminfo("MemTotal: 8000 kB\nMemAvailable: 9000 kB\n")
                .unwrap()
                .available_kib,
            None
        );
    }

    #[test]
    fn load_average_is_not_cpu_utilization() {
        assert_eq!(
            parse_loadavg("1.15 2.00 3.40 1/100 20"),
            Some([1.15, 2.0, 3.4])
        );
        assert!(parse_loadavg("NaN 1 2").is_none());
        assert!(parse_loadavg("-1 1 2").is_none());
    }
}
