use tray_icon::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use crate::tray_model::MenuItemModel;
use crate::tray_state::{Look, Variant};

pub fn build_menu(items: &[MenuItemModel]) -> Result<Menu, String> {
    let menu = Menu::new();
    for item in items {
        let r = match item {
            MenuItemModel::Header { id, label } => menu.append(&MenuItem::with_id(id.as_str(), label, false, None)),
            MenuItemModel::Entry { id, label, enabled } => menu.append(&MenuItem::with_id(id.as_str(), label, *enabled, None)),
            MenuItemModel::Check { id, label, enabled, checked } => menu.append(&CheckMenuItem::with_id(id.as_str(), label, *enabled, *checked, None)),
            MenuItemModel::Separator => menu.append(&PredefinedMenuItem::separator()),
        };
        r.map_err(|e| e.to_string())?;
    }
    Ok(menu)
}

pub fn icon_of(look: Look) -> Result<Icon, String> {
    let img = image::load_from_memory(crate::icons::bytes(look)).map_err(|e| e.to_string())?.into_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).map_err(|e| e.to_string())
}

pub fn create(items: &[MenuItemModel], look: Look, tooltip: &str) -> Result<TrayIcon, String> {
    TrayIconBuilder::new()
        .with_menu(Box::new(build_menu(items)?))
        .with_menu_on_left_click(false)
        .with_icon(icon_of(look)?)
        .with_tooltip(tooltip)
        .build()
        .map_err(|e| e.to_string())
}

pub fn set_menu(tray: &TrayIcon, items: &[MenuItemModel]) -> Result<(), String> {
    tray.set_menu(Some(Box::new(build_menu(items)?)));
    Ok(())
}

pub fn set_look(tray: &TrayIcon, look: Look) -> Result<(), String> {
    tray.set_icon(Some(icon_of(look)?)).map_err(|e| e.to_string())
}

pub fn system_variant() -> Variant {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::core::w;
    let mut data: u32 = 1;
    let mut size: u32 = 4;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut u32 as *mut core::ffi::c_void),
            Some(&mut size),
        )
    };
    if rc.0 != 0 {
        Variant::Mid
    } else if data == 0 {
        Variant::Dark
    } else {
        Variant::Light
    }
}
