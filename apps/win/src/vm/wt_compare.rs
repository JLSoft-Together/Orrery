use super::channels::{Channels, list_of, num_of, str_of};
use super::git_remote::{Access, OpError, call_repo, settled};
use serde_json::{Value, json};

pub const SWEEP: &str = "ccm:wt-sweep";
pub const HEAD: &str = "ccm:overlap-files";
pub const DIFF: &str = "ccm:wt-diff";
pub const FILE_DIFF: &str = "ccm:wt-file-diff";
pub const TAKE: &str = "ccm:wt-take";
pub const TAKE_UNDO: &str = "ccm:wt-take-undo";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Side {
    pub path: String,
    pub branch: String,
    pub clean: Option<bool>,
    pub main: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pair {
    pub from: Side,
    pub into: Side,
}

impl Pair {
    pub fn of(sides: &[Side], from: Option<&str>, into: Option<&str>) -> Option<Pair> {
        let find = |p: Option<&str>| sides.iter().find(|s| Some(s.path.as_str()) == p).cloned();
        let (from, into) = (find(from)?, find(into)?);
        (from.path != into.path && from.branch != into.branch).then_some(Pair { from, into })
    }

    pub fn diff_args(&self) -> Vec<Value> {
        vec![json!({ "dir": self.into.path, "a": self.into.branch, "b": self.from.branch })]
    }

    pub fn file_args(&self, path: &str) -> Vec<Value> {
        vec![json!({ "dir": self.into.path, "a": self.into.branch, "b": self.from.branch, "path": path })]
    }

    pub fn take_args(&self, path: &str) -> Vec<Value> {
        vec![json!({ "dir": self.into.path, "from": self.from.branch, "path": path })]
    }

    pub fn take_args_for(&self, path: &str, delete: bool) -> Vec<Value> {
        if !delete {
            return self.take_args(path);
        }
        vec![json!({ "dir": self.into.path, "from": self.from.branch, "path": path, "delete": true })]
    }

    fn still_in(&self, sides: &[Side]) -> bool {
        let holds = |x: &Side| sides.iter().any(|s| s.path == x.path && s.branch == x.branch);
        holds(&self.from) && holds(&self.into)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffEntry {
    pub path: String,
    pub status: String,
    pub added: u64,
    pub removed: u64,
    pub binary: bool,
}

impl DiffEntry {
    pub fn only_in_target(&self) -> bool {
        self.status == "D"
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiffList {
    pub files: Vec<DiffEntry>,
    pub truncated: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FilePatch {
    pub text: String,
    pub too_large: bool,
}

pub fn load_sides(hub: &dyn Channels, repo: &str) -> Result<Vec<Side>, OpError> {
    let scan = settled(call_repo(hub, repo, SWEEP, &[json!({ "op": "scan", "roots": [repo], "busy": [], "sessions": [] })], Access::Ask))?;
    let rows: Vec<&Value> = list_of(&scan, "repos").iter().flat_map(|r| list_of(r, "worktrees")).collect();
    let Some(root) = list_of(&scan, "repos").first().and_then(|r| str_of(r, "root")).map(str::to_owned) else { return Ok(Vec::new()) };
    let head = settled(call_repo(hub, &root, HEAD, &[json!(root)], Access::Ask))?;
    let main = str_of(&head, "branch").map(|b| Side { path: root.clone(), branch: b.to_owned(), clean: None, main: true });
    Ok(main
        .into_iter()
        .chain(rows.iter().filter_map(|w| Some(Side { path: str_of(w, "path")?.to_owned(), branch: str_of(w, "branch")?.to_owned(), clean: w.get("clean").and_then(Value::as_bool), main: false })))
        .collect())
}

pub fn load_list(hub: &dyn Channels, pair: &Pair) -> Result<DiffList, OpError> {
    let v = settled(call_repo(hub, &pair.into.path, DIFF, &pair.diff_args(), Access::Ask))?;
    let files = list_of(&v, "files")
        .iter()
        .filter_map(|f| {
            Some(DiffEntry {
                path: str_of(f, "path")?.to_owned(),
                status: str_of(f, "status")?.to_owned(),
                added: num_of(f, "added").unwrap_or(0.0) as u64,
                removed: num_of(f, "removed").unwrap_or(0.0) as u64,
                binary: f.get("binary") == Some(&Value::Bool(true)),
            })
        })
        .collect();
    Ok(DiffList { files, truncated: v.get("truncated") == Some(&Value::Bool(true)) })
}

pub fn load_patch(hub: &dyn Channels, pair: &Pair, path: &str) -> Result<FilePatch, OpError> {
    let v = settled(call_repo(hub, &pair.into.path, FILE_DIFF, &pair.file_args(path), Access::Ask))?;
    Ok(FilePatch { text: str_of(&v, "text").unwrap_or_default().to_owned(), too_large: v.get("tooLarge") == Some(&Value::Bool(true)) })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ticket {
    pub repo: String,
    pub pair: Pair,
    pub path: String,
    pub shown: FilePatch,
    pub delete: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Taken,
    Cancelled,
    Failed(OpError),
    Undone,
    UndoFailed(OpError),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UndoTicket {
    pub dir: String,
    pub token: String,
    pub deletes: bool,
}

pub fn take(hub: &dyn Channels, ticket: &Ticket) -> Outcome {
    take_undoable(hub, ticket).0
}

pub fn take_undoable(hub: &dyn Channels, ticket: &Ticket) -> (Outcome, Option<UndoTicket>) {
    let checked = (|| {
        if ticket.shown.too_large || !ticket.pair.still_in(&load_sides(hub, &ticket.repo)?) {
            return Err(OpError::new("stale"));
        }
        if load_patch(hub, &ticket.pair, &ticket.path)? != ticket.shown {
            return Err(OpError::new("stale"));
        }
        settled(call_repo(hub, &ticket.pair.into.path, TAKE, &ticket.pair.take_args_for(&ticket.path, ticket.delete), Access::Ask))
    })();
    match checked {
        Ok(v) => (Outcome::Taken, str_of(&v, "undo").map(|t| UndoTicket { dir: ticket.pair.into.path.clone(), token: t.to_owned(), deletes: v["undoDeletes"] == json!(true) })),
        Err(e) if e.cancelled() => (Outcome::Cancelled, None),
        Err(e) => (Outcome::Failed(e), None),
    }
}

pub fn undo(hub: &dyn Channels, ticket: &UndoTicket) -> Outcome {
    match settled(call_repo(hub, &ticket.dir, TAKE_UNDO, &[json!({ "dir": ticket.dir, "token": ticket.token })], Access::Ask)) {
        Ok(_) => Outcome::Undone,
        Err(e) => Outcome::UndoFailed(e),
    }
}

pub fn undo_error_key(code: &str) -> &'static str {
    match code {
        "changed" => "x5.wt.undo.err.changed",
        "expired" => "x5.wt.undo.err.expired",
        "stale" => "x5.wt.undo.err.stale",
        other => error_key(other),
    }
}

pub fn error_key(code: &str) -> &'static str {
    match code {
        "dirty" => "x5.wt.err.dirty",
        "skip-worktree" => "x5.wt.err.skipWorktree",
        "assume-unchanged" => "x5.wt.err.assumeUnchanged",
        "stale" => "x5.wt.err.stale",
        "missing" => "x5.wt.err.missing",
        "unknown" | "not-repo" => "x5.wt.err.unknown",
        "denied" => "x5.wt.err.denied",
        "unavailable" => "x5.wt.err.unavailable",
        _ => "x5.wt.err.failed",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentAt {
    pub cwd: String,
    pub label: String,
}

pub fn agents_in(agents: &[AgentAt], sides: &[Side], side: &Side) -> Vec<String> {
    let norm = |p: &str| p.replace('\\', "/").trim_end_matches('/').to_owned();
    let inside = |cwd: &str, root: &str| cwd == root || cwd.strip_prefix(root).is_some_and(|r| r.starts_with('/'));
    let owner = |cwd: &str| sides.iter().map(|s| norm(&s.path)).filter(|p| inside(cwd, p)).max_by_key(String::len);
    let mine = norm(&side.path);
    agents.iter().filter(|a| owner(&norm(&a.cwd)).as_deref() == Some(mine.as_str())).map(|a| a.label.clone()).collect()
}
