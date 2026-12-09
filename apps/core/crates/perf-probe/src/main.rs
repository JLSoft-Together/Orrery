use perf_probe::{header, iso_utc, live_mb, sample_pid, CpuTracker, Row};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct Args {
    pid: u32,
    interval_ms: u64,
    count: u64,
    header: bool,
    window_state: Option<String>,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let mut out = Args { pid: 0, interval_ms: 5000, count: 1, header: false, window_state: None };
    let mut i = 0;
    while i < args.len() {
        let val = |i: usize| args.get(i + 1).ok_or_else(|| format!("thieu gia tri cho {}", args[i]));
        match args[i].as_str() {
            "--pid" => out.pid = val(i)?.parse().map_err(|_| "pid sai".to_string())?,
            "--interval-ms" => out.interval_ms = val(i)?.parse().map_err(|_| "interval sai".to_string())?,
            "--count" => out.count = val(i)?.parse().map_err(|_| "count sai".to_string())?,
            "--window-state" => out.window_state = Some(val(i)?.clone()),
            "--header" => {
                out.header = true;
                i += 1;
                continue;
            }
            other => return Err(format!("tham so la: {other}")),
        }
        i += 2;
    }
    if out.pid == 0 {
        out.pid = std::process::id();
    }
    Ok(out)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a = match parse(&args) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\ndung: perf-probe [--pid N] [--interval-ms 5000] [--count 1] [--header] [--window-state hidden|shown]");
            std::process::exit(2);
        }
    };
    if a.header {
        println!("{}", header());
    }
    let start = Instant::now();
    let mut cpu = CpuTracker::new();
    let own = a.pid == std::process::id();
    for n in 0..a.count {
        if n > 0 {
            std::thread::sleep(Duration::from_millis(a.interval_ms));
        }
        let Some(s) = sample_pid(a.pid) else {
            eprintln!("khong doc duoc pid {}", a.pid);
            std::process::exit(1);
        };
        let now = start.elapsed();
        let unix_ms = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
        let row = Row {
            t_s: Some(now.as_secs_f64()),
            iso: Some(iso_utc(unix_ms)),
            app_private_mb: Some(s.private_mb()),
            app_ws_mb: Some(s.ws_mb()),
            host_core_mb: own.then(live_mb),
            cpu_app_pct: cpu.update(s.cpu_ns, now.as_nanos() as u64),
            threads: s.threads,
            handles: s.handles,
            fds: s.fds,
            window_state: a.window_state.clone(),
        };
        println!("{}", row.to_csv());
    }
}
