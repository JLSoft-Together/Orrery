use windows::Win32::System::Threading::{GR_GDIOBJECTS, GR_USEROBJECTS, GetCurrentProcess, GetGuiResources, GetProcessHandleCount};


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub gdi: u32,
    pub user: u32,
    pub handles: u32,
}

pub fn sample() -> Counts {
    unsafe {
        let p = GetCurrentProcess();
        let mut handles = 0u32;
        let _ = GetProcessHandleCount(p, &mut handles);
        Counts { gdi: GetGuiResources(p, GR_GDIOBJECTS), user: GetGuiResources(p, GR_USEROBJECTS), handles }
    }
}

pub fn record(scenario: &str, label: &str) -> Counts {
    let c = sample();
    crate::log::csv(scenario, label, c.gdi, c.user, c.handles);
    c
}
