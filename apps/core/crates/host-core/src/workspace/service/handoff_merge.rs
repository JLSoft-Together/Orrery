use std::sync::OnceLock;

use core_desk::mcp::text::clean_pane_prompt;
use core_vm::workspace::{Pane, PaneState, WsAction};
use regex::Regex;
use serde_json::{json, Value};

use super::acts::{live, Acts, AGENT_PANES};
use super::text::{fill, text};

pub const HANDOFF_LIST_MAX: usize = 5;
pub const WP_SCRIPT: &str = "~/.claude/jin/scripts/wp-pane.mjs";
const LIST_CHANNEL: &str = "ccm:handoff-list";

#[derive(Clone, Debug, PartialEq)]
pub struct HandoffEntry {
    pub name: String,
    pub modified_at: f64,
}

fn re(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).expect("static pattern"))
}

pub fn is_handoff_name(name: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    name.len() <= 200 && re(&R, r"^HANDOFF[^/\\\x00]*\.md$").is_match(name) && !name.contains("..")
}

pub fn parse_handoff_list(raw: &Value) -> Vec<HandoffEntry> {
    let Some(list) = raw.as_array() else { return Vec::new() };
    let mut out: Vec<HandoffEntry> = list
        .iter()
        .filter_map(|v| {
            let name = v.get("name")?.as_str().filter(|n| is_handoff_name(n))?;
            let at = v.get("modifiedAt")?.as_f64().filter(|a| a.is_finite() && *a > 0.0)?;
            Some(HandoffEntry { name: name.to_owned(), modified_at: at })
        })
        .collect();
    out.sort_by(|a, b| b.modified_at.total_cmp(&a.modified_at).then_with(|| a.name.cmp(&b.name)));
    out.truncate(HANDOFF_LIST_MAX);
    out
}

pub fn handoff_prompt(name: &str) -> String {
    format!("Read .planning/{name} and continue the work from where it stops.")
}

fn norm(s: &str) -> String {
    s.replace('\\', "/").trim_end_matches('/').to_owned()
}

pub fn shell_quote(value: &str) -> Option<String> {
    static R: OnceLock<Regex> = OnceLock::new();
    if value.chars().any(|c| c <= '\u{1f}' || matches!(c, '"' | '`' | '$' | '!')) {
        return None;
    }
    Some(if re(&R, r"^[\w@%+=:,./~-]+$").is_match(value) { value.to_owned() } else { format!("\"{value}\"") })
}

pub fn merge_command(n: &str, root: &str) -> Option<String> {
    if n.is_empty() || !n.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    let dir = shell_quote(&norm(root))?;
    Some(format!("node {WP_SCRIPT} merge {n} --repo {dir}"))
}

pub fn wp_root(cwd: Option<&str>, branch: Option<&str>, project: Option<&str>) -> Option<Option<String>> {
    static WT: OnceLock<Regex> = OnceLock::new();
    static BRANCH: OnceLock<Regex> = OnceLock::new();
    if let Some(m) = cwd.and_then(|c| re(&WT, r"^(.*)\.wp[\\/]([0-9A-Za-z]+)-([^\\/]+?)[\\/]?$").captures(c)) {
        return Some(Some(m[1].to_owned()));
    }
    branch.filter(|b| re(&BRANCH, r"^wp/([0-9A-Za-z]+)-(.+)$").is_match(b)).map(|_| project.map(str::to_owned))
}

fn dir_of(p: &Pane) -> Option<String> {
    p.work_cwd().or(p.cwd.as_deref()).filter(|d| !d.is_empty()).map(str::to_owned)
}

fn agent(a: &Acts, key: &str) -> Option<Pane> {
    a.pane(key).filter(|p| live(p) && p.state == PaneState::Running && AGENT_PANES.contains(&p.preset_now())).cloned()
}

pub fn handoff(a: &mut Acts, key: &str, name: &str) -> Result<String, &'static str> {
    let p = agent(a, key).ok_or("notFound")?;
    let dir = dir_of(&p).ok_or("notFound")?;
    let listed = a.io.desk(LIST_CHANNEL, json!([dir]), Some(&dir)).unwrap_or(Value::Null);
    if !parse_handoff_list(&listed).iter().any(|h| h.name == name) {
        return Err("notFound");
    }
    if !Acts::is_idle_for_prompt(&p) {
        return Err("busy");
    }
    let body = clean_pane_prompt(&handoff_prompt(name)).ok_or("invalid")?;
    a.m.mutate(a.io, |m| {
        if let Some(x) = m.pane_mut(key) {
            x.prefill = Some(body);
            x.prefill_submit = None;
        }
    });
    a.deliver(key);
    let t = text(&a.io.locale());
    Ok(fill(t.handoff, &[("name", &a.name_of(&p, true)), ("file", name)]))
}

pub fn merge(a: &mut Acts, key: &str, n: &str) -> Result<String, &'static str> {
    let p = a.pane(key).filter(|p| p.is_term()).cloned().ok_or("notFound")?;
    let cwd = dir_of(&p);
    let root = match wp_root(cwd.as_deref(), p.branch.as_deref(), p.project.as_deref()) {
        Some(Some(r)) => Some(r),
        _ => p.project.clone().filter(|s| !s.is_empty()).or(cwd),
    };
    let root = root.ok_or("invalid")?;
    let cmd = merge_command(n, &root).ok_or("invalid")?;
    let before = a.m.model().active_key.clone();
    let shell = a.m.mutate(a.io, |m| {
        let k = m.run_script(Some(&root), &cmd, None, true);
        if let Some(x) = m.pane_mut(&k) {
            x.pending_command = None;
            x.pending_type_only = None;
            x.prefill = Some(cmd.clone());
            x.prefill_submit = None;
        }
        k
    });
    if let Some(b) = before.filter(|b| a.pane(b).is_some()) {
        a.m.dispatch(a.io, WsAction::Activate(b));
    }
    a.deliver(&shell);
    let t = text(&a.io.locale());
    Ok(fill(t.merge, &[("n", n)]))
}
