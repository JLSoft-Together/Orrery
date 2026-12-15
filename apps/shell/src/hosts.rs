use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use core_desk::preview::gitmisc::image_mime;
use core_desk::preview::paths::{is_absolute, real_or_null};
use core_serve::Picker;
use host_core::hosts::{field, strings, HostBridge, Keychain, Unseal};
use host_core::Confirm;
use serde_json::{json, Map, Value};
use tauri::{AppHandle, Manager, Webview};

use crate::state::{Shell, MAIN};
use crate::vault::{UnsealError, Vault};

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
    app.state::<Shell>().ask_ok(message, detail, ok, cancel)
}

pub fn locale(app: &AppHandle) -> String {
    app.state::<Shell>().locale()
}

impl Keychain for Vault {
    fn available(&self) -> bool {
        Vault::available(self)
    }

    fn seal(&self, plain: &str) -> Option<String> {
        Vault::seal(self, plain)
    }

    fn unseal(&self, sealed: &str) -> Result<String, Unseal> {
        Vault::unseal(self, sealed).map_err(|e| if e == UnsealError::Legacy { Unseal::Legacy } else { Unseal::Failed })
    }

    fn first_warning(&self) -> bool {
        Vault::first_warning(self)
    }
}

pub struct ShellBridge {
    app: AppHandle,
    vault: Vault,
}

impl ShellBridge {
    pub fn new(app: &AppHandle) -> ShellBridge {
        ShellBridge { app: app.clone(), vault: Vault::new(crate::vault::secrets(), crate::legacy::source()) }
    }
}

impl HostBridge for ShellBridge {
    fn scope_confirm(&self, req: &Confirm) -> Option<bool> {
        let [ok, cancel] = req.buttons.as_slice() else { return None };
        crate::remote::scope::confirm(&req.title, &req.detail, ok, cancel)
    }

    fn ask_device(&self, owner: &str, needs: &Value) -> bool {
        crate::remote::host::ask_device(&self.app, owner, needs)
    }

    fn keychain(&self) -> Option<&dyn Keychain> {
        Some(&self.vault)
    }

    fn picker(&self) -> Option<Picker> {
        Some(crate::folder_pick::picker())
    }

    fn load_sample(&self) -> Value {
        crate::sys_sample::sample()
    }

    #[cfg(windows)]
    fn refresh_toast_health(&self) {
        crate::toast::refresh_health(&self.app);
    }
}

fn trash(p: &Value) -> bool {
    let Some(file) = field(p, "path").as_str().map(Path::new).filter(|f| f.is_absolute()) else { return false };
    trash::delete(file).is_ok()
}

fn layout_url(p: &Value) -> Value {
    let roots: Vec<String> = strings(field(p, "roots")).iter().filter_map(|r| real_or_null(r)).collect();
    let file = field(p, "file").as_str().unwrap_or_default();
    if !is_absolute(file) || !Path::new(file).is_file() || image_mime(file).is_none() {
        return Value::Null;
    }
    crate::preview_serve::url_for(file, &roots).map_or(Value::Null, |url| json!({"url": url}))
}

fn gate_file(app: &AppHandle, p: &Value) -> Result<Value, String> {
    crate::preview_host::call(app, "preview.allowed", &json!({"path": field(p, "path")})).map(|v| v.get("real").cloned().unwrap_or(Value::Null))
}

fn remote_or_off(app: &AppHandle, f: impl FnOnce(&crate::remote::Remote) -> Value) -> Value {
    app.try_state::<crate::remote::Remote>().map_or_else(|| json!({ "ok": false, "error": "off" }), |r| f(&r))
}

pub fn call(app: &AppHandle, caller: Option<&Webview>, method: &str, p: &Value) -> Result<Value, String> {
    if let Some(r) = host_core::hosts::call(&app.state::<Shell>().core, caller.map(Webview::label), method, p) {
        return r;
    }
    Ok(match method {
        "backup.restoreLocal" => crate::prefs::restore(app, p),
        "buildClean.trash" => json!(trash(p)),
        "mcpDesk.disk" => crate::disk_agent::call(app, p),
        "remote.link" => crate::remote::pane_link::call(app, p),
        "remote.offerFile" => remote_or_off(app, |r| r.offer_file(p)),
        "remote.crash" => remote_or_off(app, |r| r.push_crash(p)),
        "run.origin" => json!(crate::remote::scope::owner()),
        "layout.urlFor" => layout_url(p),
        "gate.dir" => return crate::preview_host::call(app, "preview.explorerRoot", &json!({"root": field(p, "dir")})),
        "gate.file" => return gate_file(app, p),
        m if m.starts_with("preview.") => return crate::preview_host::call(app, m, p),
        _ => return Err(format!("no host for {method}")),
    })
}

#[cfg(test)]
#[path = "hosts_tests.rs"]
mod tests;
