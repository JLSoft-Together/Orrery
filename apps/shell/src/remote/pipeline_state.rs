use std::io::Read;
use std::path::Path;

use serde_json::{json, Map, Value};

use super::machine_state::{cut, name_of, usable_root, valid_key};
use crate::remote::config::now_secs;
use crate::remote::ctx::Host;
use crate::remote::guest_filter::safe_line;

pub const PIPELINE: &str = "ccm:remote-pipeline";
pub const ROOTS_MAX: usize = 6;
pub const FILE_MAX: u64 = 64 * 1024;
pub const PIPELINES_MAX: usize = 6;
pub const PHASES_MAX: usize = 60;
pub const WP_MAX: usize = 40;
pub const DIFF_MAX: usize = 12;
const TEXT_MAX: usize = 200;
const ID_MAX: usize = 40;
const STATUSES: [&str; 4] = ["running", "waiting", "done", "stopped"];
const PHASE_STATES: [&str; 4] = ["todo", "running", "done", "failed"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaneRef {
    pub key: String,
    pub agent: bool,
    pub waiting: bool,
    pub cwd: String,
    pub branch: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Root {
    pub root: String,
    pub panes: Vec<PaneRef>,
}

fn is_sep(c: char) -> bool {
    c == '/' || c == '\\'
}

fn wp_part(rest: &str) -> Option<(String, String)> {
    let n_len = rest.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(rest.len());
    let tail = rest[n_len..].strip_prefix('-')?;
    let slug = tail.split(is_sep).next().unwrap_or("");
    (n_len > 0 && !slug.is_empty()).then(|| (rest[..n_len].to_owned(), slug.to_owned()))
}

pub fn wp_of_cwd(cwd: &str) -> Option<(String, String)> {
    let at = cwd.find(".wp/").or_else(|| cwd.find(".wp\\"))?;
    let (root, rest) = (&cwd[..at], &cwd[at + 4..]);
    let (n, _) = wp_part(rest)?;
    Some((root.to_owned(), n))
}

pub fn wp_of_branch(branch: &str) -> Option<String> {
    wp_part(branch.strip_prefix("wp/")?).map(|(n, _)| n)
}

pub fn same_root(a: &str, b: &str) -> bool {
    let n = |s: &str| s.replace('\\', "/").trim_end_matches('/').to_lowercase();
    n(a) == n(b)
}

pub fn roots_of(summary: &Value) -> Vec<Root> {
    let mut out: Vec<Root> = Vec::new();
    for tab in summary.get("tabs").and_then(Value::as_array).into_iter().flatten() {
        for pane in tab.get("panes").and_then(Value::as_array).into_iter().flatten() {
            if pane.get("kind").and_then(Value::as_str).unwrap_or("term") != "term" {
                continue;
            }
            let Some(cwd) = pane.get("cwd").and_then(Value::as_str).and_then(usable_root) else { continue };
            let key = pane.get("key").and_then(Value::as_str).unwrap_or("");
            if !valid_key(key) {
                continue;
            }
            let root = wp_of_cwd(&cwd).map_or_else(|| cwd.clone(), |(r, _)| r);
            let idx = match out.iter().position(|r| same_root(&r.root, &root)) {
                Some(i) => i,
                None if out.len() < ROOTS_MAX => {
                    out.push(Root { root, panes: Vec::new() });
                    out.len() - 1
                }
                None => continue,
            };
            let agent = matches!(pane.get("agent").and_then(Value::as_str), Some("claude" | "codex"));
            let waiting = pane.get("attention").and_then(Value::as_str) == Some("waiting");
            let branch = pane.get("branch").and_then(Value::as_str).unwrap_or("").to_owned();
            out[idx].panes.push(PaneRef { key: key.to_owned(), agent, waiting, cwd, branch });
        }
    }
    out
}

fn text_of(v: Option<&Value>, max: usize) -> String {
    v.and_then(Value::as_str).map(|s| safe_line(&s.split_whitespace().collect::<Vec<_>>().join(" "), max)).unwrap_or_default()
}

pub fn parse_pipeline(text: &str, id: &str) -> Option<Value> {
    let v: Value = serde_json::from_str(text.strip_prefix('\u{feff}').unwrap_or(text)).ok()?;
    let phases: Vec<Value> = v
        .get("phases")?
        .as_array()?
        .iter()
        .take(PHASES_MAX)
        .filter_map(|p| {
            let pid = text_of(p.get("id"), ID_MAX);
            if pid.is_empty() {
                return None;
            }
            let status = p.get("status").and_then(Value::as_str).filter(|s| PHASE_STATES.contains(s)).unwrap_or("todo");
            let note = text_of(p.get("note"), TEXT_MAX);
            let mut o = Map::new();
            o.insert("id".into(), json!(pid));
            o.insert("status".into(), json!(status));
            if !note.is_empty() {
                o.insert("note".into(), json!(note));
            }
            Some(Value::Object(o))
        })
        .collect();
    if phases.is_empty() {
        return None;
    }
    let status = v.get("status").and_then(Value::as_str).filter(|s| STATUSES.contains(s)).unwrap_or("running");
    let mut o = Map::new();
    o.insert("id".into(), json!(cut(id, ID_MAX)));
    o.insert("kind".into(), json!(text_of(v.get("kind"), 60)));
    o.insert("args".into(), json!(text_of(v.get("args"), TEXT_MAX)));
    o.insert("status".into(), json!(status));
    o.insert("phases".into(), Value::Array(phases));
    if let Some(w) = v.get("waiting").filter(|w| w.is_object()) {
        o.insert("waiting".into(), json!({ "gate": text_of(w.get("gate"), 60), "note": text_of(w.get("note"), TEXT_MAX) }));
    }
    Some(Value::Object(o))
}

pub fn report_status(text: &str) -> Option<&'static str> {
    let word = |s: &str| ["DONE", "PARTIAL", "BLOCKED"].into_iter().find(|w| s.len() >= w.len() && s[..w.len()].eq_ignore_ascii_case(w) && !s[w.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_'));
    let junk = |c: char| c == '*' || c == '_' || c == '`';
    for line in text.lines().rev() {
        let t = line.trim_start().trim_start_matches(junk);
        if t.len() >= 6 && t[..6].eq_ignore_ascii_case("STATUS") {
            let rest = t[6..].trim_start_matches(junk).trim_start();
            if let Some(rest) = rest.strip_prefix(':') {
                if let Some(w) = word(rest.trim_start().trim_start_matches(junk).trim_start()) {
                    return Some(w);
                }
            }
        }
    }
    text.lines().find_map(|line| {
        let rest = line.trim().strip_prefix("##")?.trim_start().strip_prefix("WP-")?;
        let after = rest.trim_start_matches(|c: char| c.is_ascii_alphanumeric()).trim_start_matches(|c: char| c.is_whitespace() || c == '-' || c == '\u{2014}' || c == '\u{2013}');
        word(after).filter(|w| after.trim_end().len() == w.len())
    })
}

pub fn wp_name(name: &str) -> Option<(String, bool)> {
    let stem = name.strip_prefix("WP-")?.strip_suffix(".md")?;
    let (n, report) = match stem.strip_suffix("-report").or_else(|| stem.strip_suffix(".report")) {
        Some(n) => (n, true),
        None => (stem, false),
    };
    (!n.is_empty() && n.len() <= ID_MAX && n.chars().all(|c| c.is_ascii_alphanumeric())).then(|| (n.to_owned(), report))
}

fn read_small(path: &Path) -> Option<String> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > FILE_MAX {
        return None;
    }
    let mut text = String::new();
    std::fs::File::open(path).ok()?.take(FILE_MAX).read_to_string(&mut text).ok()?;
    Some(text)
}

fn names_in(dir: &Path) -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut names: Vec<String> = rd.filter_map(|e| e.ok()).filter(|e| e.file_type().is_ok_and(|t| t.is_file())).filter_map(|e| e.file_name().into_string().ok()).collect();
    names.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
    names
}

pub fn pipeline_file_id(name: &str) -> Option<String> {
    let stem = name.strip_suffix(".json")?;
    let ok = stem == "pipeline" || stem.strip_prefix("pipeline-").is_some_and(|s| !s.is_empty() && s.len() <= 30 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.'));
    ok.then(|| stem.to_owned())
}

pub fn read_pipelines(root: &str) -> Vec<Value> {
    let dir = Path::new(root).join(".planning");
    names_in(&dir).iter().filter_map(|n| pipeline_file_id(n)).take(PIPELINES_MAX).filter_map(|id| read_small(&dir.join(format!("{id}.json"))).and_then(|t| parse_pipeline(&t, &id))).collect()
}

pub fn read_wps(root: &str) -> Vec<(String, bool, Option<&'static str>)> {
    let dir = Path::new(root).join(".planning").join("wp");
    let mut by: Vec<(String, bool, Option<&'static str>)> = Vec::new();
    for name in names_in(&dir) {
        let Some((n, report)) = wp_name(&name) else { continue };
        let i = match by.iter().position(|w| w.0 == n) {
            Some(i) => i,
            None if by.len() < WP_MAX => {
                by.push((n, false, None));
                by.len() - 1
            }
            None => continue,
        };
        if report {
            by[i].2 = read_small(&dir.join(&name)).and_then(|t| report_status(&t));
        } else {
            by[i].1 = true;
        }
    }
    by.sort_by(|a, b| a.0.len().cmp(&b.0.len()).then_with(|| a.0.cmp(&b.0)));
    by
}

pub fn branches_of(raw: &Value) -> Vec<String> {
    raw.get("local").and_then(Value::as_array).into_iter().flatten().filter_map(|r| r.get("name").and_then(Value::as_str)).filter(|n| wp_of_branch(n).is_some() && n.len() <= 120).map(str::to_owned).collect()
}

pub fn diff_of(raw: &Value) -> Option<Value> {
    if raw.get("ok") != Some(&Value::Bool(true)) {
        return None;
    }
    let n = |k: &str| raw.get(k).and_then(Value::as_i64).unwrap_or(0).max(0);
    Some(json!({ "files": n("files"), "added": n("added"), "removed": n("removed"), "ahead": n("ahead"), "merged": raw.get("merged") == Some(&Value::Bool(true)) }))
}

fn raw_of(env: Value) -> Option<Value> {
    env.get("raw").cloned()
}

pub fn root_value(host: &dyn Host, owner: &str, r: &Root) -> Option<Value> {
    let pipelines = read_pipelines(&r.root);
    let wps = read_wps(&r.root);
    let mut ns: Vec<String> = wps.iter().map(|w| w.0.clone()).collect();
    let mut branches: Vec<(String, String)> = Vec::new();
    for p in &r.panes {
        let n = wp_of_cwd(&p.cwd).map(|(_, n)| n).or_else(|| wp_of_branch(&p.branch));
        if let Some(n) = n {
            if !ns.contains(&n) && ns.len() < WP_MAX {
                ns.push(n.clone());
            }
            if wp_of_branch(&p.branch).is_some() && !branches.iter().any(|b| b.0 == n) {
                branches.push((n, p.branch.clone()));
            }
        }
    }
    if !ns.is_empty() {
        if let Some(raw) = raw_of(host.viewer(owner, "ccm:log-refs", json!([r.root]), &[])) {
            for b in branches_of(&raw) {
                if let Some(n) = wp_of_branch(&b) {
                    if !branches.iter().any(|x| x.0 == n) {
                        branches.push((n, b));
                    }
                }
            }
        }
    }
    if pipelines.is_empty() && ns.is_empty() {
        return None;
    }
    ns.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
    let mut diffs: Vec<(String, Value)> = Vec::new();
    for (n, b) in branches.iter().filter(|(n, _)| ns.contains(n)).take(DIFF_MAX) {
        if let Some(d) = raw_of(host.viewer(owner, "ccm:wt-compare", json!([{ "dir": r.root, "branch": b }]), &[])).as_ref().and_then(diff_of) {
            diffs.push((n.clone(), d));
        }
    }
    let list: Vec<Value> = ns
        .iter()
        .map(|n| {
            let file = wps.iter().find(|w| &w.0 == n);
            let pane = r.panes.iter().find(|p| wp_of_cwd(&p.cwd).map(|(_, x)| x).or_else(|| wp_of_branch(&p.branch)).as_deref() == Some(n.as_str()));
            let mut o = Map::new();
            o.insert("n".into(), json!(n));
            o.insert("spec".into(), json!(file.is_some_and(|f| f.1)));
            if let Some(rep) = file.and_then(|f| f.2) {
                o.insert("report".into(), json!(rep));
            }
            if let Some(p) = pane {
                o.insert("pane".into(), json!(p.key));
                o.insert("waiting".into(), json!(p.waiting));
            }
            if let Some((_, d)) = diffs.iter().find(|d| &d.0 == n) {
                o.insert("diff".into(), d.clone());
            }
            Value::Object(o)
        })
        .collect();
    let agent = r.panes.iter().find(|p| p.agent && wp_of_cwd(&p.cwd).is_none() && same_root(&p.cwd, &r.root));
    let mut o = Map::new();
    o.insert("name".into(), json!(name_of(&r.root)));
    if let Some(a) = agent {
        o.insert("pane".into(), json!(a.key));
    }
    o.insert("pipelines".into(), Value::Array(pipelines));
    o.insert("wps".into(), Value::Array(list));
    Some(Value::Object(o))
}

pub fn reply(host: &dyn Host, owner: &str, summary: Option<&Value>) -> Value {
    let Some(summary) = summary else { return json!({ "error": "offline" }) };
    let list: Vec<Value> = roots_of(summary).iter().filter_map(|r| root_value(host, owner, r)).collect();
    json!({ "raw": { "at": now_secs(), "projects": list } })
}

#[cfg(test)]
#[path = "pipeline_state_tests.rs"]
mod tests;
