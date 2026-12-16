use e2e_proto::{Bounds, ErrorBody};
use gpui::Window;
use image::RgbaImage;
use std::path::Path;

#[cfg(feature = "qa-shot")]
fn grab(window: &Window) -> Result<RgbaImage, ErrorBody> {
    window.render_to_image().map_err(|e| ErrorBody::unsupported(format!("render_to_image: {e}")))
}

#[cfg(all(windows, not(feature = "qa-shot")))]
fn grab(window: &Window) -> Result<RgbaImage, ErrorBody> {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Gdi::{BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleBitmap, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, ReleaseDC, SelectObject};
    use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};
    use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

    let hwnd = crate::os::dwm::hwnd_of(window).ok_or_else(|| ErrorBody::unsupported("no hwnd"))?;
    let mut rc = RECT::default();
    unsafe { GetClientRect(hwnd, &mut rc) }.map_err(|e| ErrorBody::unsupported(format!("GetClientRect: {e}")))?;
    let (w, h) = ((rc.right - rc.left).max(0), (rc.bottom - rc.top).max(0));
    if w == 0 || h == 0 {
        return Err(ErrorBody::unsupported("empty client area"));
    }
    let mut buf = vec![0u8; (w * h * 4) as usize];
    let printed = unsafe {
        let screen = GetDC(None);
        let mem = CreateCompatibleDC(Some(screen));
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(mem, bmp.into());
        let ok = PrintWindow(hwnd, mem, PRINT_WINDOW_FLAGS(0x3)).as_bool();
        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader = BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() };
        let rows = GetDIBits(mem, bmp, 0, h as u32, Some(buf.as_mut_ptr().cast()), &mut bmi, DIB_RGB_COLORS);
        SelectObject(mem, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
        ReleaseDC(None, screen);
        ok && rows > 0
    };
    if !printed {
        return Err(ErrorBody::unsupported("PrintWindow failed"));
    }
    for px in buf.chunks_exact_mut(4) {
        px.swap(0, 2);
        px[3] = 255;
    }
    RgbaImage::from_raw(w as u32, h as u32, buf).ok_or_else(|| ErrorBody::unsupported("bad bitmap size"))
}

#[cfg(all(not(windows), not(feature = "qa-shot")))]
fn grab(_window: &Window) -> Result<RgbaImage, ErrorBody> {
    Err(ErrorBody::unsupported("screenshot needs Windows or feature qa-shot"))
}

pub fn crop_rect(b: &Bounds, scale: f64, w: u32, h: u32) -> Option<(u32, u32, u32, u32)> {
    let x = (b.x * scale).max(0.0).floor() as u32;
    let y = (b.y * scale).max(0.0).floor() as u32;
    if x >= w || y >= h {
        return None;
    }
    let cw = ((b.w * scale).ceil() as u32).min(w - x);
    let ch = ((b.h * scale).ceil() as u32).min(h - y);
    (cw > 0 && ch > 0).then_some((x, y, cw, ch))
}

pub fn safe_name(name: &str) -> Option<String> {
    let ok = !name.is_empty() && name.len() <= 120 && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) && !name.starts_with('.');
    ok.then(|| name.to_owned())
}

pub fn save(window: &Window, element: Option<&Bounds>, scale: Option<f64>, out_dir: &Path, name: &str) -> Result<(String, u32, u32), ErrorBody> {
    let name = safe_name(name).ok_or_else(|| ErrorBody::bad_args("bad screenshot name"))?;
    let mut img = grab(window)?;
    let pixel = f64::from(window.scale_factor());
    if let Some(b) = element {
        let (x, y, w, h) = crop_rect(b, pixel, img.width(), img.height()).ok_or_else(|| ErrorBody::new(e2e_proto::ErrorCode::Offscreen, "element outside window"))?;
        img = image::imageops::crop_imm(&img, x, y, w, h).to_image();
    }
    if let Some(s) = scale.filter(|s| (*s - 1.0).abs() > f64::EPSILON && *s > 0.0) {
        let (w, h) = (((f64::from(img.width()) * s).round() as u32).max(1), ((f64::from(img.height()) * s).round() as u32).max(1));
        img = image::imageops::resize(&img, w, h, image::imageops::FilterType::Triangle);
    }
    std::fs::create_dir_all(out_dir).map_err(|e| ErrorBody::bad_args(format!("out dir: {e}")))?;
    let path = out_dir.join(format!("{name}.png"));
    img.save(&path).map_err(|e| ErrorBody::bad_args(format!("save png: {e}")))?;
    Ok((path.display().to_string(), img.width(), img.height()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_rect_clamps_to_image() {
        let b = Bounds { x: 10.0, y: 10.0, w: 100.0, h: 100.0 };
        assert_eq!(crop_rect(&b, 2.0, 100, 100), Some((20, 20, 80, 80)));
        assert_eq!(crop_rect(&b, 1.0, 50, 50), Some((10, 10, 40, 40)));
        assert_eq!(crop_rect(&b, 1.0, 5, 5), None);
    }

    #[test]
    fn names_cannot_escape_the_out_dir() {
        assert!(safe_name("shot-1_a.b").is_some());
        for bad in ["", "../x", "a/b", "a\\b", ".hidden", "x y"] {
            assert!(safe_name(bad).is_none(), "{bad}");
        }
    }
}
