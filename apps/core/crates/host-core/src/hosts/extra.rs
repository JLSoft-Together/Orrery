use serde_json::{json, Value};

use super::{field, path_value, pick, pick_one, strings};
use crate::core::HostCore;
use crate::sync::lock;
use crate::text::desk::desk_text;
use crate::text::host_extra::extra_text;
use crate::ui::{Pick, SaveAs, UserDir};

const PROMPTS_FILE: &str = "orrery-prompts.json";

fn str_of<'a>(p: &'a Value, key: &str) -> &'a str {
    field(p, key).as_str().unwrap_or("")
}

fn ask(core: &HostCore, (title, detail, ok): (String, String, String)) -> bool {
    let cancel = extra_text(&core.locale()).cancel();
    core.ask_ok(&title, &detail, &ok, &cancel)
}

pub fn ext_plan(p: &Value) -> (String, Vec<String>, Option<String>, Option<String>) {
    let kind = match str_of(p, "kind") {
        k @ ("install" | "remove" | "source") => k,
        _ => "install",
    };
    let scope = field(p, "scope").as_str().filter(|s| matches!(*s, "user" | "project" | "local")).map(str::to_owned);
    let dir = field(p, "dir").as_str().map(str::to_owned);
    (kind.to_owned(), strings(field(p, "commands")), scope, dir)
}

fn ext_confirm(core: &HostCore, p: &Value) -> bool {
    let t = extra_text(&core.locale());
    let (kind, commands, scope, dir) = ext_plan(p);
    let place = t.ext_where(scope.as_deref(), dir.as_deref());
    ask(core, t.ext(&kind, &place, &commands))
}

fn res_confirm(core: &HostCore, p: &Value) -> bool {
    let items = field(p, "items").as_array().cloned().unwrap_or_default();
    if items.is_empty() {
        return false;
    }
    let loc = core.locale();
    let lines = desk_text(&loc).kill_lines(&items);
    ask(core, extra_text(&loc).res_kill(&items, &lines))
}

fn avd_stop(core: &HostCore, p: &Value) -> bool {
    let avd = str_of(p, "avd");
    !avd.is_empty() && core.call_inside("ccm:avd-stop", json!([avd])).is_ok_and(|v| v["ok"] == Value::Bool(true))
}

fn prompts_dialog(core: &HostCore, save: bool) -> Value {
    if let Some(f) = super::e2e("CCM_E2E_PROMPTS_FILE") {
        return json!(f);
    }
    let (title, filter) = extra_text(&core.locale()).prompts(save);
    let filters = vec![(filter.to_owned(), vec!["json".to_owned()])];
    let ui = core.ui();
    if save {
        let req = SaveAs { title: Some(title.to_owned()), start: ui.user_dir(UserDir::Document), name: Some(PROMPTS_FILE.to_owned()), filters };
        return path_value(ui.save_as(&req));
    }
    pick_one(core, &Pick { filters, ..pick(Some(title.to_owned()), false) })
}

pub fn parse_ioreg_idle(out: &str) -> Option<f64> {
    let line = out.lines().find(|l| l.contains("\"HIDIdleTime\""))?;
    let ns: f64 = line.rsplit('=').next()?.trim().parse().ok()?;
    Some(ns / 1e9)
}

#[cfg(target_os = "macos")]
fn system_idle() -> f64 {
    std::process::Command::new("/usr/sbin/ioreg")
        .args(["-c", "IOHIDSystem", "-r", "-d", "1", "-k", "HIDIdleTime"])
        .output()
        .ok()
        .and_then(|o| parse_ioreg_idle(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or(0.0)
}

#[cfg(windows)]
fn system_idle() -> f64 {
    #[repr(C)]
    struct LastInputInfo {
        cb_size: u32,
        dw_time: u32,
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetLastInputInfo(plii: *mut LastInputInfo) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetTickCount() -> u32;
    }
    let mut info = LastInputInfo { cb_size: std::mem::size_of::<LastInputInfo>() as u32, dw_time: 0 };
    if unsafe { GetLastInputInfo(&mut info) } == 0 {
        return 0.0;
    }
    f64::from(unsafe { GetTickCount() }.wrapping_sub(info.dw_time)) / 1000.0
}

#[cfg(not(any(target_os = "macos", windows)))]
fn system_idle() -> f64 {
    0.0
}

pub fn e2e_idle(raw: Option<String>) -> Option<f64> {
    raw.filter(|v| !v.trim().is_empty()).and_then(|v| v.trim().parse::<f64>().ok()).filter(|n| n.is_finite() && *n >= 0.0)
}

pub fn idle_seconds() -> f64 {
    e2e_idle(std::env::var("CCM_E2E_IDLE_S").ok()).unwrap_or_else(system_idle)
}

pub fn bridge_command(install: &Value, key: &str) -> Value {
    install[key]["command"].as_str().filter(|c| !c.is_empty()).map_or(Value::Null, |c| json!(c))
}

fn bridge(core: &HostCore, key: &str) -> Value {
    let mut cache = lock(&core.hosts.bridge_cache);
    if cache.is_none() {
        if let Ok(v) = core.call_inside("desk:bridge-install", json!([{}])) {
            if v["ok"] == Value::Bool(true) {
                *cache = Some(v);
            }
        }
    }
    cache.as_ref().map_or(Value::Null, |v| bridge_command(v, key))
}

pub fn bridge_commands(core: &HostCore) -> Value {
    json!({ "statusline": bridge(core, "statusline"), "hook": bridge(core, "hook") })
}

pub fn call(core: &HostCore, _caller: Option<&str>, method: &str, p: &Value) -> Option<Result<Value, String>> {
    if method.starts_with("telegram.") {
        return super::telegram::call(core, method, p);
    }
    let t = || extra_text(&core.locale());
    let v = match method {
        "extensions.confirm" => json!(ext_confirm(core, p)),
        "statusline.command" => bridge(core, "statusline"),
        "hooks.command" => bridge(core, "hook"),
        "statusline.confirm" => json!(ask(core, t().statusline(str_of(p, "file"), str_of(p, "planned"), field(p, "other") == &Value::Bool(true)))),
        "hooks.confirm" => json!(ask(core, t().hooks(str_of(p, "file"), str_of(p, "planned"), field(p, "on") == &Value::Bool(true)))),
        "claudeHooks.confirmWrite" => json!(ask(core, t().hook_toggle(str_of(p, "action") == "enable", str_of(p, "event"), str_of(p, "file"), str_of(p, "diff")))),
        "claudeHooks.confirmTest" => json!(ask(core, t().hook_test(str_of(p, "event"), str_of(p, "text"), str_of(p, "cwd")))),
        "github.confirmRemove" => json!(ask(core, t().gh_remove(str_of(p, "login")))),
        "resources.confirm" => json!(res_confirm(core, p)),
        "resources.avdStop" => json!(avd_stop(core, p)),
        "deepseek.confirm" => json!(ask(core, t().deepseek(p))),
        "release.confirmBump" => json!(ask(core, t().release_bump(p))),
        "restore.saveDialog" => prompts_dialog(core, true),
        "restore.openDialog" => prompts_dialog(core, false),
        "disk.open" => json!(!str_of(p, "dir").is_empty() && core.ui().open_path(str_of(p, "dir").as_ref())),
        "phone.idle" => json!(idle_seconds()),
        "phone.locale" => json!(core.locale()),
        _ => return None,
    };
    Some(Ok(v))
}

#[cfg(test)]
mod tests;
