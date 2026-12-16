use super::*;

#[cfg(windows)]
pub fn memory() -> (u64, u64) {
    #[repr(C)]
    struct MemoryStatusEx {
        length: u32,
        load: u32,
        total_phys: u64,
        avail_phys: u64,
        total_page: u64,
        avail_page: u64,
        total_virtual: u64,
        avail_virtual: u64,
        avail_ext: u64,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalMemoryStatusEx(buffer: *mut MemoryStatusEx) -> i32;
    }
    let mut m = MemoryStatusEx { length: std::mem::size_of::<MemoryStatusEx>() as u32, load: 0, total_phys: 0, avail_phys: 0, total_page: 0, avail_page: 0, total_virtual: 0, avail_virtual: 0, avail_ext: 0 };
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 {
        return (0, 0);
    }
    (m.total_phys, m.avail_phys)
}

#[cfg(target_os = "macos")]
pub fn memory() -> (u64, u64) {
    pub(super) fn read(name: &str) -> u64 {
        let c = std::ffi::CString::new(name).unwrap_or_default();
        let mut v: u64 = 0;
        let mut len = std::mem::size_of::<u64>();
        let r = unsafe { libc::sysctlbyname(c.as_ptr(), &mut v as *mut u64 as *mut libc::c_void, &mut len, std::ptr::null_mut(), 0) };
        if r != 0 {
            return 0;
        }
        if len == 4 {
            v & 0xffff_ffff
        } else {
            v
        }
    }
    let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) }.max(0) as u64;
    (read("hw.memsize"), read("vm.page_free_count").saturating_mul(page))
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn memory() -> (u64, u64) {
    (0, 0)
}

pub fn read_procs() -> Option<Vec<RawProc>> {
    let rows = core_procs::table()?;
    let pids: Vec<u32> = rows.iter().map(|r| r.pid).collect();
    let usage: HashMap<u32, core_procs::Usage> = core_procs::usage(&pids).into_iter().map(|u| (u.pid, u)).collect();
    Some(
        rows.into_iter()
            .map(|r| {
                let u = usage.get(&r.pid);
                RawProc { pid: r.pid, ppid: r.ppid, name: r.name, start: r.start_raw.map(|s| if cfg!(windows) { s } else { collapse(&s) }), ram: u.and_then(|u| u.working_set), cpu_ms: u.and_then(|u| u.cpu_ms) }
            })
            .collect(),
    )
}

pub struct AppDeps {
    pub(super) core: Weak<HostCore>,
}

pub(super) fn auto_confirm() -> bool {
    crate::disk::clean::e2e_env("CCM_E2E_DISKRAM_CONFIRM").is_some_and(|v| v == "1")
}

impl RamDeps for AppDeps {
    fn read(&self) -> Option<Vec<RawProc>> {
        read_procs()
    }

    fn self_pid(&self) -> u32 {
        std::process::id()
    }

    fn plat(&self) -> Plat {
        Plat::host()
    }

    fn cpus(&self) -> usize {
        std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
    }

    fn total_mem(&self) -> u64 {
        memory().0
    }

    fn free_mem(&self) -> u64 {
        memory().1
    }

    fn now(&self) -> f64 {
        crate::disk::map::now_ms() as f64
    }

    fn live_starts(&self, pids: &[u32]) -> HashMap<u32, String> {
        let list: Vec<i64> = pids.iter().map(|p| *p as i64).collect();
        core_desk::resources::live_starts(&list).into_iter().map(|(k, v)| (k as u32, v)).collect()
    }

    fn kill_tree(&self, pid: u32) -> bool {
        core_desk::resources::kill_tree(pid as i64)
    }

    fn confirm(&self, lines: &[String], n: usize, first_name: &str) -> bool {
        if auto_confirm() {
            return true;
        }
        let Some(c) = self.core.upgrade() else { return false };
        ask_buttons(&c, &kill_box(lines, n, first_name, &c.locale())) == 0
    }
}
