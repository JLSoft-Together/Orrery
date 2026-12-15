mod config;
mod types;

use std::collections::BTreeMap;

use crate::entities::dir_key;
use crate::js::{collapse_space, js_num, js_space, js_trim};

pub use config::*;
pub use types::*;

pub fn in_root(dir: &str, root: &str) -> bool {
    let d = dir_key(dir);
    let r = dir_key(root);
    d == r || d.starts_with(&format!("{r}\\"))
}

pub fn issue_key(issue: &EnvIssue, groups: &[String], te: &dyn Fn(&str) -> bool) -> IssueKey {
    let detail = issue.detail.clone().unwrap_or_default();
    let params = BTreeMap::from([("detail".to_string(), detail.clone()), ("code".to_string(), issue.code.clone())]);
    for g in groups {
        let base = format!("run.{g}.{}", issue.code);
        let with_detail = format!("{base}.{detail}");
        if !detail.is_empty() && te(&with_detail) {
            return IssueKey { key: with_detail, params };
        }
        let other = format!("{base}.other");
        if te(&other) {
            return IssueKey { key: other, params };
        }
        if te(&base) {
            return IssueKey { key: base, params };
        }
    }
    IssueKey { key: "run.error.unknown".into(), params }
}

fn skip_space(c: &[char], mut i: usize) -> usize {
    while c.get(i).is_some_and(|ch| js_space(*ch)) {
        i += 1;
    }
    i
}

pub fn tidy_issue_text(text: &str) -> String {
    let mut c: Vec<char> = text.chars().collect();
    let mut at = None;
    for i in 0..c.len() {
        let j = skip_space(&c, i);
        if c.get(j) == Some(&'(') && c.get(j + 1) == Some(&')') {
            at = Some((i, j + 2));
            break;
        }
    }
    if let Some((a, b)) = at {
        c.drain(a..b);
    }
    let tail = (0..c.len()).find(|i| c[*i] == ':' && skip_space(&c, i + 1) == c.len());
    if let Some(i) = tail {
        c.truncate(i);
    }
    let mid = (0..c.len()).find(|i| c[*i] == ':' && c.get(skip_space(&c, i + 1)) == Some(&'.'));
    if let Some(i) = mid {
        let j = skip_space(&c, i + 1);
        c.splice(i..=j, ['.']);
    }
    c.into_iter().collect()
}

fn sort_focus(list: &mut [&PaneRef]) {
    list.sort_by(|a, b| b.focus().partial_cmp(&a.focus()).unwrap_or(std::cmp::Ordering::Equal));
}

pub fn agent_pane_for<'a>(panes: &'a [PaneRef], root: &str) -> Option<&'a PaneRef> {
    let mut list: Vec<&PaneRef> = panes
        .iter()
        .filter(|p| p.is_term() && p.preset_of() != "shell" && p.state == "running" && p.cwd.as_deref().is_some_and(|c| !c.is_empty() && in_root(c, root)))
        .collect();
    sort_focus(&mut list);
    list.first().copied()
}

pub fn handoff_pane_for<'a>(panes: &'a [PaneRef], root: Option<&str>) -> Option<&'a PaneRef> {
    if let Some(own) = root.filter(|r| !r.is_empty()).and_then(|r| agent_pane_for(panes, r)) {
        return Some(own);
    }
    let mut list: Vec<&PaneRef> = panes.iter().filter(|p| p.is_term() && p.preset_of() != "shell" && p.state == "running").collect();
    sort_focus(&mut list);
    list.first().copied()
}

pub fn file_mention(path: &str, cwd: Option<&str>, win: bool) -> String {
    let norm = |p: &str| if win { p.replace('\\', "/") } else { p.to_string() };
    let mut p: Vec<char> = norm(path).chars().collect();
    let base: Vec<char> = cwd.filter(|c| !c.is_empty()).map(|c| norm(c).trim_end_matches('/').chars().collect()).unwrap_or_default();
    let same = |a: &[char], b: &[char]| {
        let (a, b): (String, String) = (a.iter().collect(), b.iter().collect());
        if win {
            a.to_lowercase() == b.to_lowercase()
        } else {
            a == b
        }
    };
    if !base.is_empty() && p.len() > base.len() + 1 && same(&p[..base.len()], &base) && p[base.len()] == '/' {
        p.drain(..=base.len());
    }
    let p: String = p.into_iter().collect();
    if p.chars().any(js_space) {
        format!("@\"{p}\"")
    } else {
        format!("@{p}")
    }
}

pub fn error_prompt(error: &BuildError, cwd: Option<&str>, win: bool) -> String {
    let message = js_trim(&collapse_space(&error.message)).to_string();
    format!("{}:{}:{} {}", file_mention(&error.file, cwd, win), js_num(error.line), js_num(error.col), message)
}

pub fn run_badge(list: &[RunSession]) -> Option<&'static str> {
    let live: Vec<&RunSession> = list.iter().filter(|s| is_run_live(&s.state)).collect();
    if live.iter().any(|s| BUILDING.contains(&s.state.as_str())) {
        return Some("busy");
    }
    if !live.is_empty() {
        return Some("running");
    }
    let mut newest: Option<&RunSession> = None;
    for s in list {
        if newest.is_none_or(|a| s.started_at > a.started_at) {
            newest = Some(s);
        }
    }
    (newest.is_some_and(|s| s.state == "failed")).then_some("failed")
}

pub fn env_rows(env: &BTreeMap<String, String>) -> Vec<EnvRow> {
    env.iter().map(|(key, value)| EnvRow { key: key.clone(), value: value.clone() }).collect()
}

pub fn rows_to_env(rows: &[EnvRow]) -> BTreeMap<String, String> {
    let mut env = BTreeMap::new();
    for r in rows {
        let key = js_trim(&r.key);
        if !key.is_empty() {
            env.insert(key.to_string(), r.value.clone());
        }
    }
    env
}
