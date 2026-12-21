pub mod confirm;
pub mod devices;
pub mod extra;
pub mod gate;
pub mod run;
pub mod telegram;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use core_serve::Picker;
use serde_json::{json, Value};

use crate::core::HostCore;
use crate::text::desk::desk_text;
use crate::ui::{Confirm, DialogKind, Notice, Pick, SaveAs};
use crate::update::Prepared;

pub const READ_LOCAL: Duration = Duration::from_secs(3);
const RELAUNCH_DELAY: Duration = Duration::from_millis(200);
const BACKUP_FILTER: &str = "Orrery backup";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unseal {
    Legacy,
    Failed,
}

pub trait Keychain: Send + Sync {
    fn available(&self) -> bool;
    fn seal(&self, plain: &str) -> Option<String>;
    fn unseal(&self, sealed: &str) -> Result<String, Unseal>;
    fn first_warning(&self) -> bool;
}

pub trait HostBridge: Send + Sync + 'static {
    fn keychain(&self) -> Option<&dyn Keychain> {
        None
    }
    fn picker(&self) -> Option<Picker> {
        None
    }
    fn refresh_toast_health(&self) {}
    fn runtime(&self) -> String {
        "native".into()
    }
}

pub struct NullBridge;

impl HostBridge for NullBridge {}

#[derive(Default)]
pub struct HostsState {
    pub(crate) device_last: Mutex<HashMap<String, Instant>>,
    pub(crate) bridge_cache: Mutex<Option<Value>>,
    pub(crate) telegram: telegram::Feed,
    pub(crate) prepared: Mutex<Option<Prepared>>,
}

pub fn field<'a>(p: &'a Value, key: &str) -> &'a Value {
    p.get(key).unwrap_or(&Value::Null)
}

pub(crate) fn num(v: &Value) -> i64 {
    v.as_f64().filter(|n| n.is_finite()).map_or(0, |n| n as i64)
}

pub fn strings(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|s| s.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

pub(crate) fn text(p: &Value, key: &str) -> String {
    match field(p, key) {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

pub(crate) fn str_param<'a>(p: &'a Value, key: &str) -> Option<&'a str> {
    p.get(key).and_then(Value::as_str).filter(|s| !s.is_empty())
}

pub(crate) fn e2e(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

pub(crate) fn path_value(p: Option<PathBuf>) -> Value {
    p.map_or(Value::Null, |p| json!(p.to_string_lossy()))
}

pub(crate) fn pick_one(core: &HostCore, req: &Pick) -> Value {
    path_value(core.ui().pick(req).and_then(|v| v.into_iter().next()))
}

pub(crate) fn pick(title: Option<String>, folder: bool) -> Pick {
    Pick { title, folder, multiple: false, start: None, filters: Vec::new(), create_dirs: false }
}

pub fn read_local(core: &HostCore) -> Value {
    core.ui().read_page_storage(READ_LOCAL).map_or_else(|| json!({}), Value::Object)
}

fn backup_filters() -> Vec<(String, Vec<String>)> {
    vec![(BACKUP_FILTER.to_owned(), vec!["json".to_owned()])]
}

fn save_dialog(core: &HostCore, p: &Value) -> Value {
    if let Some(f) = e2e("CCM_E2E_BACKUP_FILE") {
        return json!(f);
    }
    let mut req = SaveAs { title: None, start: None, name: None, filters: backup_filters() };
    if let Some(default) = field(p, "defaultPath").as_str().map(PathBuf::from) {
        req.start = default.parent().filter(|d| d.is_dir()).map(Path::to_path_buf);
        req.name = default.file_name().map(|n| n.to_string_lossy().into_owned());
    }
    path_value(core.ui().save_as(&req))
}

fn open_dialog(core: &HostCore) -> Value {
    if let Some(f) = e2e("CCM_E2E_BACKUP_FILE") {
        return json!(f);
    }
    pick_one(core, &Pick { filters: backup_filters(), ..pick(None, false) })
}

fn confirm_apply(core: &HostCore, p: &Value) -> bool {
    let ids = strings(field(p, "sections"));
    if ids.is_empty() {
        return false;
    }
    let t = desk_text(&core.locale());
    let names: Vec<String> = ids.iter().map(|id| t.section(id)).collect();
    let file = Some(text(p, "file")).filter(|f| !f.is_empty());
    core.ask_ok(&t.backup_title(ids.len()), &t.backup_detail_for(file.as_deref(), &names), t.backup_confirm, t.cancel)
}

fn index(ok: bool) -> i64 {
    if ok {
        0
    } else {
        1
    }
}

fn build_confirm(core: &HostCore, p: &Value) -> i64 {
    let t = desk_text(&core.locale());
    let trash = field(p, "trash") == &Value::Bool(true);
    let size = text(p, "size");
    let message = t.build_title(num(field(p, "dirs")), &size);
    let detail = t.build_detail(&strings(field(p, "lines")), num(field(p, "more")), field(p, "reinstall") == &Value::Bool(true), trash);
    let ok = if trash { t.build_confirm_trash } else { t.build_confirm };
    index(core.ask_ok(&message, &detail, ok, t.cancel))
}

fn mcp_confirm_kill(core: &HostCore, p: &Value) -> bool {
    let t = desk_text(&core.locale());
    let items = field(p, "items").as_array().cloned().unwrap_or_default();
    let pane = field(p, "pane").as_str().unwrap_or("");
    core.ask_ok(&t.free_port_title(pane, num(field(p, "port"))), &t.free_port_detail(&t.kill_lines(&items)), &t.free_port_confirm(), t.cancel)
}

fn mcp_confirm(core: &HostCore, p: &Value) -> i64 {
    let t = desk_text(&core.locale());
    let pane = field(p, "pane").as_str().unwrap_or("");
    let owner = field(p, "owner").as_str().unwrap_or("");
    index(core.ask_ok(&t.tg_receive_title(pane), &t.tg_receive_detail(owner), &t.tg_receive_confirm(), t.cancel))
}

fn agent_confirm(core: &HostCore, p: &Value) -> i64 {
    let Some((title, detail, buttons)) = desk_text(&core.locale()).agent_data_spec(p) else { return 1 };
    let cancel = buttons.len().saturating_sub(1);
    let req = Confirm { title, detail, buttons, cancel, kind: DialogKind::Warning };
    core.confirm(&req) as i64
}

fn agent_pick(core: &HostCore, p: &Value) -> Value {
    let purpose = match field(p, "purpose").as_str() {
        Some(k @ ("target" | "backup")) => k,
        _ => return Value::Null,
    };
    if let Some(dir) = e2e(if purpose == "target" { "CCM_E2E_AGENT_TARGET" } else { "CCM_E2E_AGENT_BACKUP" }) {
        return json!(dir);
    }
    pick_one(core, &pick(Some(desk_text(&core.locale()).agent_pick_title(purpose)), true))
}

fn desk_call(core: &HostCore, channel: &str) -> Value {
    match core.desk() {
        Some(d) => d.dispatch(channel, Value::Null).unwrap_or_else(|_| json!([])),
        None => json!([]),
    }
}

fn live_runs(core: &HostCore) -> Vec<Value> {
    desk_call(core, "desk:run-sessions")
        .as_array()
        .map(|a| a.iter().filter(|s| core_desk::run::sessions::is_live(s["state"].as_str().unwrap_or(""))).cloned().collect())
        .unwrap_or_default()
}

pub fn running_in(root: &str, report: &Value, runs: &[Value]) -> Vec<String> {
    let mut out = Vec::new();
    for s in report["servers"].as_array().into_iter().flatten() {
        let cwd = s["cwd"].as_str().unwrap_or("");
        if !cwd.is_empty() && core_desk::util::is_inside_or_same(root, cwd) {
            out.push(format!("{} ({})", s["name"].as_str().unwrap_or(""), s["pid"].as_i64().unwrap_or(0)));
        }
    }
    for r in runs {
        let cwd = r["cwd"].as_str().unwrap_or("");
        if core_desk::util::is_inside_or_same(root, cwd) {
            out.push(r["configName"].as_str().unwrap_or("").to_owned());
        }
    }
    out
}

pub fn daemon_list(report: &Value) -> Vec<Value> {
    report["servers"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|s| {
            s["kind"] == "daemon" && matches!(s["daemon"]["type"].as_str(), Some("gradle" | "kotlin")) && s["start"].as_str().is_some_and(|t| !t.is_empty())
        })
        .map(|s| json!({ "pid": s["pid"], "start": s["start"], "name": s["name"] }))
        .collect()
}

fn keychain(core: &HostCore, method: &str, p: &Value) -> Result<Value, String> {
    let bridge = core.bridge();
    let vault = bridge.keychain().ok_or("no keychain")?;
    let text = field(p, if method == "keychain.seal" { "plain" } else { "sealed" }).as_str().unwrap_or_default();
    match method {
        "keychain.available" => Ok(json!(vault.available())),
        "keychain.seal" => vault.seal(text).map(|s| json!(s)).ok_or_else(|| "seal failed".into()),
        _ => vault.unseal(text).map(|s| json!(s)).map_err(|e| {
            if e == Unseal::Legacy && vault.first_warning() {
                let t = core.t();
                core.ui().notify(&Notice::plain(t.app_name, t.tokens_lost));
            }
            "unseal failed".into()
        }),
    }
}

fn relaunch_later(core: &HostCore) -> Value {
    let Some(me) = core.arc() else { return json!(false) };
    std::thread::spawn(move || {
        std::thread::sleep(RELAUNCH_DELAY);
        me.relaunch();
    });
    json!(true)
}

fn latest_resources() -> Value {
    core_serve::sampler::latest_resources().unwrap_or(Value::Null)
}

fn previous_run(core: &HostCore) -> Value {
    let unclean = core.previous_unclean().unwrap_or_else(|| core_desk::restore::read_previous_run(&core.data_dir.join(core_desk::restore::RUN_STATE_FILE)));
    json!({ "unclean": unclean })
}

pub fn call(core: &HostCore, caller: Option<&str>, method: &str, p: &Value) -> Option<Result<Value, String>> {
    telegram::listen(core);
    if let Some(v) = crate::update::call(core, method, p) {
        return Some(Ok(v));
    }
    for module in [run::call, devices::call, extra::call, gate::call] {
        if let Some(r) = module(core, caller, method, p) {
            return Some(r);
        }
    }
    Some(Ok(match method {
        "keychain.available" | "keychain.seal" | "keychain.unseal" => return Some(keychain(core, method, p)),
        "backup.readLocal" => read_local(core),
        "backup.github" => desk_call(core, "desk:gh-list"),
        "buildClean.running" => json!(running_in(field(p, "root").as_str().unwrap_or(""), &latest_resources(), &live_runs(core))),
        "buildClean.daemons" => json!(daemon_list(&latest_resources())),
        "backup.saveDialog" => save_dialog(core, p),
        "backup.openDialog" => open_dialog(core),
        "backup.confirmApply" => json!(confirm_apply(core, p)),
        "backup.relaunch" => relaunch_later(core),
        "buildClean.confirm" => json!(build_confirm(core, p)),
        "mcpDesk.confirmKill" => json!(mcp_confirm_kill(core, p)),
        "mcpDesk.confirm" => json!(mcp_confirm(core, p)),
        "mcpDesk.disk" => crate::disk::agent::call(core, p),
        "agentData.confirm" => json!(agent_confirm(core, p)),
        "agentData.pickFolder" => agent_pick(core, p),
        "agentData.stopCollector" => crate::collector::stop(core),
        "agentData.startCollector" => crate::collector::start(core),
        "telegram.notice" => json!(crate::notice::telegram_notice(core, p)),
        "resources.report" => latest_resources(),
        "restore.previous" => previous_run(core),
        _ => return None,
    }))
}

#[cfg(test)]
mod tests;
