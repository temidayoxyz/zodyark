//! On-demand, local TCP accounting. Never return socket endpoints to the webview.
use serde::Serialize;

#[derive(Serialize)]
pub struct Rate {
    pid: u32,
    name: String,
    received: f64,
    sent: f64,
}

#[cfg(target_os = "linux")]
mod linux {
    use super::Rate;
    use std::{collections::BTreeMap, process::Command, time::Instant};

    type Sample = BTreeMap<(u32, String, String), (u64, u64)>;

    fn parse(lines: &str) -> Sample {
        let mut sockets = Sample::new();
        for line in lines.lines() {
            let Some((_, owners)) = line.split_once("users:((\"") else {
                continue;
            };
            let Some((name, rest)) = owners.split_once("\",pid=") else {
                continue;
            };
            // Skip shared sockets instead of charging the same bytes to multiple owners.
            if rest.contains(",pid=") || name.chars().any(char::is_control) {
                continue;
            }
            let Some(pid) = rest.split(',').next().and_then(|s| s.parse::<u32>().ok()) else {
                continue;
            };
            let mut fields = rest.split_ascii_whitespace();
            let Some(cookie) = fields.find_map(|s| s.strip_prefix("sk:")) else {
                continue;
            };
            let mut rx = None;
            let mut tx = None;
            for word in fields {
                if let Some(value) = word.strip_prefix("bytes_received:") {
                    rx = value.parse().ok();
                }
                if let Some(value) = word.strip_prefix("bytes_sent:") {
                    tx = value.parse().ok();
                }
            }
            if rx.is_some() || tx.is_some() {
                sockets.insert(
                    (pid, name.to_string(), cookie.to_string()),
                    (rx.unwrap_or(0), tx.unwrap_or(0)),
                );
            }
        }
        sockets
    }

    fn snapshot() -> Result<Sample, String> {
        let output = Command::new("/usr/bin/ss")
            .args(["-HOnitpe", "state", "established"])
            .env("LC_ALL", "C")
            .output()
            .map_err(|_| "Install iproute2 to read TCP counters.")?;
        if !output.status.success() {
            return Err("Linux denied access to TCP statistics.".into());
        }
        Ok(parse(&String::from_utf8_lossy(&output.stdout)))
    }

    fn rates(previous: &Sample, current: Sample, seconds: f64) -> Vec<Rate> {
        let mut totals = BTreeMap::new();
        for (key, (rx, tx)) in current {
            let Some(&(before_rx, before_tx)) = previous.get(&key) else {
                continue;
            };
            if rx < before_rx || tx < before_tx {
                continue;
            }
            let (pid, name, _) = key;
            let entry = totals.entry(pid).or_insert(Rate {
                pid,
                name,
                received: 0.,
                sent: 0.,
            });
            entry.received += (rx - before_rx) as f64 / seconds;
            entry.sent += (tx - before_tx) as f64 / seconds;
        }
        let mut rows: Vec<_> = totals.into_values().collect();
        rows.sort_by(|a, b| (b.received + b.sent).total_cmp(&(a.received + a.sent)));
        rows.truncate(25);
        rows
    }

    pub fn sample() -> Result<Vec<Rate>, String> {
        let before = snapshot()?;
        let start = Instant::now();
        std::thread::sleep(std::time::Duration::from_secs(2));
        let after = snapshot()?;
        Ok(rates(&before, after, start.elapsed().as_secs_f64()))
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn ignores_shared_reset_and_new_sockets() {
            let row = |cookie: &str, rx: u64| {
                format!(
                    "users:((\"browser\",pid=42,fd=9)) ino:10 sk:{cookie} bytes_sent:50 bytes_received:{rx}\n"
                )
            };
            let before = parse(&(row("a", 100) + &row("b", 20) + &row("c", 100)));
            let after = parse(&(row("a", 150) + &row("b", 30) + &row("c", 1) + &row("d", 500)));
            let result = rates(&before, after, 2.);
            assert_eq!(result.len(), 1);
            assert!((result[0].received - 30.).abs() < f64::EPSILON);
            assert_eq!(
                parse("users:((\"a\",pid=1,fd=3),(\"b\",pid=2,fd=4)) sk:3 bytes_sent:2").len(),
                0
            );
        }
    }
}

#[tauri::command]
pub async fn sample_process_rates() -> Result<Vec<Rate>, String> {
    #[cfg(target_os = "linux")]
    {
        static SLOT: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);
        let permit = SLOT
            .try_acquire()
            .map_err(|_| "A sample is already in progress.")?;
        let mut task = tokio::task::spawn_blocking(move || {
            let _permit = permit;
            linux::sample()
        });
        tokio::time::timeout(std::time::Duration::from_secs(10), &mut task)
            .await
            .map_err(|_| "TCP sampling timed out.")?
            .map_err(|_| "TCP sampling failed.")?
    }
    #[cfg(not(target_os = "linux"))]
    Err("Per-process TCP rates require Linux and iproute2.".into())
}
