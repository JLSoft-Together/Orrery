#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Sent,
    Gone,
    Mismatch,
    Denied,
}

pub const START_TOLERANCE_MS: i64 = 1_000;

pub fn same_start(expected: Option<i64>, actual: Option<i64>) -> bool {
    match (expected, actual) {
        (None, _) => true,
        (Some(e), Some(a)) => (e - a).abs() <= START_TOLERANCE_MS,
        (Some(_), None) => false,
    }
}

#[cfg(windows)]
mod sys {
    use super::{same_start, Stop};
    use crate::start::filetime_ms;
    use std::mem::zeroed;
    use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HANDLE};
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, GetProcessTimes, OpenProcess, TerminateProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE};

    const STILL_ACTIVE: u32 = 259;
    const EXIT_CODE: u32 = 1;

    struct Owned(HANDLE);

    impl Drop for Owned {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.0) };
        }
    }

    fn open(pid: u32, access: u32) -> Option<Owned> {
        if pid <= 4 {
            return None;
        }
        let h = unsafe { OpenProcess(access, 0, pid) };
        (!h.is_null()).then_some(Owned(h))
    }

    fn running(h: &Owned) -> bool {
        let mut code = 0u32;
        unsafe { GetExitCodeProcess(h.0, &mut code) != 0 && code == STILL_ACTIVE }
    }

    fn created_ms(h: &Owned) -> Option<i64> {
        let mut c: FILETIME = unsafe { zeroed() };
        let mut e: FILETIME = unsafe { zeroed() };
        let mut k: FILETIME = unsafe { zeroed() };
        let mut u: FILETIME = unsafe { zeroed() };
        let ok = unsafe { GetProcessTimes(h.0, &mut c, &mut e, &mut k, &mut u) } != 0;
        ok.then(|| filetime_ms((u64::from(c.dwHighDateTime) << 32) | u64::from(c.dwLowDateTime)))
    }

    pub fn alive(pid: u32, start_ms: Option<i64>) -> bool {
        open(pid, PROCESS_QUERY_LIMITED_INFORMATION).is_some_and(|h| running(&h) && same_start(start_ms, created_ms(&h)))
    }

    pub fn stop(pid: u32, start_ms: Option<i64>) -> Stop {
        let Some(h) = open(pid, PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION) else {
            return if alive(pid, start_ms) { Stop::Denied } else { Stop::Gone };
        };
        if !running(&h) {
            return Stop::Gone;
        }
        if !same_start(start_ms, created_ms(&h)) {
            return Stop::Mismatch;
        }
        if unsafe { TerminateProcess(h.0, EXIT_CODE) } != 0 {
            Stop::Sent
        } else {
            Stop::Denied
        }
    }
}

#[cfg(unix)]
mod sys {
    use super::{same_start, Stop};

    fn start_of(pid: u32) -> Option<Option<i64>> {
        crate::table()?.into_iter().find(|p| p.pid == pid).map(|p| p.start_ms)
    }

    fn exists(pid: u32) -> bool {
        pid > 1 && pid <= i32::MAX as u32 && unsafe { libc::kill(pid as i32, 0) } == 0
    }

    pub fn alive(pid: u32, start_ms: Option<i64>) -> bool {
        if !exists(pid) {
            return false;
        }
        match start_of(pid) {
            Some(actual) => same_start(start_ms, actual),
            None => start_ms.is_none(),
        }
    }

    pub fn stop(pid: u32, start_ms: Option<i64>) -> Stop {
        if !exists(pid) {
            return Stop::Gone;
        }
        let Some(actual) = start_of(pid) else { return Stop::Denied };
        if !same_start(start_ms, actual) {
            return Stop::Mismatch;
        }
        if unsafe { libc::kill(pid as i32, libc::SIGTERM) } == 0 {
            Stop::Sent
        } else {
            Stop::Denied
        }
    }
}

#[cfg(not(any(windows, unix)))]
mod sys {
    use super::Stop;

    pub fn alive(_pid: u32, _start_ms: Option<i64>) -> bool {
        false
    }

    pub fn stop(_pid: u32, _start_ms: Option<i64>) -> Stop {
        Stop::Denied
    }
}

pub fn alive(pid: u32, start_ms: Option<i64>) -> bool {
    sys::alive(pid, start_ms)
}

pub fn stop_one(pid: u32, start_ms: Option<i64>) -> Stop {
    if pid == std::process::id() {
        return Stop::Denied;
    }
    sys::stop(pid, start_ms)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn sleeper() -> std::process::Child {
        if cfg!(windows) {
            std::process::Command::new("ping").args(["-n", "60", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap()
        } else {
            std::process::Command::new("sleep").arg("60").spawn().unwrap()
        }
    }

    fn start_ms(pid: u32) -> Option<i64> {
        crate::table().and_then(|rows| rows.into_iter().find(|p| p.pid == pid)).and_then(|p| p.start_ms)
    }

    fn wait_gone(pid: u32, start: Option<i64>) -> bool {
        let until = Instant::now() + Duration::from_secs(10);
        while Instant::now() < until {
            if !alive(pid, start) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        false
    }

    #[test]
    fn start_tolerance_is_one_second_and_unknown_expected_matches() {
        assert!(same_start(None, None));
        assert!(same_start(Some(10_000), Some(10_900)));
        assert!(!same_start(Some(10_000), Some(11_500)));
        assert!(!same_start(Some(10_000), None));
    }

    #[test]
    fn a_wrong_start_time_is_refused_and_the_process_lives() {
        let mut child = sleeper();
        let pid = child.id();
        let real = start_ms(pid);
        assert!(real.is_some());
        assert!(alive(pid, real));
        assert_eq!(stop_one(pid, real.map(|s| s - 60_000)), Stop::Mismatch);
        assert!(alive(pid, real));
        let _ = child.kill();
        let _ = child.wait();
    }

    #[test]
    fn the_verified_pid_stops_and_only_it() {
        let mut child = sleeper();
        let other = sleeper();
        let pid = child.id();
        let real = start_ms(pid);
        assert_eq!(stop_one(pid, real), Stop::Sent);
        let _ = child.wait();
        assert!(wait_gone(pid, real));
        assert_eq!(stop_one(pid, real), Stop::Gone);
        let other_start = start_ms(other.id());
        assert!(alive(other.id(), other_start));
        let mut other = other;
        let _ = other.kill();
        let _ = other.wait();
    }

    #[test]
    fn this_process_is_never_stopped() {
        assert_eq!(stop_one(std::process::id(), None), Stop::Denied);
        assert!(alive(std::process::id(), None));
    }
}
