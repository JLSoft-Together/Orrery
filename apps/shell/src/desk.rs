use std::path::Path;
use std::sync::Arc;

use core_desk::{Desk, DeskEnv};
use host_core::desk_wire::{EmitHook, HostCall, RUN_EVENT};
use host_core::episodes::EpisodeHooks;
use serde_json::Value;
use tauri::{AppHandle, Manager, Webview};

pub use host_core::desk_wire::is_page_channel;

use crate::hosts;
use crate::state::Shell;

pub fn env_for(data_dir: &Path, version: &str) -> DeskEnv {
    host_core::desk_wire::env_for(data_dir, version)
}

pub fn boot(env: &DeskEnv) -> Desk {
    host_core::desk_wire::boot(env)
}

pub fn wire(app: &AppHandle, desk: Desk) {
    app.state::<Shell>().core.set_bridge(Arc::new(hosts::ShellBridge::new(app)));
    crate::preview_ipc::manage(app);
    let host_app = app.clone();
    let host: HostCall = Arc::new(move |caller, method, params| {
        let page = caller.and_then(|label| host_app.get_webview(label));
        hosts::call(&host_app, page.as_ref(), method, params)
    });
    let remote_app = app.clone();
    let on_emit: EmitHook = Arc::new(move |event, payload| {
        if event == core_desk::prompts::CHANGED {
            crate::remote::host::prompts_changed(&remote_app, payload);
        }
        if event == RUN_EVENT {
            crate::remote::host::run_event(&remote_app, payload);
        }
    });
    host_core::desk_wire::wire(&app.state::<Shell>().core, desk, host, on_emit);
    app.state::<Shell>().core.start_mcp();
    let core = app.state::<Shell>().core.clone();
    core.boot_run();
    host_core::menu_toast::install(&core);
    #[cfg(not(windows))]
    if host_core::menu_toast::real(&core) {
        crate::mac_note::install(app);
    }
    start_episodes(app);
    host_core::power::watch(&core);
    host_core::toast::refresh_health(&core);
    core.migrate_bridges();
    let boot = app.clone();
    std::thread::spawn(move || {
        if let Err(e) = boot.state::<Shell>().call_inside("desk:update-start", Value::Null) {
            eprintln!("[shell] update start: {e}");
        }
    });
}

fn start_episodes(app: &AppHandle) {
    let (weak, tg_app, disk_app) = (Arc::downgrade(&app.state::<Shell>().core), app.clone(), app.clone());
    let hooks = EpisodeHooks {
        host_message: Box::new(move |msg| {
            let Some(core) = weak.upgrade() else { return };
            if msg.get("type").and_then(Value::as_str) == Some("busy") {
                host_core::power::busy(&core, msg);
            } else {
                host_core::toast::handle(&core, msg);
            }
        }),
        telegram: Box::new(move |msg| {
            if let Some(r) = tg_app.try_state::<crate::remote::Remote>() {
                r.note_episode(msg);
            }
        }),
        disk_alert: Box::new(move || {
            let Some(m) = disk_app.try_state::<crate::disk_map::DiskState>().map(|s| s.0.clone()) else { return };
            let app = disk_app.clone();
            let spawned = std::thread::Builder::new().name("disk-alert-report".into()).spawn(move || m.snap.on_alert(&app, &m));
            if let Err(e) = spawned {
                eprintln!("[shell] disk-alert-report: {e}");
            }
        }),
    };
    host_core::episodes::start(&app.state::<Shell>().core, hooks);
}

pub fn emit_app(app: &AppHandle, event: &str, payload: Value) {
    app.state::<Shell>().emit(event, payload);
}

pub fn call_inside(app: &AppHandle, channel: &str, args: Value) -> Result<Value, String> {
    app.state::<Shell>().call_inside(channel, args)
}

pub async fn dispatch(app: AppHandle, webview: Webview, channel: String, args: Vec<Value>) -> Result<Value, String> {
    if !is_page_channel(&channel) {
        return Err(format!("not ported: {channel}"));
    }
    let label = webview.label().to_owned();
    tauri::async_runtime::spawn_blocking(move || app.state::<Shell>().call_desk(Some(&label), &channel, Value::Array(args)))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_desk_channels_exist_in_the_generated_shim() {
        let shim = include_str!("shim.js");
        let dir = std::env::temp_dir().join(format!("orrery-shell-desk-shim-{}", std::process::id()));
        for c in boot(&env_for(&dir, "1.0.0")).channels().iter().filter(|c| is_page_channel(c)) {
            assert!(shim.contains(&format!("\"{c}\"")), "{c}");
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}
