use std::sync::Arc;

use core_vm::derive::local::Zone;

pub type ZoneFn = Arc<dyn Fn(i64) -> i32 + Send + Sync>;

#[derive(Clone)]
pub struct HostZone(pub ZoneFn);

impl Zone for HostZone {
    fn offset_min(&self, utc_ms: i64) -> i32 {
        (self.0)(utc_ms)
    }
}

impl HostZone {
    pub fn local() -> HostZone {
        HostZone(Arc::new(local_offset_min))
    }

    pub fn fixed(offset_min: i32) -> HostZone {
        HostZone(Arc::new(move |_| offset_min))
    }
}

#[cfg(target_os = "macos")]
pub fn local_offset_min(utc_ms: i64) -> i32 {
    let secs = utc_ms.div_euclid(1000) as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let ok = unsafe { !libc::localtime_r(&secs, &mut tm).is_null() };
    if ok {
        (tm.tm_gmtoff / 60) as i32
    } else {
        0
    }
}

#[cfg(windows)]
pub fn local_offset_min(utc_ms: i64) -> i32 {
    use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows_sys::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTime};
    let ticks = (utc_ms + 11_644_473_600_000).saturating_mul(10_000);
    if ticks < 0 {
        return 0;
    }
    let ft = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
    unsafe {
        let mut utc: SYSTEMTIME = std::mem::zeroed();
        if FileTimeToSystemTime(&ft, &mut utc) == 0 {
            return 0;
        }
        let mut local: SYSTEMTIME = std::mem::zeroed();
        if SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut local) == 0 {
            return 0;
        }
        let mut lft: FILETIME = std::mem::zeroed();
        if SystemTimeToFileTime(&local, &mut lft) == 0 {
            return 0;
        }
        let l = (i64::from(lft.dwHighDateTime) << 32) | i64::from(lft.dwLowDateTime);
        ((l - ticks) / 10_000 / 60_000) as i32
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn local_offset_min(_utc_ms: i64) -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_offset_is_a_whole_zone_and_fixed_zones_hold() {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
        let off = HostZone::local().offset_min(now);
        assert!((-14 * 60..=14 * 60).contains(&off), "{off}");
        assert_eq!(HostZone::fixed(420).offset_min(0), 420);
    }
}
