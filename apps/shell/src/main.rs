#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod attention;
mod badge;
mod bug_report;
mod capture;
mod ccm;
mod chat_ipc;
mod collector;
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
mod episodes;
mod folder_pick;
mod files_ipc;
mod guest;
mod guest_ipc;
mod host_devices;
mod host_extra;
mod host_run;
mod hosts;
mod legacy;
mod lifecycle;
mod links;
mod mac_menu;
mod mac_move;
mod mac_note;
mod mcp;
mod menu_toast;
mod native;
mod notice;
mod preview_access;
mod preview_files;
mod preview_grants;
mod preview_host;
mod preview_ipc;
mod preview_serve;
mod preview_watch;
mod pty;
mod power;
mod prefs;
mod remote;
mod serve;
mod shot;
mod secret_store;
mod state;
mod toast;
mod tray;
mod tray_icons;
mod tray_waiting;
mod update_host;
mod vault;
mod wake;
mod web_gate;
mod webstorage;
mod window;

use host_core::agent_env::{presets, shell_init, shim};
use host_core::pty::branch as pty_branch;
use host_core::text::{desk as desk_text, disk as disk_text, disk_move as disk_move_text, preview as preview_text};
use host_core::tray_state::theme as tray_theme;
use host_core::{appearance, log, mac_env, mem_log, stdio, strings, tray_state, worktree};

use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

use tauri::ipc::CapabilityBuilder;
use tauri::{AppHandle, Manager, RunEvent};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

use crate::config::ShellConfig;
use crate::serve::{Serve, ServeError};
use crate::state::{Shell, MAIN};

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

fn main() {
    #[cfg(target_os = "macos")]
    mac_env::adopt_login_shell_path();
    let args: Vec<String> = std::env::args().collect();
    let cfg = ShellConfig::from_env(&args).unwrap_or_else(|e| fail(e));
    let appearance = appearance::Store::open(cfg.data_dir.join("shell-appearance.json"));
    let t = strings::strings(appearance.locale());
    let _ = std::fs::create_dir_all(&cfg.data_dir);
    log::install(&cfg.data_dir, config::APP_VERSION);
    mem_log::spawn(disk_ram::memory);
    let desk = desk::boot(&desk::env_for(&cfg.data_dir, config::APP_VERSION));
    let serve = match Serve::start(cfg.serve.clone()) {
        Ok(s) => s,
        Err(ServeError::PortInUse) => fail(t.port_in_use.replace("{port}", &cfg.port.to_string())),
        Err(e) => fail(t.start_failed.replace("{reason}", &format!("{e:?}"))),
    };
    let origin = cfg.origin();
    let prefs = prefs::open(&cfg.data_dir).unwrap_or_else(|e| fail(e));
    prefs::start_writer(&prefs);
    prefs::install_panic_hook(prefs.clone());
    let shell = Shell {
        port: cfg.port,
        key: cfg.key.clone(),
        origin: origin.clone(),
        data_dir: cfg.data_dir.clone(),
        webview_dir: cfg.webview_dir.clone(),
        init_script: webstorage::with_import(&cfg.data_dir, &origin, window::init_script(&origin, &prefs.boot_value())),
        pty: pty::PtyHost::new(cfg.core_bin.clone(), origin.clone(), config::APP_VERSION.into(), cfg.data_dir.join("pty.log")),
        serve: Mutex::new(Some(serve)),
        serve_cfg: cfg.serve.clone(),
        look: Mutex::new(appearance),
        replies: Mutex::new(HashMap::new()),
        gate: state::WebGate::default(),
        link_times: Mutex::new(Vec::new()),
        quitting: AtomicBool::new(false),
        stopped: AtomicBool::new(false),
        before_stop: Mutex::new(None),
        prefs,
    };
    let hidden = cfg.hidden;
    let core_bin = cfg.core_bin.clone();
    let first_link = links::link_in(&args);
    let mut builder = tauri::Builder::default();
    if !config::e2e_isolated() {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| links::second_instance(app, argv)));
    }
    let app = builder
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--hidden"])))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(shell)
        .manage(desk)
        .manage(guest::Guests::default())
        .manage(links::LinkGate::default())
        .invoke_handler(tauri::generate_handler![ccm::ccm, guest_ipc::guest])
        .on_window_event(window::on_window_event)
        .setup(move |app| {
            let handle = app.handle().clone();
            capability(&handle, &origin)?;
            folder_pick::install(&handle);
            desk::wire(&handle);
            remote::host::install(&handle);
            disk_map::manage(&handle, core_bin.clone());
            disk_organize::start(&handle);
            let stopping = handle.clone();
            *state::lock(&handle.state::<Shell>().before_stop) = Some(Box::new(move || {
                remote::host::shutdown(&stopping);
                power::dispose(&stopping);
                lifecycle::clean(&stopping)
            }));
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
                    links::handle(&links_app, url.as_str());
                }
            });
            if let Some(link) = first_link.clone() {
                links::handle(&handle, &link);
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
