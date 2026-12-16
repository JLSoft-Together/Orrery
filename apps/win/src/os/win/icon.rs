use windows::Win32::Foundation::HINSTANCE;
use windows::Win32::Graphics::Gdi::{BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS, DeleteObject};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconFromResourceEx, CreateIconIndirect, DestroyIcon, GetSystemMetrics, HICON, ICONINFO, IDI_APPLICATION, IMAGE_ICON, LR_DEFAULTCOLOR, LR_SHARED, LoadIconW, LoadImageW,
    SM_CXSMICON, SM_CYSMICON,
};
use windows::core::PCWSTR;

use crate::os::badge::badge_rgba;

const APP_ICON_ID: usize = 1;

pub fn small_size() -> i32 {
    let cx = unsafe { GetSystemMetrics(SM_CXSMICON) };
    if cx > 0 { cx } else { 16 }
}

pub fn app_icon() -> HICON {
    let (cx, cy) = unsafe { (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON)) };
    let module = unsafe { GetModuleHandleW(None) }.ok();
    let loaded = module.and_then(|m| unsafe { LoadImageW(Some(HINSTANCE(m.0)), PCWSTR(APP_ICON_ID as *const u16), IMAGE_ICON, cx, cy, LR_SHARED) }.ok());
    match loaded {
        Some(h) => HICON(h.0),
        None => unsafe { LoadIconW(None, IDI_APPLICATION) }.unwrap_or_default(),
    }
}

pub struct OwnedIcon(pub HICON);

impl Drop for OwnedIcon {
    fn drop(&mut self) {
        let _ = unsafe { DestroyIcon(self.0) };
    }
}

pub fn badge_icon(count: usize) -> Option<OwnedIcon> {
    let size = small_size().clamp(16, 64) as u32;
    rgba_icon(size, &badge_rgba(size, count))
}

pub fn png_icon(png: &[u8], size: i32) -> Option<OwnedIcon> {
    unsafe { CreateIconFromResourceEx(png, true, 0x0003_0000, size, size, LR_DEFAULTCOLOR) }.ok().map(OwnedIcon)
}

pub fn rgba_icon(size: u32, rgba: &[u8]) -> Option<OwnedIcon> {
    if rgba.len() != (size * size * 4) as usize {
        return None;
    }
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size as i32,
            biHeight: -(size as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits: *mut core::ffi::c_void = core::ptr::null_mut();
    let color = unsafe { CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0) }.ok()?;
    if bits.is_null() {
        let _ = unsafe { DeleteObject(color.into()) };
        return None;
    }
    let dst = unsafe { core::slice::from_raw_parts_mut(bits.cast::<u8>(), rgba.len()) };
    for (d, s) in dst.as_chunks_mut::<4>().0.iter_mut().zip(rgba.as_chunks::<4>().0) {
        *d = [s[2], s[1], s[0], s[3]];
    }
    let stride = size.div_ceil(16) as usize * 2;
    let zeros = vec![0u8; stride * size as usize];
    let mask = unsafe { CreateBitmap(size as i32, size as i32, 1, 1, Some(zeros.as_ptr().cast())) };
    let icon_info = ICONINFO { fIcon: true.into(), xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
    let icon = unsafe { CreateIconIndirect(&icon_info) };
    let _ = unsafe { DeleteObject(color.into()) };
    let _ = unsafe { DeleteObject(mask.into()) };
    icon.ok().map(OwnedIcon)
}
