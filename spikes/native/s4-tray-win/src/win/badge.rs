use windows::Win32::Foundation::{HWND, TRUE};
use windows::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject, HGDIOBJ};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx};
use windows::Win32::UI::Shell::{ITaskbarList3, TaskbarList};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, DestroyIcon, FLASHW_ALL, FLASHW_STOP, FLASHW_TIMERNOFG, FLASHW_TRAY, FLASHWINFO, FlashWindowEx, HICON, ICONINFO,
};
use windows::core::HSTRING;

pub fn label_for(count: u32) -> String {
    match count {
        0 => String::new(),
        1..=9 => count.to_string(),
        _ => "9+".to_owned(),
    }
}

pub fn disc_bgra(size: u32) -> Vec<u8> {
    let c = size as f32 / 2.0;
    let mut px = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let d = ((x as f32 + 0.5 - c).powi(2) + (y as f32 + 0.5 - c).powi(2)).sqrt();
            if d <= c - 0.5 {
                px.extend_from_slice(&[0x30, 0x30, 0xD8, 0xFF]);
            } else {
                px.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
    }
    px
}

fn make_icon(size: u32) -> windows::core::Result<HICON> {
    let px = disc_bgra(size);
    unsafe {
        let color = CreateBitmap(size as i32, size as i32, 1, 32, Some(px.as_ptr() as *const _));
        let mask = CreateBitmap(size as i32, size as i32, 1, 1, None);
        let info = ICONINFO { fIcon: TRUE, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
        let icon = CreateIconIndirect(&info);
        let _ = DeleteObject(HGDIOBJ(color.0));
        let _ = DeleteObject(HGDIOBJ(mask.0));
        icon
    }
}

pub fn set_overlay(hwnd: HWND, count: u32) -> windows::core::Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let list: ITaskbarList3 = CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER)?;
        list.HrInit()?;
        if count == 0 {
            list.SetOverlayIcon(hwnd, HICON::default(), &HSTRING::new())
        } else {
            let icon = make_icon(16)?;
            let r = list.SetOverlayIcon(hwnd, icon, &HSTRING::from(format!("{} waiting", label_for(count))));
            let _ = DestroyIcon(icon);
            r
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Attention {
    Critical,
    Informational,
    Cancel,
}

pub fn flash(hwnd: HWND, a: Attention) -> bool {
    let (flags, count) = match a {
        Attention::Critical => (FLASHW_ALL | FLASHW_TIMERNOFG, u32::MAX),
        Attention::Informational => (FLASHW_TRAY, 3),
        Attention::Cancel => (FLASHW_STOP, 0),
    };
    let info = FLASHWINFO { cbSize: size_of::<FLASHWINFO>() as u32, hwnd, dwFlags: flags, uCount: count, dwTimeout: 0 };
    unsafe { FlashWindowEx(&info).as_bool() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_matches_the_tauri_badge() {
        assert_eq!(label_for(0), "");
        assert_eq!(label_for(1), "1");
        assert_eq!(label_for(9), "9");
        assert_eq!(label_for(10), "9+");
    }

    #[test]
    fn disc_has_transparent_corners_and_opaque_centre() {
        let px = disc_bgra(16);
        assert_eq!(&px[0..4], &[0, 0, 0, 0]);
        let mid = ((8 * 16 + 8) * 4) as usize;
        assert_eq!(px[mid + 3], 0xFF);
        assert_eq!(px.len(), 16 * 16 * 4);
    }
}
