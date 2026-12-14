use std::time::{Duration, Instant};

const FIRST: Duration = Duration::from_secs(5 * 60);
const EVERY: Duration = Duration::from_secs(30 * 60);
const MB: u64 = 1024 * 1024;

pub struct Row {
    pub label: String,
    pub private: Option<u64>,
}

pub fn line(hours: f64, rows: &[Row], total: u64, avail: u64) -> String {
    let procs: Vec<String> = rows.iter().map(|r| format!("{} {}", r.label, r.private.map_or("?".to_owned(), |b| format!("{}MB", b / MB)))).collect();
    format!("[mem] up {hours:.1}h, {}, sys free {}/{}MB", procs.join(", "), avail / MB, total / MB)
}

fn label(pid: u32, me: u32, name: &str) -> String {
    if pid == me {
        return "shell".to_owned();
    }
    let cmd = core_procs::cmdline(&[pid]).pop().map(|c| c.cmd).unwrap_or_default();
    let role = if cmd.split_whitespace().any(|a| a.trim_matches('"') == "disk") { "disk" } else { name.trim_end_matches(".exe") };
    format!("{role}#{pid}")
}

fn sample(me: u32) -> Vec<Row> {
    let table = core_procs::table().unwrap_or_default();
    let mut pids = vec![(me, "shell".to_owned())];
    pids.extend(table.iter().filter(|p| p.ppid == me && p.name.to_ascii_lowercase().starts_with("orrery")).map(|p| (p.pid, p.name.clone())));
    pids.iter()
        .map(|(pid, name)| Row { label: label(*pid, me, name), private: core_procs::usage(&[*pid]).pop().and_then(|u| u.private_bytes) })
        .collect()
}

pub fn spawn(memory: fn() -> (u64, u64)) {
    let _ = std::thread::Builder::new().name("mem-log".into()).spawn(move || {
        let start = Instant::now();
        let me = std::process::id();
        std::thread::sleep(FIRST);
        loop {
            let (total, avail) = memory();
            eprintln!("{}", line(start.elapsed().as_secs_f64() / 3600.0, &sample(me), total, avail));
            std::thread::sleep(EVERY);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_lists_each_process_and_free_ram() {
        let rows = [Row { label: "shell".into(), private: Some(109 * MB) }, Row { label: "disk#15788".into(), private: None }];
        assert_eq!(line(6.54, &rows, 32768 * MB, 4096 * MB), "[mem] up 6.5h, shell 109MB, disk#15788 ?, sys free 4096/32768MB");
    }
}
