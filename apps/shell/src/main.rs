#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod badge;
mod bug_report;
mod capture;
mod ccm;
mod chat_ipc;
mod config;
mod desk;
mod disk_guard;
mod disk_host;
mod disk_map;
mod disk_move;
mod disk_move_tree;
mod disk_apps;
mod disk_apps_left;
mod disk_apps_reg;
mod disk_agent;
mod disk_clean;
mod disk_clean_dev;
mod disk_clean_sys;
mod disk_clean_text;
mod disk_ram;
mod sys_sample;
mod disk_organize;
mod disk_organize_fs;
mod disk_organize_junk;
mod disk_organize_log;
mod disk_organize_rules;
mod disk_pick;
mod disk_snap;
mod drop_paths;
mod e2e_cdp;
mod folder_pick;
mod files_ipc;
mod guest;
mod guest_ipc;
mod hosts;
mod legacy;
mod mac_menu;
mod mac_move;
#[cfg(not(windows))]
mod mac_note;
mod native;
mod page_workspace;
mod preview_access;
mod preview_files;
mod preview_grants;
mod preview_host;
mod preview_ipc;
mod preview_serve;
mod preview_watch;
mod prefs;
mod remote;
mod shot;
mod secret_store;
mod state;
mod tauri_ui;
#[cfg(windows)]
mod toast;
mod tray;
mod tray_icons;
mod vault;
mod wake;
mod webstorage;
mod window;

use host_core::text::{disk as disk_text, disk_move as disk_move_text, preview as preview_text};
use host_core::tray_state::theme as tray_theme;
use host_core::{appearance, log, mac_env, mem_log, pty, serve, strings, tray_state};

use std::sync::Arc;

use host_core::{HostConfig, HostCore, ShellKind};

use tauri::ipc::CapabilityBuilder;
use tauri::{AppHandle, Manager, RunEvent};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

use crate::config::ShellConfig;
use crate::serve::ServeError;
use crate::state::{Shell, MAIN};
use crate::tauri_ui::TauriUi;

fn context() -> tauri::Context<tauri::Wry> {
    tauri::generate_context!()
}

fn fail(message: String) -> ! {
    eprintln!("[shell] {message}");
    let _ = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            app.dialog().message(message.clone()).title("Orrery").kind(MessageDialogKind::Error).blocking_show();
            app.handle().exit(1);
            Ok(())
        })
        .run(context());
    std::process::exit(1)
}

fn capability(app: &AppHandle, origin: &str) -> tauri::Result<()> {
    let cap = CapabilityBuilder::new("app")
        .remote(format!("{origin}/*"))
        .windows([MAIN, window::COMPACT])
        .permission("core:default")
        .permission("core:window:allow-start-dragging")
        .permission("core:window:allow-internal-toggle-maximize")
        .permission("allow-ccm");
    app.add_capability(cap)?;
    let guests = CapabilityBuilder::new("guest")
        .webview("guest-*")
        .remote("http://*".into())
        .remote("http://*:*".into())
        .remote("https://*".into())
        .remote("https://*:*".into())
        .permission("allow-guest");
    app.add_capability(guests)
}

fn second_instance(app: &AppHandle, args: Vec<String>) {
    match host_core::links::link_in(&args) {
        Some(link) => host_core::links::handle(&app.state::<Shell>().core, &link),
        None => window::show_main(app),
    }
}

fn main() {
    #[cfg(target_os = "macos")]
    mac_env::adopt_login_shell_path();
    let args: Vec<String> = std::env::args().collect();
    let cfg = ShellConfig::from_env(&args).unwrap_or_else(|e| fail(e));
    let core = HostCore::prepare(HostConfig {
        version: config::APP_VERSION.into(),
        serve: cfg.serve.clone(),
        data_dir: cfg.data_dir.clone(),
        core_bin: cfg.core_bin.clone(),
        port: cfg.port,
        app_key: cfg.key.clone(),
    })
    .unwrap_or_else(|e| fail(e.to_string()));
    let t = core.t();
    mem_log::spawn(disk_ram::memory);
    let desk = desk::boot(&desk::env_for(&cfg.data_dir, config::APP_VERSION));
    match core.start_serve(Some(folder_pick::picker())) {
        Ok(_) => {}
        Err(ServeError::PortInUse) => fail(t.port_in_use.replace("{port}", &cfg.port.to_string())),
        Err(e) => fail(t.start_failed.replace("{reason}", &format!("{e:?}"))),
    }
    let origin = core.origin.clone();
    let prefs = prefs::open(&cfg.data_dir).unwrap_or_else(|e| fail(e));
    prefs::start_writer(&prefs);
    prefs::install_panic_hook(prefs.clone());
    let shell = Shell::new(
        core.clone(),
        cfg.webview_dir.clone(),
        webstorage::with_import(&cfg.data_dir, &origin, window::init_script(&origin, &prefs.boot_value())),
        prefs,
    );
    let hidden = cfg.hidden;
    let core_bin = cfg.core_bin.clone();
    let first_link = host_core::links::link_in(&args);
    let mut builder = tauri::Builder::default();
    if !config::e2e_isolated() {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| second_instance(app, argv)));
    }
    let app = builder
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--hidden"])))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(shell)
        .manage(guest::Guests::default())
        .invoke_handler(tauri::generate_handler![ccm::ccm, guest_ipc::guest])
        .on_window_event(window::on_window_event)
        .setup(move |app| {
            let handle = app.handle().clone();
            let page = {
                let shell = handle.state::<Shell>();
                let _ = shell.page_app.set(handle.clone());
                shell.page.clone()
            };
            core.use_page(page.clone());
            core.attach(Arc::new(TauriUi::new(handle.clone())), ShellKind::Page(page));
            capability(&handle, &origin)?;
            folder_pick::install(&handle);
            desk::wire(&handle, desk);
            remote::host::install(&handle);
            disk_map::manage(&handle, core_bin.clone());
            disk_organize::start(&handle);
            let stopping = handle.clone();
            core.before_stop(move || {
                remote::host::shutdown(&stopping);
                let shell = stopping.state::<Shell>();
                host_core::power::dispose(&shell.core);
                disk_map::stop(&stopping);
                disk_organize::stop(&stopping);
                disk_clean::stop(&stopping);
                shell.clean_desk();
            });
            window::create_main(&handle, hidden).map_err(std::io::Error::other)?;
            tray::create(&handle)?;
            #[cfg(target_os = "macos")]
            tray::install_app_menu(&handle)?;
            #[cfg(target_os = "macos")]
            {
                let mover = handle.clone();
                std::thread::spawn(move || {
                    if mac_move::offer(&mover) {
                        mover.state::<Shell>().shutdown();
                        mover.exit(0);
                    }
                });
            }
            e2e_cdp::start(&handle);
            let links_app = handle.clone();
            app.deep_link().on_open_url(move |event| {
                for url in event.urls() {
                    host_core::links::handle(&links_app.state::<Shell>().core, url.as_str());
                }
            });
            if let Some(link) = first_link.clone() {
                host_core::links::handle(&handle.state::<Shell>().core, &link);
            }
            Ok(())
        })
        .build(context())
        .unwrap_or_else(|e| fail(e.to_string()));
    app.run(|app, event| match event {
        RunEvent::ExitRequested { api, code, .. } => {
            if code.is_none() && !app.state::<Shell>().quitting.load(std::sync::atomic::Ordering::SeqCst) {
                api.prevent_exit();
                #[cfg(target_os = "macos")]
                tray::quit(app);
            }
        }
        RunEvent::Exit => app.state::<Shell>().shutdown(),
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { has_visible_windows: false, .. } => window::show_main(app),
        _ => {}
    });
}
