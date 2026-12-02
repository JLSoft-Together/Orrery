use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_opener::OpenerExt;

use crate::state::{lock, Shell};
use crate::tray_icons;
use crate::tray_state::{resolve, tooltip, Gate, Look, Step, Tips};
use crate::tray_theme;
use crate::tray_waiting;
use crate::window::{open_compact, show_main};

pub const TRAY: &str = "main";

pub fn login_supported() -> bool {
    !cfg!(debug_assertions)
}

pub fn open_at_login(app: &AppHandle) -> bool {
    login_supported() && app.autolaunch().is_enabled().unwrap_or(false)
}

pub fn set_open_at_login(app: &AppHandle, on: bool) -> bool {
    if !login_supported() {
        return false;
    }
    let _ = if on { app.autolaunch().enable() } else { app.autolaunch().disable() };
    refresh(app);
    open_at_login(app)
}

fn menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let t = app.state::<Shell>().t();
    let open = MenuItem::with_id(app, "open", t.tray_open, true, None::<&str>)?;
    let compact = MenuItem::with_id(app, "compact", t.tray_compact, true, None::<&str>)?;
    let login = CheckMenuItem::with_id(app, "login", t.tray_login, login_supported(), open_at_login(app), None::<&str>)?;
    let logs = MenuItem::with_id(app, "logs", t.tray_logs, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", t.tray_quit, true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let waiting = tray_waiting::entries(&tray_waiting::current(), t.tray_waiting);
    let lead = waiting
        .iter()
        .map(|e| MenuItem::with_id(app, e.id.as_str(), e.label.as_str(), e.enabled, None::<&str>))
        .collect::<tauri::Result<Vec<_>>>()?;
    let sep0 = PredefinedMenuItem::separator(app)?;
    let rest: [&dyn IsMenuItem<Wry>; 7] = [&open, &compact, &sep1, &login, &logs, &sep2, &quit];
    let mut all: Vec<&dyn IsMenuItem<Wry>> = lead.iter().map(|i| i as &dyn IsMenuItem<Wry>).collect();
    if !all.is_empty() {
        all.push(&sep0);
    }
    all.extend(rest);
    Menu::with_items(app, &all)
}

static GATE: Mutex<Gate> = Mutex::new(Gate::new());

#[cfg(windows)]
fn icon_size(app: &AppHandle) -> u32 {
    crate::tray_state::size_for(app.get_window(crate::state::MAIN).and_then(|win| win.scale_factor().ok()).unwrap_or(1.0))
}

#[cfg(not(windows))]
fn icon_size(_app: &AppHandle) -> u32 {
    32
}

fn want_look(app: &AppHandle, w: &tray_waiting::Waiting) -> Look {
    Look { state: resolve(w.total, w.running, w.errors), variant: tray_theme::variant(), size: icon_size(app) }
}

fn apply_icon(app: &AppHandle) {
    let Some(tray) = app.tray_by_id(TRAY) else { return };
    let want = want_look(app, &tray_waiting::current());
    let step = lock(&GATE).step(want, Instant::now());
    match step {
        Step::Skip => {}
        Step::Set(look) => {
            if let Some(icon) = tray_icons::image(look) {
                let _ = tray.set_icon(Some(icon));
            }
        }
        Step::Wait(delay) => {
            let handle = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(delay);
                lock(&GATE).release();
                apply_icon(&handle);
            });
        }
    }
}

pub fn refresh(app: &AppHandle) {
    let Some(tray) = app.tray_by_id(TRAY) else { return };
    if let Ok(m) = menu(app) {
        let _ = tray.set_menu(Some(m));
    }
    let w = tray_waiting::current();
    let t = app.state::<Shell>().t();
    let tips = Tips { waiting: t.tray_tooltip, running: t.tray_tip_running, error: t.tray_tip_error };
    let _ = tray.set_tooltip(Some(tooltip(&tips, w.total, w.running, w.errors)));
    #[cfg(target_os = "macos")]
    let _ = tray.set_title((w.total > 0).then(|| w.total.to_string()));
    apply_icon(app);
}

static CONFIRMING: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "macos")]
pub fn install_app_menu(app: &AppHandle) -> tauri::Result<()> {
    let menu = crate::mac_menu::build(app, app.state::<Shell>().t())?;
    app.set_menu(menu)?;
    app.on_menu_event(|app, event| match event.id().as_ref() {
        crate::mac_menu::QUIT_ID => quit(app),
        crate::mac_menu::CLOSE_ID => crate::mac_menu::close_focused(app),
        _ => {}
    });
    Ok(())
}

pub fn quit(app: &AppHandle) {
    if app.state::<Shell>().quitting.load(Ordering::SeqCst) || CONFIRMING.swap(true, Ordering::SeqCst) {
        return;
    }
    let handle = app.clone();
    std::thread::spawn(move || {
        let ok = crate::lifecycle::confirm_quit(&handle);
        CONFIRMING.store(false, Ordering::SeqCst);
        if ok {
            exit_now(&handle);
        }
    });
}

fn exit_now(app: &AppHandle) {
    let shell = app.state::<Shell>();
    if shell.quitting.swap(true, Ordering::SeqCst) {
        return;
    }
    if let Some(w) = app.get_window(crate::state::MAIN) {
        crate::window::save_bounds(&w);
    }
    shell.shutdown();
    app.exit(0);
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let mut b = TrayIconBuilder::with_id(TRAY).tooltip("Orrery").menu(&menu(app)?).show_menu_on_left_click(false);
    if let Some(icon) = app.default_window_icon().cloned() {
        b = b.icon(icon);
    }
    b.on_menu_event(|app, event| match event.id().as_ref() {
        "open" => show_main(app),
        "compact" => {
            let h = app.clone();
            std::thread::spawn(move || open_compact(&h));
        }
        "login" => {
            let on = !open_at_login(app);
            set_open_at_login(app, on);
        }
        "logs" => {
            let dir = app.state::<Shell>().data_dir.clone();
            let _ = app.opener().open_path(dir.to_string_lossy(), None::<&str>);
        }
        "quit" => quit(app),
        other => {
            if let Some(terminal) = tray_waiting::terminal_of(other) {
                tray_waiting::open(app, terminal.to_owned());
            }
        }
    })
    .on_tray_icon_event(|tray, event| {
        if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
            show_main(tray.app_handle());
        }
    })
    .build(app)?;
    apply_icon(app);
    Ok(())
}
