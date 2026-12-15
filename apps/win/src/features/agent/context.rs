use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{Reply, bool_of, list_of, num_of, str_of};
use crate::vm::perm::{Coverage, PERM_RULES_MAX, PermAdvice, PermData, advise, edited_rule, parse_read};
use crate::vm::status::Status;
use gpui::{App, SharedString};
use serde_json::{Value, json};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CtxFile {
    pub path: String,
    pub kind: String,
    pub load: String,
    pub bytes: u64,
}

pub fn short_path(path: &str, cwd: &str, home: &str) -> String {
    let trim = |base: &str| path.strip_prefix(base).filter(|r| r.starts_with(['/', '\\'])).map(|r| r[1..].to_owned());
    if !cwd.is_empty()
        && let Some(r) = trim(cwd)
    {
        return r;
    }
    if !home.is_empty()
        && let Some(r) = trim(home)
    {
        return format!("~/{r}");
    }
    path.to_owned()
}

pub fn start_bytes(files: &[CtxFile]) -> u64 {
    files.iter().filter(|f| f.load == "start").map(|f| f.bytes).sum()
}

pub fn kb(bytes: u64) -> String {
    format!("{:.1} KB", bytes as f64 / 1024.0)
}

#[derive(Default)]
pub struct CtxSourcesSheet {
    pub cwd: String,
    pub home: String,
    pub files: Vec<CtxFile>,
    pub mcp: usize,
    pub plugins: usize,
    pub truncated: bool,
}

impl CtxSourcesSheet {
    pub fn new(cwd: String) -> CtxSourcesSheet {
        CtxSourcesSheet { cwd, ..Default::default() }
    }
}

fn count(v: &Value) -> usize {
    match v {
        Value::Array(a) => a.len(),
        Value::Object(o) => o.len(),
        _ => 0,
    }
}

impl SheetModel for CtxSourcesSheet {
    fn id(&self) -> &'static str {
        "ctx"
    }
    fn icon(&self) -> Icon {
        Icon::Read
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "agent.ctx.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        Some(("ccm:ctx-sources", vec![json!(self.cwd)]))
    }
    fn parse(&mut self, v: &Value) -> bool {
        self.home = str_of(v, "home").unwrap_or("").to_owned();
        self.files = list_of(v, "files")
            .iter()
            .filter_map(|f| {
                Some(CtxFile {
                    path: str_of(f, "path")?.to_owned(),
                    kind: str_of(f, "kind").unwrap_or("project").to_owned(),
                    load: str_of(f, "load").unwrap_or("start").to_owned(),
                    bytes: num_of(f, "bytes").unwrap_or(0.0) as u64,
                })
            })
            .collect();
        self.files.sort_by(|a, b| a.kind.cmp(&b.kind).then(b.bytes.cmp(&a.bytes)));
        self.mcp = count(&v["mcp"]);
        self.plugins = count(&v["plugins"]);
        self.truncated = bool_of(v, "truncated");
        false
    }
    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        vec![
            (t(cx, "agent.ctx.atStart"), SharedString::from(kb(start_bytes(&self.files)))),
            (t(cx, "agent.ctx.files"), SharedString::from(self.files.len().to_string())),
            (t(cx, "agent.ctx.mcp"), SharedString::from(self.mcp.to_string())),
            (t(cx, "agent.ctx.plugins"), SharedString::from(self.plugins.to_string())),
        ]
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, if self.truncated { "agent.ctx.truncated" } else { "agent.ctx.hint" }))
    }
    fn rows(&self, _: &App) -> Vec<SheetRow> {
        self.files
            .iter()
            .map(|f| SheetRow {
                id: f.path.clone(),
                title: short_path(&f.path, &self.cwd, &self.home),
                badge: Some(SharedString::from(f.load.clone())),
                meta: Some(kb(f.bytes)),
                group: Some(f.kind.clone()),
                ..Default::default()
            })
            .collect()
    }
    fn foot(&self, _: &[String], _: &str, cx: &App) -> Vec<SheetAct> {
        vec![
            SheetAct::new("reload", t(cx, "agent.reload"), ButtonKind::Ghost).icon(Icon::Refresh),
            SheetAct::new("doctor", t(cx, "agent.ctx.doctor"), ButtonKind::Secondary).icon(Icon::Help),
        ]
    }
    fn act(&mut self, act: &str, _: Option<&str>, _: &[String], _: &str, _: &App) -> Step {
        match act {
            "reload" => Step::Reload,
            "doctor" => Step::Call { channel: "ccm:memory-doctor", args: vec![json!(self.cwd)] },
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, _: &str, reply: &Reply, cx: &App) -> Step {
        match reply {
            Ok(v) if bool_of(v, "ok") => {
                let n = list_of(v, "findings").len();
                let first = list_of(v, "findings").first().and_then(|f| str_of(f, "text")).unwrap_or("").chars().take(120).collect::<String>();
                Step::Note(t_args(cx, "agent.ctx.doctorDone", &[("count", n.to_string()), ("first", first)]))
            }
            Ok(v) => Step::Note(t_args(cx, "agent.failed", &[("error", str_of(v, "error").unwrap_or("failed").to_owned())])),
            Err(e) => Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "agent.ctx.emptyTitle"), t(cx, "agent.ctx.emptyBody"))
    }
}

#[derive(Default)]
pub struct PermSheet {
    pub cwd: String,
    pub data: PermData,
    pub advice: Vec<PermAdvice>,
    pub custom: Vec<String>,
    pub denied: Vec<String>,
}

impl PermSheet {
    pub fn new(cwd: String, denied: Vec<String>) -> PermSheet {
        PermSheet { cwd, denied, ..Default::default() }
    }

    pub fn chosen(&self, sel: &[String]) -> Vec<String> {
        let mut v: Vec<String> = self.advice.iter().filter(|a| a.tickable() && sel.contains(&a.key)).filter_map(|a| a.rule.clone()).collect();
        v.extend(self.custom.iter().filter(|c| sel.contains(c)).cloned());
        v.dedup();
        v.truncate(PERM_RULES_MAX);
        v
    }
}

impl SheetModel for PermSheet {
    fn id(&self) -> &'static str {
        "perm"
    }
    fn icon(&self) -> Icon {
        Icon::Shield
    }
    fn title(&self, cx: &App) -> SharedString {
        t(cx, "agent.perm.title")
    }
    fn wide(&self) -> bool {
        true
    }
    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        Some(("ccm:perm-read", vec![json!(self.cwd)]))
    }
    fn parse(&mut self, v: &Value) -> bool {
        self.data = parse_read(v);
        self.advice = advise(&self.data);
        false
    }
    fn field(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "agent.perm.custom"))
    }
    fn hint(&self, cx: &App) -> Option<SharedString> {
        if let Some(e) = &self.data.error {
            return Some(t_args(cx, "agent.failed", &[("error", e.clone())]));
        }
        let denied = if self.denied.is_empty() { String::new() } else { self.denied.join(", ") };
        Some(t_args(cx, "agent.perm.hint", &[("denied", denied)]))
    }
    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        let mut rows: Vec<SheetRow> = self
            .advice
            .iter()
            .map(|a| {
                let status = if a.risky {
                    Some((Status::Error, t(cx, "agent.perm.risky")))
                } else {
                    a.covered.map(|c| {
                        let key = match c {
                            Coverage::Shared => "agent.perm.shared",
                            Coverage::Local => "agent.perm.local",
                            Coverage::Denied => "agent.perm.denied",
                        };
                        (Status::Done, t(cx, key))
                    })
                };
                SheetRow {
                    id: a.key.clone(),
                    title: a.rule.clone().unwrap_or_else(|| t_args(cx, "agent.perm.noRule", &[("tool", a.tool.clone())]).to_string()),
                    detail: Some(a.tool.clone()),
                    meta: Some(format!("x{}", a.count)),
                    status,
                    selectable: a.tickable(),
                    ..Default::default()
                }
            })
            .collect();
        rows.extend(self.custom.iter().map(|c| SheetRow { id: c.clone(), title: c.clone(), badge: Some(t(cx, "agent.perm.mine")), selectable: true, ..Default::default() }));
        rows
    }
    fn foot(&self, sel: &[String], field: &str, cx: &App) -> Vec<SheetAct> {
        vec![
            SheetAct::new("add", t(cx, "agent.perm.add"), ButtonKind::Secondary).enabled(!field.trim().is_empty()),
            SheetAct::new("apply", t_args(cx, "agent.perm.apply", &[("count", self.chosen(sel).len().to_string())]), ButtonKind::Primary).enabled(!self.chosen(sel).is_empty()),
        ]
    }
    fn act(&mut self, act: &str, _: Option<&str>, sel: &[String], field: &str, cx: &App) -> Step {
        match act {
            "add" | "enter" => match edited_rule(field) {
                Ok(rule) => {
                    if !self.custom.contains(&rule) {
                        self.custom.push(rule);
                    }
                    Step::Seq(vec![Step::Field(String::new()), Step::Note(t(cx, "agent.perm.added"))])
                }
                Err(code) => Step::Note(t(cx, if code == "risky" { "agent.perm.editRisky" } else { "agent.perm.editInvalid" })),
            },
            "apply" => {
                let rules = self.chosen(sel);
                let root = if self.data.root.is_empty() { self.cwd.clone() } else { self.data.root.clone() };
                if rules.is_empty() { Step::Nothing } else { Step::Call { channel: "ccm:perm-allow", args: vec![json!({ "root": root, "rules": rules })] } }
            }
            _ => Step::Nothing,
        }
    }
    fn replied(&mut self, _: &str, reply: &Reply, cx: &App) -> Step {
        match reply {
            Ok(v) if bool_of(v, "ok") => Step::Seq(vec![Step::Note(t_args(cx, "agent.perm.written", &[("count", list_of(v, "added").len().to_string())])), Step::Reload]),
            Ok(v) => Step::Note(t_args(cx, "agent.failed", &[("error", str_of(v, "error").unwrap_or("failed").to_owned())])),
            Err(e) => Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        }
    }
    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "agent.perm.emptyTitle"), t(cx, "agent.perm.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctx_paths_shorten_and_sum_start_files() {
        assert_eq!(short_path("/p/x/CLAUDE.md", "/p/x", "/home/u"), "CLAUDE.md");
        assert_eq!(short_path("/home/u/.claude/CLAUDE.md", "/p/x", "/home/u"), "~/.claude/CLAUDE.md");
        assert_eq!(short_path("/other/a", "/p", "/h"), "/other/a");
        let mut s = CtxSourcesSheet::new("/p".into());
        s.parse(&json!({ "ok": true, "home": "/h", "files": [{ "path": "/p/CLAUDE.md", "kind": "project", "load": "start", "bytes": 2048 }, { "path": "/h/m.md", "kind": "memory", "load": "on-demand", "bytes": 99 }], "mcp": {"a": 1}, "plugins": [] }));
        assert_eq!((start_bytes(&s.files), s.mcp, s.plugins), (2048, 1, 0));
        assert_eq!(kb(2048), "2.0 KB");
    }

    #[test]
    fn perm_apply_sends_only_ticked_safe_rules() {
        let mut p = PermSheet::new("/r".into(), vec![]);
        p.parse(&json!({ "ok": true, "root": "/r", "asks": [{ "at": "1", "tool": "Bash", "rules": [], "prefix": "npm test" }, { "at": "2", "tool": "Bash", "rules": [], "prefix": "rm" }], "shared": { "allow": [], "deny": [] }, "local": { "allow": [], "deny": [] } }));
        let all: Vec<String> = p.advice.iter().map(|a| a.key.clone()).collect();
        assert_eq!(p.chosen(&all), vec!["Bash(npm test:*)".to_owned()]);
    }
}
