use std::collections::HashMap;

use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO};
use windows::core::BOOL;

use super::bounds::PhysRect;

const MONITORINFOF_PRIMARY: u32 = 1;

pub struct Physical {
    pub rect: PhysRect,
    pub primary: bool,
}

unsafe extern "system" fn collect(handle: HMONITOR, _dc: HDC, _rect: *mut RECT, data: LPARAM) -> BOOL {
    let out = unsafe { &mut *(data.0 as *mut HashMap<u64, Physical>) };
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    if unsafe { GetMonitorInfoW(handle, &mut info) }.as_bool() {
        let r = info.rcMonitor;
        let rect = PhysRect { x: r.left, y: r.top, w: (r.right - r.left).max(0) as u32, h: (r.bottom - r.top).max(0) as u32 };
        out.insert(handle.0 as u64, Physical { rect, primary: info.dwFlags & MONITORINFOF_PRIMARY != 0 });
    }
    BOOL(1)
}

pub fn enumerate() -> HashMap<u64, Physical> {
    let mut out: HashMap<u64, Physical> = HashMap::new();
    let _ = unsafe { EnumDisplayMonitors(None, None, Some(collect), LPARAM(&mut out as *mut HashMap<u64, Physical> as isize)) };
    out
}
