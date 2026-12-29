use super::icon::OwnedIcon;
use crate::os::browsers::{RawBrowser, arrange, exe_of, icon_of, openable};
use crate::vm::browsers::{Browser, BrowserHost};
use gpui::RenderImage;
use image::{Frame, RgbaImage};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, OnceLock};
use windows::Win32::Graphics::Gdi::{BI_RGB, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits, HBITMAP, ReleaseDC};
use windows::Win32::UI::WindowsAndMessaging::{GetIconInfo, HICON, ICONINFO, PrivateExtractIconsW};
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

const CLIENTS: &str = r"SOFTWARE\Clients\StartMenuInternet";
const CHOICE: &str = r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https\UserChoice";
const SIDE: i32 = 32;

#[derive(Default)]
pub struct WinBrowsers {
    list: OnceLock<Vec<(RawBrowser, Browser)>>,
}

impl WinBrowsers {
    fn found(&self) -> &[(RawBrowser, Browser)] {
        self.list.get_or_init(|| {
            let default = text(CURRENT_USER, CHOICE, "ProgId");
            let raw = [LOCAL_MACHINE, CURRENT_USER].into_iter().flat_map(registered).collect();
            arrange(raw, default.as_deref())
                .into_iter()
                .map(|r| {
                    let shown = Browser { id: r.id(), name: r.name.clone(), icon: r.icon.as_deref().and_then(icon_of).and_then(|(p, i)| icon_image(&p, i)).or_else(|| icon_image(&r.exe, 0)) };
                    (r, shown)
                })
                .collect()
        })
    }
}

impl BrowserHost for WinBrowsers {
    fn list(&self) -> Vec<Browser> {
        self.found().iter().map(|(_, b)| b.clone()).collect()
    }

    fn open(&self, id: &str, url: &str) -> bool {
        let Some((raw, _)) = self.found().iter().find(|(_, b)| b.id == id).filter(|_| openable(url)) else { return false };
        Command::new(&raw.exe).arg(url).creation_flags(0x0800_0000).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().is_ok()
    }
}

fn text(root: &Key, path: &str, name: &str) -> Option<String> {
    root.open(path).ok()?.get_string(name).ok().filter(|v| !v.trim().is_empty())
}

fn registered(root: &Key) -> Vec<RawBrowser> {
    let Ok(clients) = root.open(CLIENTS) else { return Vec::new() };
    let Ok(keys) = clients.keys() else { return Vec::new() };
    keys.filter_map(|key| {
        let at = format!(r"{CLIENTS}\{key}");
        let exe = exe_of(&text(root, &format!(r"{at}\shell\open\command"), "")?).filter(|e| e.is_file())?;
        Some(RawBrowser {
            name: text(root, &at, "").unwrap_or(key),
            exe,
            icon: text(root, &format!(r"{at}\DefaultIcon"), ""),
            prog_id: text(root, &format!(r"{at}\Capabilities\URLAssociations"), "https"),
        })
    })
    .collect()
}

fn icon_image(file: &Path, index: i32) -> Option<Arc<RenderImage>> {
    let wide: Vec<u16> = file.as_os_str().encode_wide().collect();
    let mut path = [0u16; 260];
    path[..259].get_mut(..wide.len())?.copy_from_slice(&wide);
    let mut icons = [HICON::default()];
    let got = unsafe { PrivateExtractIconsW(&path, index, SIDE, SIDE, Some(&mut icons), None, 0) };
    if got == 0 || got == u32::MAX || icons[0].is_invalid() {
        return None;
    }
    let icon = OwnedIcon(icons[0]);
    let mut info = ICONINFO::default();
    unsafe { GetIconInfo(icon.0, &mut info) }.ok()?;
    let pixels = bgra(info.hbmColor);
    for bitmap in [info.hbmColor, info.hbmMask] {
        if !bitmap.is_invalid() {
            let _ = unsafe { DeleteObject(bitmap.into()) };
        }
    }
    let image = RgbaImage::from_raw(SIDE as u32, SIDE as u32, pixels?)?;
    Some(Arc::new(RenderImage::new(vec![Frame::new(image)])))
}

fn bgra(bitmap: HBITMAP) -> Option<Vec<u8>> {
    if bitmap.is_invalid() {
        return None;
    }
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: SIDE,
            biHeight: -SIDE,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut out = vec![0u8; (SIDE * SIDE * 4) as usize];
    let screen = unsafe { GetDC(None) };
    let rows = unsafe { GetDIBits(screen, bitmap, 0, SIDE as u32, Some(out.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS) };
    unsafe { ReleaseDC(None, screen) };
    (rows == SIDE && out.iter().skip(3).step_by(4).any(|a| *a > 0)).then_some(out)
}
