use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{Reply, bool_of, list_of, str_of};
use gpui::{App, SharedString};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const FILTER_MIN_ROWS: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub struct ExtItem {
    pub kind: &'static str,
    pub name: String,
    pub scope: String,
    pub enabled: bool,
    pub locked: bool,
}

impl ExtItem {
    pub fn key(&self) -> String {
        format!("{}:{}", self.kind, self.name)
    }
}

pub fn parse_ext(v: &Value) -> Vec<ExtItem> {
    let item = |kind: &'static str, x: &Value| {
        Some(ExtItem {
            kind,
            name: str_of(x, "name")?.to_owned(),
            scope: str_of(x, "scope").unwrap_or("").to_owned(),
            enabled: bool_of(x, "enabled"),
            locked: bool_of(x, "locked"),
        })
    };
    let mut out: Vec<ExtItem> = list_of(v, "mcp").iter().filter_map(|x| item("mcp", x)).collect();
    out.extend(list_of(v, "plugins").iter().filter_map(|x| item("plugin", x)));
    out
}

#[derive(Default)]
pub struct SessionToolsSheet {
    pub cwd: String,
    pub session: String,
    pub items: Vec<ExtItem>,
    pub draft: BTreeMap<String, bool>,
    pub usage: Option<BTreeMap<String, f64>>,
    pub usage_ok: bool,
    pub error: Option<String>,
}

impl SessionToolsSheet {
    pub fn new(cwd: String, session: String) -> SessionToolsSheet {
        SessionToolsSheet { cwd, session, ..Default::default() }
    }

    pub fn wanted(&self, it: &ExtItem) -> bool {
        self.draft.get(&it.key()).copied().unwrap_or(it.enabled)
    }

    pub fn pending(&self) -> Vec<Value> {
        self.items.iter().filter(|it| !it.locked && self.wanted(it) != it.enabled).map(|it| json!({ "kind": it.kind, "name": it.name, "enabled": self.wanted(it) })).collect()
    }

    pub fn unused(&self, it: &ExtItem) -> bool {
        it.kind == "mcp" && self.usage_ok && self.usage.as_ref().is_some_and(|u| u.get(&it.name).copied().unwrap_or(0.0) <= 0.0)
    }

    fn group_label(&self, kind: &str, cx: &App) -> String {
        let all = self.items.iter().filter(|i| i.kind == kind);
        let (on, total) = all.fold((0, 0), |(on, n), i| (on + usize::from(self.wanted(i)), n + 1));
        let name = t(cx, if kind == "mcp" { "agent.tools.mcp" } else { "agent.tools.plugins" });
        t_args(cx, "agent.tools.group", &[("name", name.to_string()), ("on", on.to_string()), ("total", total.to_string())]).to_string()
    }

    fn set_group(&mut self, kind: &str, on: bool) {
        for it in self.items.iter().filter(|i| i.kind == kind && !i.locked) {
            self.draft.insert(it.key(), on);
        }
    }
}

impl SheetModel for SessionToolsSheet {
    fn id(&self) -> &'static str {
        "tools"
    }
    fn icon(&self) -> Icon {
        Icon::Plug
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "agent.tools.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        if self.items.is_empty() && self.error.is_none() {
            Some(("ccm:ext-project", vec![json!(self.cwd), json!(false)]))
        } else if self.usage.is_none() {
            Some(("ccm:ext-session-usage", vec![json!(self.session)]))
        } else {
            Some(("ccm:ext-project", vec![json!(self.cwd), json!(false)]))
        }
    }
    fn parse(&mut self, v: &Value) -> bool {
        if v.get("servers").is_some() || v.get("total").is_some() || (self.usage.is_none() && !self.items.is_empty()) {
            let servers = v.get("servers").and_then(Value::as_object).map(|m| m.iter().map(|(k, n)| (k.clone(), n.as_f64().unwrap_or(0.0))).collect()).unwrap_or_default();
            self.usage_ok = bool_of(v, "ok");
            self.usage = Some(servers);
            return false;
        }
        if !bool_of(v, "ok") {
            self.error = Some(str_of(v, "code").or(str_of(v, "error")).unwrap_or("failed").to_owned());
            self.usage = Some(BTreeMap::new());
            return false;
        }
        self.error = None;
        self.items = parse_ext(v);
        self.usage.is_none() && !self.session.is_empty()
    }
    fn field(&self, cx: &App) -> Option<SharedString> {
        (self.items.len() > FILTER_MIN_ROWS).then(|| t(cx, "agent.tools.filter"))
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(match &self.error {
            Some(e) => t_args(cx, "agent.failed", &[("error", e.clone())]),
            None => t(cx, "agent.tools.hint"),
        })
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        self.items
            .iter()
            .map(|it| {
                let on = self.wanted(it);
                let changed = on != it.enabled;
                SheetRow {
                    id: it.key(),
                    title: it.name.clone(),
                    meta: Some(it.scope.clone()),
                    switch: Some((on, !it.locked)),
                    badge: if it.locked {
                        Some(t(cx, "agent.tools.locked"))
                    } else if changed {
                        Some(t(cx, "agent.tools.draft"))
                    } else if self.unused(it) {
                        Some(t(cx, "agent.tools.unused"))
                    } else {
                        None
                    },
                    group: Some(self.group_label(it.kind, cx)),
                    ..Default::default()
                }
            })
            .collect()
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        let n = self.pending().len();
        let unused = self.items.iter().any(|i| self.unused(i) && self.wanted(i) && !i.locked);
        vec![
            SheetAct::new("mcpOff", t(cx, "agent.tools.mcpOff"), ButtonKind::Ghost),
            SheetAct::new("mcpOn", t(cx, "agent.tools.mcpOn"), ButtonKind::Ghost),
            SheetAct::new("unused", t(cx, "agent.tools.offUnused"), ButtonKind::Secondary).enabled(unused),
            SheetAct::new("apply", t_args(cx, "agent.tools.apply", &[("count", n.to_string())]), ButtonKind::Primary).enabled(n > 0),
        ]
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], _: &str, cx: &App) -> Step {
        match (act, row) {
            ("toggle", Some(k)) => {
                if let Some(it) = self.items.iter().find(|i| i.key() == k).cloned() {
                    let next = !self.wanted(&it);
                    if next == it.enabled {
                        self.draft.remove(k);
                    } else {
                        self.draft.insert(k.to_owned(), next);
                    }
                }
                Step::Nothing
            }
            ("mcpOff", _) => {
                self.set_group("mcp", false);
                Step::Nothing
            }
            ("mcpOn", _) => {
                self.set_group("mcp", true);
                Step::Nothing
            }
            ("unused", _) => {
                let keys: Vec<String> = self.items.iter().filter(|i| self.unused(i) && !i.locked).map(ExtItem::key).collect();
                for k in keys {
                    self.draft.insert(k, false);
                }
                Step::Nothing
            }
            ("apply", _) => {
                let changes = self.pending();
                if changes.is_empty() {
                    return Step::Nothing;
                }
                Step::Seq(vec![
                    Step::Note(t(cx, "agent.tools.applying")),
                    Step::Call { channel: "ccm:ext-project-toggle", args: vec![json!({ "dir": self.cwd, "changes": changes })] },
                ])
            }
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, _: &str, reply: &Reply, cx: &App) -> Step {
        match reply {
            Ok(v) if bool_of(v, "ok") => {
                self.draft.clear();
                self.items.clear();
                Step::Seq(vec![Step::Note(t(cx, "agent.tools.applied")), Step::Reload])
            }
            Ok(v) => Step::Note(t_args(cx, "agent.failed", &[("error", str_of(v, "code").or(str_of(v, "error")).unwrap_or("failed").to_owned())])),
            Err(e) => Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "agent.tools.emptyTitle"), t(cx, "agent.tools.emptyBody"))
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Checkout {
    pub session: String,
    pub cwd: String,
    pub label: String,
}

#[derive(Default)]
pub struct OverlapSheet {
    pub own: Checkout,
    pub others: Vec<Checkout>,
    pub mine: Option<(Option<String>, Vec<String>)>,
    pub theirs: Vec<(Checkout, Option<String>, Vec<String>)>,
}

impl OverlapSheet {
    pub fn new(own: Checkout, others: Vec<Checkout>) -> OverlapSheet {
        OverlapSheet { own, others, ..Default::default() }
    }

    pub fn overlaps(&self) -> Vec<(usize, String)> {
        let Some((_, mine)) = &self.mine else { return Vec::new() };
        let mut out = Vec::new();
        for (i, (_, _, files)) in self.theirs.iter().enumerate() {
            out.extend(files.iter().filter(|f| mine.contains(f)).map(|f| (i, f.clone())));
        }
        out
    }

    fn next_cwd(&self) -> Option<&str> {
        if self.mine.is_none() {
            return Some(&self.own.cwd);
        }
        self.others.get(self.theirs.len()).map(|c| c.cwd.as_str())
    }
}

fn files_of(v: &Value) -> (Option<String>, Vec<String>) {
    (str_of(v, "branch").map(str::to_owned), list_of(v, "files").iter().filter_map(Value::as_str).map(str::to_owned).collect())
}

impl SheetModel for OverlapSheet {
    fn id(&self) -> &'static str {
        "overlap"
    }
    fn icon(&self) -> Icon {
        Icon::Branch
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "agent.overlap.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        self.next_cwd().map(|c| ("ccm:overlap-files", vec![json!(c)]))
    }
    fn parse(&mut self, v: &Value) -> bool {
        if v.is_null() {
            return false;
        }
        let got = if bool_of(v, "ok") { files_of(v) } else { (None, Vec::new()) };
        if self.mine.is_none() {
            self.mine = Some(got);
        } else if let Some(c) = self.others.get(self.theirs.len()).cloned() {
            self.theirs.push((c, got.0, got.1));
        }
        self.next_cwd().is_some()
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t_args(cx, "agent.overlap.hint", &[("count", self.others.len().to_string())]))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        self.overlaps()
            .into_iter()
            .map(|(i, f)| {
                let (c, branch, _) = &self.theirs[i];
                SheetRow {
                    id: format!("{i}\u{1f}{f}"),
                    title: f.clone(),
                    group: Some(format!("{} ({})", crate::vm::share::name(cx, &c.label), crate::vm::share::name(cx, &branch.clone().unwrap_or_default()))),
                    actions: vec![
                        SheetAct::new("dry", t(cx, "agent.overlap.dry"), ButtonKind::Ghost).enabled(branch.is_some() && self.mine.as_ref().and_then(|m| m.0.as_ref()).is_some()),
                        SheetAct::new("tell", t(cx, "agent.overlap.tell"), ButtonKind::Secondary).icon(Icon::Send),
                    ],
                    ..Default::default()
                }
            })
            .collect()
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![SheetAct::new("close", t(cx, "agent.close"), ButtonKind::Primary)]
    }
    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], _: &str, cx: &App) -> Step {
        let parsed = row.and_then(|r| r.split_once('\u{1f}')).and_then(|(i, f)| Some((i.parse::<usize>().ok()?, f.to_owned())));
        match (act, parsed) {
            ("close", _) => Step::Close,
            ("dry", Some((i, _))) => {
                let (Some(a), Some(b)) = (self.mine.as_ref().and_then(|m| m.0.clone()), self.theirs.get(i).and_then(|t| t.1.clone())) else { return Step::Nothing };
                Step::Call { channel: "ccm:overlap-dryrun", args: vec![json!({ "dir": self.own.cwd, "a": a, "b": b })] }
            }
            ("tell", Some((i, f))) => {
                let Some((c, _, _)) = self.theirs.get(i) else { return Step::Nothing };
                let branch = self.mine.as_ref().and_then(|m| m.0.clone()).unwrap_or_default();
                Step::FillSession(c.session.clone(), t_args(cx, "agent.overlap.message", &[("file", f), ("branch", branch), ("where", self.own.label.clone())]).to_string())
            }
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, _: &str, reply: &Reply, cx: &App) -> Step {
        match reply {
            Ok(v) if bool_of(v, "ok") && bool_of(v, "clean") => Step::Note(t(cx, "agent.overlap.clean")),
            Ok(v) if bool_of(v, "ok") => Step::Note(t_args(cx, "agent.overlap.conflicts", &[("count", list_of(v, "conflicts").len().to_string())])),
            Ok(v) => Step::Note(t_args(cx, "agent.failed", &[("error", str_of(v, "error").unwrap_or("failed").to_owned())])),
            Err(e) => Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "agent.overlap.emptyTitle"), t(cx, "agent.overlap.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tools_draft_and_pending_changes() {
        let mut s = SessionToolsSheet::new("/p".into(), "s1".into());
        assert!(s.parse(&json!({ "ok": true, "mcp": [{ "name": "orrery", "scope": "user", "enabled": true, "locked": true }, { "name": "gh", "scope": "project", "enabled": true }], "plugins": [{ "name": "caveman", "enabled": false, "scope": "user" }] })));
        assert!(!s.parse(&json!({ "ok": true, "total": 3, "servers": { "orrery": 3 } })));
        let gh = s.items[1].clone();
        assert!(s.unused(&gh));
        s.set_group("mcp", false);
        assert_eq!(s.pending(), vec![json!({ "kind": "mcp", "name": "gh", "enabled": false })]);
    }

    #[test]
    fn overlap_intersects_checkouts() {
        let own = Checkout { session: "a".into(), cwd: "/r".into(), label: "r".into() };
        let other = Checkout { session: "b".into(), cwd: "/r-wt/x".into(), label: "x".into() };
        let mut s = OverlapSheet::new(own, vec![other]);
        assert_eq!(s.load().map(|l| l.1), Some(vec![json!("/r")]));
        assert!(s.parse(&json!({ "ok": true, "branch": "main", "files": ["a.rs", "b.rs"] })));
        assert!(!s.parse(&json!({ "ok": true, "branch": "x", "files": ["b.rs", "c.rs"] })));
        assert_eq!(s.overlaps(), vec![(0, "b.rs".to_owned())]);
    }
}
