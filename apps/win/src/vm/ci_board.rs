use crate::vm::status::Status;
use crate::vm::worktrees::WorktreeTable;
use gpui::{App, Global};
use serde_json::Value;
use std::collections::HashMap;

pub const BOARD_MAX: usize = 64;
pub const EVENT: &str = "ccm:gh-event";
const DONE_TYPE: &str = "ci.done";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiDone {
    pub root: String,
    pub branch: String,
    pub sha: String,
    pub state: Option<BoardCi>,
    pub timed_out: bool,
}

impl CiDone {
    pub fn parse(v: &Value) -> Option<CiDone> {
        let field = |k: &str| v.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned);
        if v.get("type").and_then(Value::as_str) != Some(DONE_TYPE) {
            return None;
        }
        let timed_out = v.get("timedOut").and_then(Value::as_bool).unwrap_or(false);
        let state = match (timed_out, field("state")?.as_str()) {
            (true, _) | (false, "neutral") => None,
            (false, "success") => Some(BoardCi::Success),
            (false, "failure") => Some(BoardCi::Failure),
            _ => return None,
        };
        Some(CiDone { root: field("root")?, branch: field("branch")?, sha: field("sha").unwrap_or_default(), state, timed_out })
    }
}

pub fn repo_path(repo: &str) -> String {
    repo_path_as(repo, cfg!(windows))
}

fn repo_path_as(repo: &str, fold_case: bool) -> String {
    let flat = repo.replace('\\', "/");
    let cut = flat.trim_end_matches('/');
    let cut = if cut.is_empty() { flat.as_str() } else { cut };
    if fold_case { cut.to_lowercase() } else { cut.to_owned() }
}

pub fn chip_state(cx: &App, table: &WorktreeTable, project: &str, branch: &str) -> Option<BoardCi> {
    let linked = table.of_main(project).into_iter().find(|e| e.linked() && e.branch.as_deref() == Some(branch));
    match linked {
        Some(e) => state_of(cx, &e.path, branch).or_else(|| state_of(cx, project, branch)),
        None => state_of(cx, project, branch),
    }
}

pub fn apply_event(cx: &mut App, payload: &Value) -> bool {
    let Some(done) = CiDone::parse(payload) else { return false };
    record(cx, &done.root, &done.branch, done.state);
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardCi {
    Success,
    Failure,
    Pending,
}

impl BoardCi {
    pub fn status(self) -> Status {
        match self {
            BoardCi::Success => Status::Done,
            BoardCi::Failure => Status::Error,
            BoardCi::Pending => Status::Working,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            BoardCi::Success => "w8.ci.success",
            BoardCi::Failure => "w8.ci.failure",
            BoardCi::Pending => "w8.ci.pending",
        }
    }
}

impl BoardCi {
    pub fn short_key(self) -> &'static str {
        match self {
            BoardCi::Success => "w8.ci.short.success",
            BoardCi::Failure => "w8.ci.short.failure",
            BoardCi::Pending => "w8.ci.short.pending",
        }
    }
}

#[derive(Default)]
pub struct CiBoard {
    map: HashMap<(String, String), BoardCi>,
}

impl Global for CiBoard {}

pub fn record(cx: &mut App, repo: &str, branch: &str, state: Option<BoardCi>) {
    let board = cx.default_global::<CiBoard>();
    let key = (repo_path(repo), branch.to_owned());
    match state {
        Some(s) => {
            if board.map.len() >= BOARD_MAX && !board.map.contains_key(&key) {
                board.map.clear();
            }
            board.map.insert(key, s);
        }
        None => {
            board.map.remove(&key);
        }
    }
}

pub fn state_of(cx: &App, repo: &str, branch: &str) -> Option<BoardCi> {
    cx.try_global::<CiBoard>().and_then(|b| b.map.get(&(repo_path(repo), branch.to_owned())).copied())
}

pub fn worktree_key(key: &str) -> Option<(&str, &str)> {
    let rest = key.strip_prefix("w:")?;
    let (_, tail) = rest.split_once(':')?;
    tail.rsplit_once('#').filter(|(p, b)| !p.is_empty() && !b.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn done(state: &str) -> Value {
        json!({"type": "ci.done", "root": "/r", "branch": "feat/x", "sha": "abc1234", "state": state})
    }

    #[test]
    fn done_events_map_to_board_states() {
        assert_eq!(CiDone::parse(&done("success")).and_then(|d| d.state), Some(BoardCi::Success));
        assert_eq!(CiDone::parse(&done("failure")).and_then(|d| d.state), Some(BoardCi::Failure));
        assert_eq!(CiDone::parse(&done("neutral")).map(|d| d.state), Some(None));
        let mut late = done("pending");
        late["timedOut"] = json!(true);
        assert_eq!(CiDone::parse(&late).map(|d| (d.state, d.timed_out)), Some((None, true)));
    }

    #[test]
    fn odd_payloads_are_dropped() {
        let mut no_root = done("success");
        no_root.as_object_mut().unwrap().remove("root");
        let mut no_branch = done("success");
        no_branch["branch"] = json!("");
        let mut other = done("success");
        other["type"] = json!("ci.started");
        for v in [no_root, no_branch, other, done("pending"), done("weird"), json!(null), json!([1]), json!({"type": "ci.done"})] {
            assert_eq!(CiDone::parse(&v), None, "{v}");
        }
    }

    #[test]
    fn windows_paths_fold_case_and_others_do_not() {
        assert_eq!(repo_path_as(r"C:\Code\App\", true), repo_path_as("c:/code/app", true));
        assert_ne!(repo_path_as("/code/App", false), repo_path_as("/code/app", false));
        assert_eq!(repo_path_as("/", false), "/");
    }

    #[gpui::test]
    fn an_event_updates_the_board_for_either_path_spelling(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            record(cx, r"C:\code\app\", "feat/x", Some(BoardCi::Pending));
            let mut ev = done("failure");
            ev["root"] = json!("C:/code/app");
            assert!(apply_event(cx, &ev));
            assert_eq!(state_of(cx, r"C:\code\app", "feat/x"), Some(BoardCi::Failure));
            assert!(!apply_event(cx, &json!({"type": "nope"})));
            assert_eq!(state_of(cx, "C:/code/app", "feat/x"), Some(BoardCi::Failure));
        });
    }
}
