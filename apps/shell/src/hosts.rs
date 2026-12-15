use std::sync::mpsc;
use std::time::Duration;

use core_serve::Picker;
use host_core::hosts::{HostBridge, Keychain};
use host_core::vault::Vault;
use serde_json::{Map, Value};
use tauri::{AppHandle, Manager, Webview};

use crate::state::{Shell, MAIN};

pub const LOCAL_SNAPSHOT_JS: &str =
    "(() => { const o = {}; for (let i = 0; i < localStorage.length; i++) { const k = localStorage.key(i); if (k && k.startsWith('ccm.')) o[k] = localStorage.getItem(k) } return o })()";

pub fn eval_value(webview: &Webview, js: &str, timeout: Duration) -> Option<Value> {
    let (tx, rx) = mpsc::channel();
    webview
        .eval_with_callback(js, move |raw| {
            let _ = tx.send(raw);
        })
        .ok()?;
    let raw = rx.recv_timeout(timeout).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn read_local(app: &AppHandle, deadline: Duration) -> Option<Map<String, Value>> {
    let page = || app.get_webview(MAIN);
    let local = crate::prefs::local_snapshot(&app.state::<Shell>().prefs, |js| page().and_then(|w| eval_value(&w, js, deadline)))
        .or_else(|| page().and_then(|w| eval_value(&w, LOCAL_SNAPSHOT_JS, deadline)));
    match local {
        Some(Value::Object(map)) => Some(map),
        _ => None,
    }
}

pub fn confirm(app: &AppHandle, message: &str, detail: &str, ok: &str, cancel: &str) -> bool {
    app.state::<Shell>().core.ask_ok(message, detail, ok, cancel)
}

pub struct ShellBridge {
    #[cfg_attr(not(windows), allow(dead_code))]
    app: AppHandle,
    vault: Vault,
}

impl ShellBridge {
    pub fn new(app: &AppHandle) -> ShellBridge {
        ShellBridge { app: app.clone(), vault: Vault::new(host_core::vault::secrets(), host_core::legacy::source()) }
    }
}

impl HostBridge for ShellBridge {
    fn keychain(&self) -> Option<&dyn Keychain> {
        Some(&self.vault)
    }

    fn picker(&self) -> Option<Picker> {
        Some(crate::folder_pick::picker())
    }

    fn runtime(&self) -> String {
        format!("Tauri {}", tauri::VERSION)
    }

    #[cfg(windows)]
    fn refresh_toast_health(&self) {
        crate::toast::refresh_health(&self.app);
    }
}

pub fn call(app: &AppHandle, caller: Option<&Webview>, method: &str, p: &Value) -> Result<Value, String> {
    if let Some(r) = host_core::hosts::call(&app.state::<Shell>().core, caller.map(Webview::label), method, p) {
        return r;
    }
    Ok(match method {
        "backup.restoreLocal" => crate::prefs::restore(app, p),
        _ => return Err(format!("no host for {method}")),
    })
}

#[cfg(test)]
#[path = "hosts_tests.rs"]
mod tests;
