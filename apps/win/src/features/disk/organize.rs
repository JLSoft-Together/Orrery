use super::snap::when;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step, confirm};
use crate::vm::channels::{Reply, bool_of, list_of, num_of, str_of};
use crate::vm::disk_fmt::format_size;
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub const MODES: [&str; 2] = ["type", "month"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Source {
    pub path: String,
    pub label: String,
    pub ok: bool,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub folder: String,
    pub size: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    pub id: String,
    pub source: String,
    pub items: Vec<Item>,
    pub skipped: usize,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    pub id: String,
    pub at: f64,
    pub source: String,
    pub moved: f64,
    pub bytes: f64,
    pub undone: bool,
    pub auto: bool,
}

pub fn parse_sources(v: &Value) -> Vec<Source> {
    list_of(v, "sources").iter().filter_map(|s| Some(Source { path: str_of(s, "path")?.to_owned(), label: str_of(s, "label").unwrap_or("").to_owned(), ok: bool_of(s, "ok"), reason: str_of(s, "reason").map(str::to_owned) })).collect()
}

pub fn parse_runs(v: &Value) -> Vec<Run> {
    list_of(v, "runs")
        .iter()
        .filter_map(|r| Some(Run { id: str_of(r, "id")?.to_owned(), at: num_of(r, "at").unwrap_or(0.0), source: str_of(r, "source").unwrap_or("").to_owned(), moved: num_of(r, "moved").unwrap_or(0.0), bytes: num_of(r, "bytes").unwrap_or(0.0), undone: bool_of(r, "undone"), auto: bool_of(r, "auto") }))
        .collect()
}

pub fn parse_plan(v: &Value) -> Plan {
    Plan {
        id: str_of(v, "id").unwrap_or("").to_owned(),
        source: str_of(v, "source").unwrap_or("").to_owned(),
        items: list_of(v, "items").iter().filter_map(|i| Some(Item { id: str_of(i, "id")?.to_owned(), name: str_of(i, "name").unwrap_or("").to_owned(), folder: str_of(i, "folder").unwrap_or("").to_owned(), size: num_of(i, "size").unwrap_or(0.0) })).collect(),
        skipped: list_of(v, "skipped").len(),
        error: str_of(v, "error").map(str::to_owned),
    }
}

pub fn error_key(code: &str) -> &'static str {
    match code {
        "unknown" => "disk.organize.err.unknown",
        "expired" => "disk.organize.err.expired",
        "empty" => "disk.organize.err.empty",
        "changed" => "disk.organize.err.changed",
        "missing" => "disk.organize.err.missing",
        "unreadable" => "disk.organize.err.unreadable",
        _ => "disk.organize.err.other",
    }
}

pub fn next_mode(cur: &str) -> &'static str {
    let i = MODES.iter().position(|m| *m == cur).unwrap_or(0);
    MODES[(i + 1) % MODES.len()]
}

pub struct OrganizeSheet {
    pub sources: Vec<Source>,
    pub source: String,
    pub mode: String,
    pub auto: bool,
    pub runs: Vec<Run>,
    pub plan: Option<Plan>,
    pub excluded: BTreeSet<String>,
    pub tab: &'static str,
}

impl OrganizeSheet {
    pub fn new() -> OrganizeSheet {
        OrganizeSheet { sources: Vec::new(), source: String::new(), mode: "type".into(), auto: false, runs: Vec::new(), plan: None, excluded: BTreeSet::new(), tab: "sources" }
    }

    fn apply_state(&mut self, v: &Value) {
        let state = if v.get("state").is_some() { &v["state"] } else { v };
        if state.get("settings").is_none() {
            return;
        }
        self.sources = parse_sources(state);
        self.runs = parse_runs(state);
        let s = &state["settings"];
        self.source = str_of(s, "source").unwrap_or("").to_owned();
        self.mode = str_of(s, "mode").unwrap_or("type").to_owned();
        self.auto = bool_of(s, "auto");
    }

    pub fn kept(&self) -> usize {
        self.plan.as_ref().map_or(0, |p| p.items.iter().filter(|i| !self.excluded.contains(&i.id)).count())
    }

    fn settings(patch: Value) -> Step {
        Step::Call { channel: "ccm:organize-settings", args: vec![patch] }
    }
}

impl Default for OrganizeSheet {
    fn default() -> Self {
        OrganizeSheet::new()
    }
}

impl SheetModel for OrganizeSheet {
    fn id(&self) -> &'static str {
        "organize"
    }
    fn icon(&self) -> Icon {
        Icon::Folder
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "disk.organize.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        match self.tab {
            "plan" => self.plan.is_none().then(|| ("ccm:organize-plan", vec![if self.source.is_empty() { json!({}) } else { json!({ "source": self.source }) }])),
            _ => Some(("ccm:organize-state", Vec::new())),
        }
    }
    fn parse(&mut self, v: &Value) -> bool {
        if v.is_null() {
            return false;
        }
        if self.tab == "plan" {
            self.plan = Some(parse_plan(v));
            self.excluded.clear();
        } else {
            self.apply_state(v);
        }
        false
    }
    fn tabs(&self, cx: &App) -> Vec<(&'static str, SharedString)> {
        vec![("sources", t(cx, "disk.organize.sources")), ("plan", t(cx, "disk.organize.plan")), ("runs", t(cx, "disk.organize.runs"))]
    }
    fn tab(&self) -> &'static str {
        self.tab
    }
    fn set_tab(&mut self, tab: &'static str) {
        self.tab = tab;
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(match self.tab {
            "plan" => match &self.plan {
                Some(p) if p.error.is_some() => t(cx, error_key(p.error.as_deref().unwrap_or(""))),
                Some(p) => t_args(cx, "disk.organize.planHint", &[("count", self.kept().to_string()), ("skipped", p.skipped.to_string()), ("source", p.source.clone())]),
                None => t(cx, "disk.organize.planLoading"),
            },
            "runs" => t(cx, "disk.organize.runsHint"),
            _ => t_args(cx, "disk.organize.sourcesHint", &[("mode", t(cx, if self.mode == "month" { "disk.organize.modeMonth" } else { "disk.organize.modeType" }).to_string())]),
        })
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        match self.tab {
            "plan" => self
                .plan
                .iter()
                .flat_map(|p| p.items.iter())
                .map(|i| {
                    let out = self.excluded.contains(&i.id);
                    SheetRow {
                        id: i.id.clone(),
                        title: i.name.clone(),
                        detail: Some(i.folder.clone()),
                        meta: Some(format_size(Some(i.size))),
                        status: out.then(|| (Status::Idle, t(cx, "disk.organize.excluded"))),
                        actions: vec![SheetAct::new("toggle", t(cx, if out { "disk.organize.include" } else { "disk.organize.exclude" }), ButtonKind::Ghost)],
                        ..Default::default()
                    }
                })
                .collect(),
            "runs" => self
                .runs
                .iter()
                .map(|r| SheetRow {
                    id: r.id.clone(),
                    title: t_args(cx, "disk.organize.runTitle", &[("count", format!("{:.0}", r.moved)), ("size", format_size(Some(r.bytes)))]).to_string(),
                    detail: Some(format!("{} {}", when(r.at), r.source)),
                    status: Some(if r.undone { (Status::Idle, t(cx, "disk.organize.undone")) } else { (Status::Done, t(cx, "disk.organize.done")) }),
                    badge: r.auto.then(|| t(cx, "disk.organize.auto")),
                    actions: vec![SheetAct::new("undo", t(cx, "disk.organize.undo"), ButtonKind::Secondary).icon(Icon::Undo).enabled(!r.undone)],
                    ..Default::default()
                })
                .collect(),
            _ => self
                .sources
                .iter()
                .map(|s| {
                    let current = s.path == self.source;
                    SheetRow {
                        id: s.path.clone(),
                        title: if s.label.is_empty() { s.path.clone() } else { s.label.clone() },
                        detail: Some(s.path.clone()),
                        status: Some(if !s.ok { (Status::Error, t(cx, "disk.organize.unavailable")) } else if current { (Status::Working, t(cx, "disk.organize.current")) } else { (Status::Idle, t(cx, "disk.organize.available")) }),
                        actions: vec![SheetAct::new("preview", t(cx, "disk.organize.preview"), ButtonKind::Primary).icon(Icon::List).enabled(s.ok)],
                        ..Default::default()
                    }
                })
                .collect(),
        }
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        match self.tab {
            "plan" => vec![
                SheetAct::new("rescan", t(cx, "disk.organize.rescan"), ButtonKind::Ghost).icon(Icon::Refresh),
                SheetAct::new("run", t_args(cx, "disk.organize.run", &[("count", self.kept().to_string())]), ButtonKind::Primary).icon(Icon::Check).enabled(self.kept() > 0),
            ],
            "runs" => Vec::new(),
            _ => vec![
                SheetAct::new("mode", t_args(cx, "disk.organize.mode", &[("mode", t(cx, if self.mode == "month" { "disk.organize.modeMonth" } else { "disk.organize.modeType" }).to_string())]), ButtonKind::Secondary),
                SheetAct::new("auto", t(cx, if self.auto { "disk.organize.autoOff" } else { "disk.organize.autoOn" }), if self.auto { ButtonKind::Secondary } else { ButtonKind::Danger }),
            ],
        }
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], _: &str, cx: &App) -> Step {
        match act {
            "preview" => {
                let Some(path) = row.map(str::to_owned) else { return Step::Nothing };
                self.source = path;
                self.plan = None;
                self.tab = "plan";
                Step::Reload
            }
            "rescan" => {
                self.plan = None;
                Step::Reload
            }
            "toggle" => {
                if let Some(id) = row
                    && !self.excluded.remove(id)
                {
                    self.excluded.insert(id.to_owned());
                }
                Step::Reload
            }
            "run" => {
                let Some(p) = self.plan.as_ref().filter(|p| !p.items.is_empty()) else { return Step::Nothing };
                let exclude: Vec<&String> = self.excluded.iter().collect();
                let call = Step::Call { channel: "ccm:organize-run", args: vec![json!({ "plan": p.id, "exclude": exclude })] };
                confirm(
                    t(cx, "disk.organize.confirmTitle"),
                    t_args(cx, "disk.organize.confirmBody", &[("count", self.kept().to_string()), ("source", p.source.clone())]),
                    t(cx, "disk.organize.confirmOk"),
                    t(cx, "set.cancel"),
                    call,
                )
            }
            "undo" => match row {
                Some(id) => confirm(
                    t(cx, "disk.organize.undoTitle"),
                    t(cx, "disk.organize.undoBody"),
                    t(cx, "disk.organize.undo"),
                    t(cx, "set.cancel"),
                    Step::Call { channel: "ccm:organize-undo", args: vec![json!({ "run": id })] },
                ),
                None => Step::Nothing,
            },
            "mode" => Self::settings(json!({ "mode": next_mode(&self.mode) })),
            "auto" if self.auto => Self::settings(json!({ "auto": false })),
            "auto" => confirm(t(cx, "disk.organize.autoTitle"), t(cx, "disk.organize.autoBody"), t(cx, "disk.organize.autoOn"), t(cx, "set.cancel"), Self::settings(json!({ "auto": true }))),
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        let v = match reply {
            Ok(v) => v,
            Err(e) => return Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        };
        if let Some(code) = str_of(v, "error") {
            return Step::Note(t(cx, error_key(code)));
        }
        match act {
            "mode" | "auto" => {
                self.apply_state(v);
                Step::Reload
            }
            "run" => {
                self.plan = None;
                self.tab = "runs";
                let failed = list_of(v, "failed").len();
                Step::Seq(vec![Step::Note(t_args(cx, "disk.organize.ran", &[("count", format!("{:.0}", num_of(v, "moved").unwrap_or(0.0))), ("size", format_size(num_of(v, "bytes"))), ("failed", failed.to_string())])), Step::Reload])
            }
            "undo" => Step::Seq(vec![Step::Note(t_args(cx, "disk.organize.undid", &[("count", format!("{:.0}", num_of(v, "restored").unwrap_or(0.0))), ("conflicts", list_of(v, "conflicts").len().to_string())])), Step::Reload]),
            _ => Step::Reload,
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        match self.tab {
            "plan" => (t(cx, "disk.organize.emptyPlanTitle"), t(cx, "disk.organize.emptyPlanBody")),
            "runs" => (t(cx, "disk.organize.emptyRunsTitle"), t(cx, "disk.organize.emptyRunsBody")),
            _ => (t(cx, "disk.organize.emptyTitle"), t(cx, "disk.organize.emptyBody")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> Value {
        json!({
            "settings": { "source": "/dl", "mode": "month", "auto": true },
            "sources": [{ "path": "/dl", "label": "Downloads", "ok": true }, { "path": "/x", "label": "", "ok": false, "reason": "missing" }],
            "runs": [{ "id": "r1", "at": 1.0, "source": "/dl", "moved": 3, "bytes": 30, "undone": false, "auto": false }]
        })
    }

    #[test]
    fn state_plan_and_runs_parse() {
        let mut s = OrganizeSheet::new();
        s.parse(&state());
        assert_eq!((s.source.as_str(), s.mode.as_str(), s.auto, s.sources.len(), s.runs.len()), ("/dl", "month", true, 2, 1));
        assert!(!s.sources[1].ok);
        s.tab = "plan";
        s.parse(&json!({ "id": "p1", "source": "/dl", "items": [{ "id": "0", "name": "a.png", "folder": "Images", "size": 5 }, { "id": "1", "name": "b.zip", "folder": "Archives", "size": 9 }], "skipped": [{ "name": "c.part", "reason": "partial" }] }));
        assert_eq!((s.kept(), s.plan.as_ref().unwrap().skipped), (2, 1));
        s.excluded.insert("1".into());
        assert_eq!(s.kept(), 1);
        assert_eq!(next_mode("type"), "month");
        assert_eq!(next_mode("month"), "type");
    }

    #[test]
    fn plan_loads_once_and_run_sends_exclusions() {
        let mut s = OrganizeSheet::new();
        s.tab = "plan";
        s.source = "/dl".into();
        assert_eq!(s.load().unwrap().0, "ccm:organize-plan");
        s.parse(&json!({ "id": "p1", "source": "/dl", "items": [{ "id": "0", "name": "a", "folder": "F", "size": 1 }, { "id": "1", "name": "b", "folder": "F", "size": 1 }], "skipped": [] }));
        assert!(s.load().is_none());
        s.excluded.insert("1".into());
        let args = json!({ "plan": s.plan.as_ref().unwrap().id, "exclude": s.excluded.iter().collect::<Vec<_>>() });
        assert_eq!(args, json!({ "plan": "p1", "exclude": ["1"] }));
        assert_eq!(error_key("expired"), "disk.organize.err.expired");
    }
}
