#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Proc {
    pub rss_private: u64,
    pub cpu_secs: f64,
    pub threads: u32,
    pub handles: u32,
}

#[cfg(windows)]
pub fn sample() -> Proc {
    use windows::Win32::Foundation::{CloseHandle, FILETIME};
    use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next};
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
    use windows::Win32::System::Threading::{GetCurrentProcess, GetCurrentProcessId, GetProcessHandleCount, GetProcessTimes};

    fn secs(f: FILETIME) -> f64 {
        ((u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime)) as f64 / 1e7
    }

    let mut out = Proc::default();
    unsafe {
        let me = GetCurrentProcess();
        let mut pmc = PROCESS_MEMORY_COUNTERS_EX { cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
        if GetProcessMemoryInfo(me, (&mut pmc as *mut PROCESS_MEMORY_COUNTERS_EX).cast::<PROCESS_MEMORY_COUNTERS>(), pmc.cb).is_ok() {
            out.rss_private = pmc.PrivateUsage as u64;
        }
        let (mut c, mut e, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
        if GetProcessTimes(me, &mut c, &mut e, &mut k, &mut u).is_ok() {
            out.cpu_secs = secs(k) + secs(u);
        }
        let mut h = 0u32;
        if GetProcessHandleCount(me, &mut h).is_ok() {
            out.handles = h;
        }
        let pid = GetCurrentProcessId();
        if let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) {
            let mut entry = THREADENTRY32 { dwSize: std::mem::size_of::<THREADENTRY32>() as u32, ..Default::default() };
            let mut ok = Thread32First(snap, &mut entry).is_ok();
            while ok {
                if entry.th32OwnerProcessID == pid {
                    out.threads += 1;
                }
                ok = Thread32Next(snap, &mut entry).is_ok();
            }
            let _ = CloseHandle(snap);
        }
    }
    out
}

#[cfg(not(windows))]
pub fn sample() -> Proc {
    let pid = std::process::id().to_string();
    let ps = |field: &str| -> Option<String> {
        let out = std::process::Command::new("ps").args(["-o", field, "-p", &pid]).output().ok()?;
        Some(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    };
    let rss_kb: u64 = ps("rss=").and_then(|s| s.parse().ok()).unwrap_or(0);
    let cpu_secs = ps("time=").map(|s| parse_ps_time(&s)).unwrap_or(0.0);
    Proc { rss_private: rss_kb * 1024, cpu_secs, threads: 0, handles: 0 }
}

pub fn parse_ps_time(s: &str) -> f64 {
    let (days, rest) = match s.split_once('-') {
        Some((d, r)) => (d.parse::<f64>().unwrap_or(0.0), r),
        None => (0.0, s),
    };
    let mut total = 0.0;
    for part in rest.split(':') {
        total = total * 60.0 + part.trim().parse::<f64>().unwrap_or(0.0);
    }
    days * 86400.0 + total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ps_time_parses_all_shapes() {
        assert_eq!(parse_ps_time("0:01.50"), 1.5);
        assert_eq!(parse_ps_time("1:02:03"), 3723.0);
        assert_eq!(parse_ps_time("1-00:00:10"), 86410.0);
        assert_eq!(parse_ps_time("junk"), 0.0);
    }

    #[test]
    fn sample_reads_this_process() {
        assert!(sample().rss_private > 0);
    }
}
