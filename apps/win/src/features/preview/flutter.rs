use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step, confirm};
use crate::vm::channels::{self, Channels, ChannelEvent, Reply, bool_of, list_of, num_of, str_of};
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FwpEntry {
    pub id: String,
    pub file: String,
    pub line: u32,
    pub symbol: String,
    pub label: String,
    pub skipped: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FwpSnap {
    pub state: String,
    pub current: Option<String>,
    pub progress: Option<String>,
    pub error: Option<String>,
}

pub fn parse_entries(v: &Value) -> Vec<FwpEntry> {
    list_of(v, "entries")
        .iter()
        .filter(|e| e.is_object())
        .map(|e| FwpEntry {
            id: str_of(e, "id").unwrap_or("").to_owned(),
            file: str_of(e, "file").unwrap_or("").to_owned(),
            line: num_of(e, "line").unwrap_or(0.0) as u32,
            symbol: str_of(e, "symbol").unwrap_or("").to_owned(),
            label: str_of(e, "label").unwrap_or("").to_owned(),
            skipped: str_of(e, "skipped").map(str::to_owned),
        })
        .collect()
}

pub fn parse_snapshot(v: &Value) -> FwpSnap {
    FwpSnap {
        state: str_of(v, "state").unwrap_or("idle").to_owned(),
        current: str_of(v, "current").map(str::to_owned),
        progress: str_of(v, "progress").map(str::to_owned),
        error: v.get("error").filter(|e| e.is_object()).map(|e| str_of(e, "code").unwrap_or("failed").to_owned()),
    }
}

pub fn state_status(state: &str) -> Status {
    match state {
        "starting" => Status::Working,
        "failed" => Status::Error,
        "idle" | "stopped" => Status::Idle,
        _ => Status::Done,
    }
}

pub fn is_device_id(s: &str) -> bool {
    (1..=128).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphanumeric() || "_.:@%-".contains(c))
}

pub fn is_live(state: &str) -> bool {
    !matches!(state, "idle" | "stopped" | "failed")
}

impl Drop for FlutterPreviewSheet {
    fn drop(&mut self) {
        drop(self.shutdown());
    }
}

pub struct FlutterPreviewSheet {
    hub: Option<Arc<dyn Channels>>,
    started: bool,
    pub root: String,
    pub flutter: bool,
    pub entries: Vec<FwpEntry>,
    pub snap: FwpSnap,
}

impl FlutterPreviewSheet {
    pub fn new(root: String) -> FlutterPreviewSheet {
        FlutterPreviewSheet { hub: None, started: false, root, flutter: true, entries: Vec::new(), snap: FwpSnap { state: "idle".into(), ..Default::default() } }
    }
}

impl FlutterPreviewSheet {
    pub fn shutdown(&mut self) -> Option<std::thread::JoinHandle<()>> {
        if !std::mem::take(&mut self.started) || !is_live(&self.snap.state) {
            return None;
        }
        let hub = self.hub.take()?;
        Some(std::thread::spawn(move || {
            let _ = hub.call("ccm:fwp-stop", &[]);
        }))
    }
}

impl SheetModel for FlutterPreviewSheet {
    fn id(&self) -> &'static str {
        "flutterpreview"
    }
    fn icon(&self) -> Icon {
        Icon::Layout
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "run.pv.fwp.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        Some(("ccm:fwp-scan", vec![json!(self.root), json!(true)]))
    }
    fn parse(&mut self, v: &Value) -> bool {
        self.flutter = bool_of(v, "flutter");
        self.entries = parse_entries(v);
        false
    }
    fn events(&self) -> &'static [&'static str] {
        &["ccm:fwp-state"]
    }
    fn event(&mut self, ev: &ChannelEvent, cx: &App) -> Step {
        self.snap = parse_snapshot(&ev.payload);
        Step::Progress(None, t_args(cx, "run.pv.fwp.state", &[("state", self.snap.state.clone())]))
    }
    fn field(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "run.pv.fwp.field"))
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(match &self.snap.error {
            Some(code) => t_args(cx, "run.pv.fwp.failed", &[("code", code.clone())]),
            None => t(cx, if self.flutter { "run.pv.fwp.hint" } else { "run.pv.fwp.notFlutter" }),
        })
    }
    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        vec![
            (t(cx, "run.pv.fwp.entries"), SharedString::from(self.entries.len().to_string())),
            (t(cx, "run.pv.fwp.stateLabel"), t_args(cx, "run.pv.fwp.state", &[("state", self.snap.state.clone())])),
        ]
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        let live = is_live(&self.snap.state) && self.snap.state != "starting";
        self.entries
            .iter()
            .map(|e| {
                let shown = self.snap.current.as_deref() == Some(e.id.as_str());
                let status = match (&e.skipped, shown) {
                    (Some(_), _) => (Status::Idle, t(cx, "run.pv.fwp.skipped")),
                    (None, true) => (state_status(&self.snap.state), t(cx, "run.pv.fwp.showing")),
                    _ => (Status::Idle, t(cx, "run.pv.fwp.ready")),
                };
                SheetRow {
                    id: e.id.clone(),
                    title: if e.label.is_empty() { e.symbol.clone() } else { e.label.clone() },
                    detail: Some(format!("{}:{}", e.file, e.line)),
                    meta: e.skipped.clone(),
                    status: Some(status),
                    actions: vec![SheetAct::new("show", t(cx, "run.pv.fwp.show"), ButtonKind::Secondary).enabled(live && e.skipped.is_none() && !shown)],
                    ..Default::default()
                }
            })
            .collect()
    }
    fn foot(&self, _: &[String], field: &str, cx: &App) -> Vec<SheetAct> {
        let live = is_live(&self.snap.state);
        vec![
            SheetAct::new("reload", t(cx, "run.pv.fwp.rescan"), ButtonKind::Ghost).icon(Icon::Refresh),
            SheetAct::new("stop", t(cx, "run.pv.fwp.stop"), ButtonKind::Secondary).icon(Icon::Stop).enabled(live),
            SheetAct::new("start", t(cx, "run.pv.fwp.start"), ButtonKind::Primary).icon(Icon::Play).enabled(self.flutter && !live && is_device_id(field.trim())),
        ]
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], field: &str, cx: &App) -> Step {
        match act {
            "reload" => Step::Reload,
            "stop" => Step::Call { channel: "ccm:fwp-stop", args: Vec::new() },
            "show" => row.map_or(Step::Nothing, |id| Step::Call { channel: "ccm:fwp-show", args: vec![json!(id)] }),
            "start" => {
                let device = field.trim();
                if !is_device_id(device) {
                    return Step::Note(t(cx, "run.pv.fwp.badDevice"));
                }
                self.hub = Some(channels::hub(cx));
                confirm(
                    t(cx, "run.pv.fwp.startTitle"),
                    t_args(cx, "run.pv.fwp.startBody", &[("device", device.to_owned())]),
                    t(cx, "run.pv.fwp.start"),
                    t(cx, "set.cancel"),
                    Step::Call { channel: "ccm:fwp-start", args: vec![json!(self.root), json!(device), Value::Null] },
                )
            }
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        let v = match reply {
            Ok(v) => v,
            Err(e) => return Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        };
        if bool_of(v, "ok") {
            if act == "start" {
                self.started = true;
                self.snap.state = "starting".into();
            }
            return Step::Nothing;
        }
        Step::Note(t_args(cx, "run.pv.fwp.failed", &[("code", str_of(&v["error"], "code").unwrap_or("failed").to_owned())]))
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "run.pv.fwp.emptyTitle"), t(cx, "run.pv.fwp.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_entries_snapshot_and_validates_device() {
        let e = parse_entries(&json!({ "flutter": true, "entries": [{ "id": "a", "file": "lib/a.dart", "line": 4, "symbol": "A", "label": "A card", "skipped": "needs-args" }, 3] }));
        assert_eq!((e.len(), e[0].line, e[0].skipped.as_deref()), (1, 4, Some("needs-args")));
        let s = parse_snapshot(&json!({ "state": "failed", "current": "a", "error": { "code": "build" } }));
        assert_eq!((s.state.as_str(), s.current.as_deref(), s.error.as_deref()), ("failed", Some("a"), Some("build")));
        assert_eq!((state_status("starting"), state_status("failed"), state_status("stopped"), state_status("ready")), (Status::Working, Status::Error, Status::Idle, Status::Done));
        assert!(is_device_id("emulator-5554") && is_device_id("192.168.1.2:5555") && !is_device_id("bad id") && !is_device_id(""));
        assert!(is_live("starting") && is_live("ready") && !is_live("idle"));
    }
}
