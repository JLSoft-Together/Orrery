use std::sync::{Arc, Mutex, MutexGuard};

use core_desk::preview::log as desk_log;
use core_vm::derive::local::FixedZone;
use core_vm::git_refs::{label_text, parse_decorations, LogCmd, LogPage, LogState, RefsOk};
use core_vm::graph::{graph_width, GraphRow};
use serde::Serialize;
use serde_json::{json, Map, Value};

use crate::error::OrreryError;

fn bad(reason: impl ToString) -> OrreryError {
    OrreryError::Unavailable { reason: reason.to_string() }
}

fn dump<T: Serialize>(v: &T) -> String {
    serde_json::to_string(v).unwrap_or_else(|_| "null".into())
}

fn parse(text: &str) -> Result<Value, OrreryError> {
    serde_json::from_str(text).map_err(bad)
}

fn err_text(v: &Value) -> String {
    v.get("error").and_then(Value::as_str).unwrap_or("failed").to_string()
}

fn is_ok(v: &Value) -> bool {
    v.get("ok").and_then(Value::as_bool).unwrap_or(false)
}

#[derive(Serialize)]
struct LabelOut {
    kind: &'static str,
    name: String,
    text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RowOut {
    hash: String,
    parents: usize,
    author: String,
    email: String,
    time: i64,
    subject: String,
    labels: Vec<LabelOut>,
    graph: GraphRow,
}

fn kind_name(k: core_vm::git_refs::RefKind) -> &'static str {
    use core_vm::git_refs::RefKind::*;
    match k {
        Head => "head",
        Local => "local",
        Remote => "remote",
        Tag => "tag",
    }
}

#[derive(uniffi::Object)]
pub struct GitLogFfi {
    state: Mutex<LogState>,
    start: Mutex<Vec<LogCmd>>,
}

impl GitLogFfi {
    fn lock(&self) -> MutexGuard<'_, LogState> {
        self.state.lock().unwrap_or_else(|p| p.into_inner())
    }
}

#[uniffi::export]
impl GitLogFfi {
    #[uniffi::constructor]
    pub fn new(cwd: String, debounce_ms: u64) -> Arc<Self> {
        let (state, cmds) = LogState::new(&cwd, debounce_ms);
        Arc::new(Self { state: Mutex::new(state), start: Mutex::new(cmds) })
    }

    pub fn start(&self) -> String {
        let cmds = std::mem::take(&mut *self.start.lock().unwrap_or_else(|p| p.into_inner()));
        dump(&cmds)
    }

    pub fn reload(&self) -> String {
        dump(&self.lock().reload())
    }

    pub fn refresh_if_moved(&self) -> String {
        dump(&self.lock().refresh_if_moved())
    }

    pub fn set_cwd(&self, cwd: String) -> String {
        dump(&self.lock().set_cwd(&cwd))
    }

    pub fn dispose(&self) -> String {
        dump(&self.lock().dispose())
    }

    pub fn load_more(&self, now_ms: i64, tz_min: i32) -> String {
        dump(&self.lock().load_more(now_ms, &FixedZone(tz_min)))
    }

    pub fn select(&self, hash: Option<String>) -> String {
        dump(&self.lock().select(hash))
    }

    pub fn set_filters(&self, patch_json: String) -> Result<String, OrreryError> {
        let patch: Map<String, Value> = serde_json::from_str(&patch_json).map_err(bad)?;
        Ok(dump(&self.lock().set_filters(&patch)))
    }

    pub fn debounce_fired(&self, now_ms: i64, tz_min: i32) -> String {
        dump(&self.lock().debounce_fired(now_ms, &FixedZone(tz_min)))
    }

    pub fn reveal(&self, hash: String, max_pages: u32, now_ms: i64, tz_min: i32) -> String {
        dump(&self.lock().reveal(&hash, max_pages as usize, now_ms, &FixedZone(tz_min)))
    }

    pub fn changes_updated(&self, root: String, active: bool) -> String {
        dump(&self.lock().changes_updated(&root, active, true))
    }

    pub fn on_refs(&self, run: u64, reply_json: String, now_ms: i64, tz_min: i32) -> Result<String, OrreryError> {
        let v = parse(&reply_json)?;
        let reply = if is_ok(&v) { serde_json::from_value::<RefsOk>(v).map_err(|e| e.to_string()) } else { Err(err_text(&v)) };
        Ok(dump(&self.lock().on_refs(run, reply, now_ms, &FixedZone(tz_min))))
    }

    pub fn on_page(&self, run: u64, append: bool, reply_json: String, now_ms: i64, tz_min: i32) -> Result<String, OrreryError> {
        let v = parse(&reply_json)?;
        let reply = if is_ok(&v) { serde_json::from_value::<LogPage>(v).map_err(|e| e.to_string()) } else { Err(err_text(&v)) };
        Ok(dump(&self.lock().on_page(run, append, reply, now_ms, &FixedZone(tz_min))))
    }

    pub fn on_commit(&self, run: u64, hash: String, reply_json: String) -> Result<String, OrreryError> {
        let v = parse(&reply_json)?;
        Ok(dump(&self.lock().on_commit(run, &hash, v)))
    }

    pub fn state_json(&self) -> String {
        let s = self.lock();
        let head = s.refs.as_ref().map(|r| json!({ "branch": r.head.branch, "hash": r.head.hash }));
        let remotes: Vec<String> = s.refs.as_ref().map(|r| r.remotes.iter().map(|g| g.name.clone()).collect()).unwrap_or_default();
        dump(&json!({
            "root": s.root,
            "error": s.error,
            "pageError": s.page_error,
            "filters": s.filters,
            "more": s.more,
            "loading": s.loading,
            "loadingMore": s.loading_more,
            "selected": s.selected,
            "detail": s.detail,
            "detailLoading": s.detail_loading,
            "mode": s.mode(),
            "authors": s.authors(),
            "head": head,
            "remotes": remotes,
            "refs": s.refs,
            "count": s.commits.len(),
            "lanes": graph_width(&s.rows),
            "revealed": s.revealed,
        }))
    }

    pub fn rows_json(&self, from: u32, to: u32) -> String {
        let s = self.lock();
        let remotes: Vec<String> = s.refs.as_ref().map(|r| r.remotes.iter().map(|g| g.name.clone()).collect()).unwrap_or_default();
        let end = (to as usize).min(s.commits.len());
        let start = (from as usize).min(end);
        let out: Vec<RowOut> = (start..end)
            .map(|i| {
                let c = &s.commits[i];
                RowOut {
                    hash: c.hash.clone(),
                    parents: c.parents.len(),
                    author: c.author.clone(),
                    email: c.email.clone(),
                    time: c.time,
                    subject: c.subject.clone(),
                    labels: parse_decorations(&c.refs, &remotes).iter().map(|l| LabelOut { kind: kind_name(l.kind), name: l.name.clone(), text: label_text(l) }).collect(),
                    graph: s.rows.get(i).cloned().unwrap_or(GraphRow { lane: 0, color: 0, edges: Vec::new(), width: 1 }),
                }
            })
            .collect();
        dump(&out)
    }
}

#[uniffi::export]
pub fn git_log_run(cmd_json: String) -> Result<String, OrreryError> {
    let cmd: LogCmd = serde_json::from_str(&cmd_json).map_err(bad)?;
    let out = match cmd {
        LogCmd::Refs { path, .. } => desk_log::list_refs(&path),
        LogCmd::Page { root, query, .. } => desk_log::log_page(&root, &serde_json::to_value(&query).map_err(bad)?),
        LogCmd::Commit { root, hash, .. } => desk_log::commit_detail(&root, &json!(hash)),
        _ => Value::Null,
    };
    Ok(dump(&out))
}

#[uniffi::export]
pub fn git_log_contains(root: String, hash: String) -> String {
    dump(&desk_log::branches_containing(&root, &json!(hash)))
}

#[uniffi::export]
pub fn git_log_diff(root: String, hash: String, path: String, whitespace: String, orig_path: Option<String>) -> String {
    let opts = json!({ "context": "full", "whitespace": whitespace });
    let orig = orig_path.map(Value::String);
    dump(&desk_log::commit_diff(&root, &json!(hash), &json!(path), &opts, orig.as_ref()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn git(dir: &std::path::Path, args: &[&str]) {
        let out = Command::new("git").arg("-C").arg(dir).args(["-c", "user.name=T", "-c", "user.email=t@x.y"]).args(args).output().expect("git");
        assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    }

    fn repo() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("ffi-git-log-{}-{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "-q", "-b", "main"]);
        std::fs::write(dir.join("a.txt"), "one\n").unwrap();
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-q", "-m", "first"]);
        git(&dir, &["checkout", "-q", "-b", "side"]);
        std::fs::write(dir.join("b.txt"), "two\n").unwrap();
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-q", "-m", "second"]);
        git(&dir, &["checkout", "-q", "main"]);
        std::fs::write(dir.join("a.txt"), "one\nmore\n").unwrap();
        git(&dir, &["commit", "-q", "-am", "third"]);
        git(&dir, &["merge", "-q", "--no-ff", "-m", "merge side", "side"]);
        dir
    }

    fn pump(ffi: &GitLogFfi, first: String) {
        let mut queue: Vec<Value> = serde_json::from_str(&first).unwrap();
        while !queue.is_empty() {
            let cmd = queue.remove(0);
            let text = cmd.to_string();
            let next = match cmd["t"].as_str().unwrap() {
                "refs" => ffi.on_refs(cmd["run"].as_u64().unwrap(), git_log_run(text).unwrap(), 0, 0).unwrap(),
                "page" => ffi.on_page(cmd["run"].as_u64().unwrap(), cmd["append"].as_bool().unwrap(), git_log_run(text).unwrap(), 0, 0).unwrap(),
                "commit" => ffi.on_commit(cmd["run"].as_u64().unwrap(), cmd["hash"].as_str().unwrap().to_string(), git_log_run(text).unwrap()).unwrap(),
                _ => "[]".to_string(),
            };
            queue.extend(serde_json::from_str::<Vec<Value>>(&next).unwrap());
        }
    }

    #[test]
    fn drives_a_real_repo() {
        let dir = repo();
        let ffi = GitLogFfi::new(dir.to_string_lossy().into_owned(), 250);
        pump(&ffi, ffi.start());
        let st: Value = serde_json::from_str(&ffi.state_json()).unwrap();
        assert_eq!(st["count"], 4);
        assert_eq!(st["mode"], "graph");
        assert_eq!(st["loading"], false);
        assert!(st["selected"].is_string());
        assert_eq!(st["detail"]["ok"], true);
        let rows: Vec<Value> = serde_json::from_str(&ffi.rows_json(0, 10)).unwrap();
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0]["subject"], "merge side");
        assert_eq!(rows[0]["parents"], 2);
        assert!(rows[0]["labels"].as_array().unwrap().iter().any(|l| l["name"] == "main"));
        assert!(rows.iter().any(|r| r["graph"]["lane"] == 1));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn filters_go_flat_and_debounce() {
        let dir = repo();
        let ffi = GitLogFfi::new(dir.to_string_lossy().into_owned(), 250);
        pump(&ffi, ffi.start());
        let cmds: Vec<Value> = serde_json::from_str(&ffi.set_filters(json!({ "text": "second" }).to_string()).unwrap()).unwrap();
        assert!(cmds.iter().any(|c| c["t"] == "debounce" && c["ms"] == 250));
        pump(&ffi, ffi.debounce_fired(0, 0));
        let st: Value = serde_json::from_str(&ffi.state_json()).unwrap();
        assert_eq!(st["mode"], "flat");
        assert_eq!(st["count"], 1);
        let rows: Vec<Value> = serde_json::from_str(&ffi.rows_json(0, 5)).unwrap();
        assert_eq!(rows[0]["subject"], "second");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn diff_and_contains() {
        let dir = repo();
        let root = dir.to_string_lossy().into_owned();
        let ffi = GitLogFfi::new(root.clone(), 250);
        pump(&ffi, ffi.start());
        let st: Value = serde_json::from_str(&ffi.state_json()).unwrap();
        let hash = st["detail"]["hash"].as_str().unwrap().to_string();
        let d: Value = serde_json::from_str(&git_log_diff(root.clone(), hash.clone(), "b.txt".into(), "none".into(), None)).unwrap();
        assert_eq!(d["ok"], true);
        assert!(d["text"].as_str().unwrap().contains("+two"));
        let c: Value = serde_json::from_str(&git_log_contains(root, hash)).unwrap();
        assert!(c["branches"].as_array().unwrap().iter().any(|b| b == "main"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bad_repo_reports_error() {
        let ffi = GitLogFfi::new("/nonexistent-orrery-dir".into(), 250);
        pump(&ffi, ffi.start());
        let st: Value = serde_json::from_str(&ffi.state_json()).unwrap();
        assert!(st["error"].is_string());
        assert_eq!(st["count"], 0);
    }
}
