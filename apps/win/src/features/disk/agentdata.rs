use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{Reply, bool_of, list_of, num_of, str_of};
use crate::vm::disk_fmt::format_size;
use gpui::{App, SharedString};
use serde_json::{Value, json};

pub const AGES: [f64; 4] = [0.0, 7.0, 30.0, 90.0];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Group {
    pub id: String,
    pub kind: String,
    pub cleanable: bool,
    pub idle_only: bool,
    pub files: f64,
    pub bytes: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Root {
    pub agent: String,
    pub root: String,
    pub exists: bool,
    pub bytes: f64,
    pub groups: Vec<Group>,
}

pub fn parse_roots(v: &Value) -> Vec<Root> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|r| {
                    Some(Root {
                        agent: str_of(r, "agent")?.to_owned(),
                        root: str_of(r, "root").unwrap_or("").to_owned(),
                        exists: bool_of(r, "exists"),
                        bytes: num_of(r, "bytes").unwrap_or(0.0),
                        groups: list_of(r, "groups")
                            .iter()
                            .filter_map(|g| {
                                Some(Group {
                                    id: str_of(g, "id")?.to_owned(),
                                    kind: str_of(g, "kind").unwrap_or("").to_owned(),
                                    cleanable: bool_of(g, "cleanable"),
                                    idle_only: bool_of(g, "idleOnly"),
                                    files: num_of(g, "files").unwrap_or(0.0),
                                    bytes: num_of(g, "bytes").unwrap_or(0.0),
                                })
                            })
                            .collect(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn row_id(agent: &str, group: &str) -> String {
    format!("{agent}/{group}")
}

pub fn split_ids(ids: &[String]) -> Option<(String, Vec<String>)> {
    let mut agent: Option<String> = None;
    let mut groups = Vec::new();
    for id in ids {
        let (a, g) = id.split_once('/')?;
        if agent.as_deref().is_some_and(|x| x != a) {
            return None;
        }
        agent = Some(a.to_owned());
        groups.push(g.to_owned());
    }
    agent.map(|a| (a, groups))
}

pub fn next_age(cur: f64) -> f64 {
    let i = AGES.iter().position(|a| (*a - cur).abs() < 0.5).unwrap_or(0);
    AGES[(i + 1) % AGES.len()]
}

pub fn kind_key(kind: &str) -> &'static str {
    match kind {
        "history" => "disk.agent.kind.history",
        "cache" => "disk.agent.kind.cache",
        "program" => "disk.agent.kind.program",
        "config" => "disk.agent.kind.config",
        _ => "disk.agent.kind.unknown",
    }
}

pub struct AgentDataSheet {
    pub roots: Vec<Root>,
    pub age: f64,
}

impl AgentDataSheet {
    pub fn new() -> AgentDataSheet {
        AgentDataSheet { roots: Vec::new(), age: 30.0 }
    }

    fn total(&self) -> f64 {
        self.roots.iter().map(|r| r.bytes).sum()
    }
}

impl Default for AgentDataSheet {
    fn default() -> Self {
        AgentDataSheet::new()
    }
}

impl SheetModel for AgentDataSheet {
    fn id(&self) -> &'static str {
        "agentdata"
    }
    fn icon(&self) -> Icon {
        Icon::Agent
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "disk.agent.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        Some(("ccm:agentdata-scan", Vec::new()))
    }
    fn parse(&mut self, v: &Value) -> bool {
        self.roots = parse_roots(v);
        false
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t_args(cx, "disk.agent.hint", &[("size", format_size(Some(self.total()))), ("days", format!("{:.0}", self.age))]))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        let mut out = Vec::new();
        for r in &self.roots {
            for g in &r.groups {
                out.push(SheetRow {
                    id: row_id(&r.agent, &g.id),
                    title: g.id.clone(),
                    detail: Some(format!("{} ({:.0})", t(cx, kind_key(&g.kind)), g.files)),
                    meta: Some(format_size(Some(g.bytes))),
                    badge: g.idle_only.then(|| t(cx, "disk.agent.idleOnly")),
                    selectable: g.cleanable && r.exists,
                    group: Some(format!("{} {}", r.agent, r.root)),
                    ..Default::default()
                });
            }
        }
        out
    }
    fn foot(&self, sel: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![
            SheetAct::new("scan", t(cx, "disk.agent.scan"), ButtonKind::Ghost).icon(Icon::Refresh),
            SheetAct::new("age", t_args(cx, "disk.agent.age", &[("days", format!("{:.0}", self.age))]), ButtonKind::Secondary),
            SheetAct::new("clean", t_args(cx, "disk.agent.clean", &[("count", sel.len().to_string())]), ButtonKind::Danger).icon(Icon::Trash).enabled(!sel.is_empty()),
        ]
    }
    fn act(&mut self, act: &str, _: Option<&str>, sel: &[String], _: &str, cx: &App) -> Step {
        match act {
            "scan" => Step::Reload,
            "age" => {
                self.age = next_age(self.age);
                Step::Nothing
            }
            "clean" => match split_ids(sel) {
                Some((agent, groups)) => Step::Call { channel: "ccm:agentdata-clean", args: vec![json!({ "agent": agent, "groups": groups, "olderDays": self.age })] },
                None => Step::Note(t(cx, "disk.agent.oneAgent")),
            },
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, _: &str, reply: &Reply, cx: &App) -> Step {
        let v = match reply {
            Ok(v) => v,
            Err(e) => return Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        };
        if bool_of(v, "ok") {
            return Step::Seq(vec![
                Step::Note(t_args(cx, "disk.agent.cleaned", &[("files", format!("{:.0}", num_of(v, "files").unwrap_or(0.0))), ("size", format_size(num_of(v, "bytes")))])),
                Step::Reload,
            ]);
        }
        let procs = list_of(v, "procs").len();
        if procs > 0 {
            return Step::Note(t_args(cx, "disk.agent.running", &[("count", procs.to_string())]));
        }
        Step::Note(t_args(cx, "disk.agent.failed", &[("error", str_of(v, "error").unwrap_or("unknown").to_owned())]))
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "disk.agent.emptyTitle"), t(cx, "disk.agent.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_rows_only_let_cleanable_groups_be_picked() {
        let mut s = AgentDataSheet::new();
        s.parse(&json!([{ "agent": "claude", "root": "/h/.claude", "exists": true, "files": 5, "bytes": 100, "groups": [
            { "id": "debugLogs", "kind": "cache", "cleanable": true, "idleOnly": false, "files": 3, "bytes": 60, "entries": [] },
            { "id": "transcripts", "kind": "history", "cleanable": false, "idleOnly": false, "files": 2, "bytes": 40, "entries": [] }] }]));
        assert_eq!(s.roots.len(), 1);
        assert_eq!(s.total(), 100.0);
        assert_eq!(s.roots[0].groups.iter().filter(|g| g.cleanable).count(), 1);
    }

    #[test]
    fn clean_request_needs_one_agent_and_a_valid_age() {
        assert_eq!(split_ids(&["claude/a".into(), "claude/b".into()]), Some(("claude".into(), vec!["a".into(), "b".into()])));
        assert_eq!(split_ids(&["claude/a".into(), "codex/b".into()]), None);
        assert_eq!(split_ids(&[]), None);
        assert_eq!([30.0, 90.0, 0.0, 7.0].map(next_age), [90.0, 0.0, 7.0, 30.0]);
    }
}
