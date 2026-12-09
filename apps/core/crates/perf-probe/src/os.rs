use crate::sample::Sample;

#[cfg(target_os = "macos")]
mod imp {
    use super::Sample;
    use std::mem::{size_of, zeroed};
    use std::sync::OnceLock;

    #[allow(deprecated)]
    fn timebase() -> (u64, u64) {
        static TB: OnceLock<(u64, u64)> = OnceLock::new();
        *TB.get_or_init(|| unsafe {
            let mut info: libc::mach_timebase_info = zeroed();
            if libc::mach_timebase_info(&mut info) != 0 || info.denom == 0 {
                return (1, 1);
            }
            (info.numer as u64, info.denom as u64)
        })
    }

    pub fn sample_pid(pid: u32) -> Option<Sample> {
        let pid = pid as libc::c_int;
        unsafe {
            let mut ru: libc::rusage_info_v4 = zeroed();
            let ptr = &mut ru as *mut libc::rusage_info_v4 as *mut libc::rusage_info_t;
            if libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V4, ptr) != 0 {
                return None;
            }
            let (n, d) = timebase();
            let ticks = ru.ri_user_time.saturating_add(ru.ri_system_time);
            let cpu_ns = (ticks as u128 * n as u128 / d as u128) as u64;
            let mut ti: libc::proc_taskinfo = zeroed();
            let got = libc::proc_pidinfo(
                pid,
                libc::PROC_PIDTASKINFO,
                0,
                &mut ti as *mut libc::proc_taskinfo as *mut libc::c_void,
                size_of::<libc::proc_taskinfo>() as libc::c_int,
            );
            let threads = (got as usize == size_of::<libc::proc_taskinfo>()).then_some(ti.pti_threadnum.max(0) as u32);
            let fd_bytes = libc::proc_pidinfo(pid, libc::PROC_PIDLISTFDS, 0, std::ptr::null_mut(), 0);
            let fds = (fd_bytes >= 0).then(|| (fd_bytes as usize / size_of::<libc::proc_fdinfo>()) as u32);
            Some(Sample {
                private_bytes: ru.ri_phys_footprint,
                ws_bytes: ru.ri_resident_size,
                cpu_ns,
                threads,
                handles: None,
                fds,
            })
        }
    }
}

#[cfg(windows)]
mod imp {
    use super::Sample;
    use std::mem::{size_of, zeroed};
    use windows_sys::Win32::Foundation::{CloseHandle, FILETIME};
    use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
    use windows_sys::Win32::System::Threading::{GetProcessHandleCount, GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

    fn ft(f: &FILETIME) -> u64 {
        ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64
    }

    pub fn sample_pid(pid: u32) -> Option<Sample> {
        unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return None;
            }
            let mut mem: PROCESS_MEMORY_COUNTERS_EX = zeroed();
            mem.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
            let mem_ok = GetProcessMemoryInfo(h, &mut mem as *mut PROCESS_MEMORY_COUNTERS_EX as *mut PROCESS_MEMORY_COUNTERS, mem.cb) != 0;
            let (mut c, mut e, mut k, mut u): (FILETIME, FILETIME, FILETIME, FILETIME) = zeroed();
            let t_ok = GetProcessTimes(h, &mut c, &mut e, &mut k, &mut u) != 0;
            let mut hc: u32 = 0;
            let hc_ok = GetProcessHandleCount(h, &mut hc) != 0;
            CloseHandle(h);
            if !mem_ok {
                return None;
            }
            Some(Sample {
                private_bytes: mem.PrivateUsage as u64,
                ws_bytes: mem.WorkingSetSize as u64,
                cpu_ns: if t_ok { (ft(&k) + ft(&u)) * 100 } else { 0 },
                threads: None,
                handles: hc_ok.then_some(hc),
                fds: None,
            })
        }
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod imp {
    use super::Sample;

    pub fn sample_pid(_pid: u32) -> Option<Sample> {
        None
    }
}

pub fn sample_pid(pid: u32) -> Option<Sample> {
    imp::sample_pid(pid)
}
