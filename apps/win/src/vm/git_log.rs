use super::git_range::RangeInfo;
use core_vm::derive::local::Zone;
use core_vm::git_refs::{LogCmd, LogPage, LogQuery, LogState, RefsOk};
use serde_json::{Value, json};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LogDiff {
    pub text: String,
    pub binary: bool,
    pub too_large: bool,
}

pub trait GitLogSource: Send + Sync {
    fn refs(&self, root: &str) -> Result<RefsOk, String>;
    fn page(&self, root: &str, query: &LogQuery) -> Result<LogPage, String>;
    fn commit(&self, root: &str, hash: &str) -> Value;
    fn contains(&self, root: &str, hash: &str) -> Result<Vec<String>, String>;
    fn diff(&self, root: &str, hash: &str, path: &str, orig_path: Option<&str>) -> Result<LogDiff, String>;

    fn range(&self, _root: &str, _head: &str, _other: &str, _tip: &str) -> Result<RangeInfo, String> {
        Err(UNAVAILABLE.to_owned())
    }

    fn range_diff(&self, _root: &str, _from: &str, _to: &str, _path: &str, _orig: Option<&str>) -> Result<LogDiff, String> {
        Err(UNAVAILABLE.to_owned())
    }
}

pub const UNAVAILABLE: &str = "unavailable";

pub struct UnavailableGitLogSource;

impl GitLogSource for UnavailableGitLogSource {
    fn refs(&self, _: &str) -> Result<RefsOk, String> {
        Err(UNAVAILABLE.to_owned())
    }

    fn page(&self, _: &str, _: &LogQuery) -> Result<LogPage, String> {
        Err(UNAVAILABLE.to_owned())
    }

    fn commit(&self, _: &str, _: &str) -> Value {
        json!({ "ok": false, "error": UNAVAILABLE })
    }

    fn contains(&self, _: &str, _: &str) -> Result<Vec<String>, String> {
        Err(UNAVAILABLE.to_owned())
    }

    fn diff(&self, _: &str, _: &str, _: &str, _: Option<&str>) -> Result<LogDiff, String> {
        Err(UNAVAILABLE.to_owned())
    }
}

pub fn error_text(v: &Value) -> String {
    v.get("error").and_then(Value::as_str).unwrap_or("failed").to_owned()
}

fn is_ok(v: &Value) -> bool {
    v.get("ok").and_then(Value::as_bool).unwrap_or(false)
}

pub fn parse_refs(v: Value) -> Result<RefsOk, String> {
    if !is_ok(&v) {
        return Err(error_text(&v));
    }
    serde_json::from_value(v).map_err(|e| e.to_string())
}

pub fn parse_page(v: Value) -> Result<LogPage, String> {
    if !is_ok(&v) {
        return Err(error_text(&v));
    }
    serde_json::from_value(v).map_err(|e| e.to_string())
}

pub fn parse_contains(v: &Value) -> Result<Vec<String>, String> {
    if !is_ok(v) {
        return Err(error_text(v));
    }
    Ok(v.get("branches").and_then(Value::as_array).map(|a| a.iter().filter_map(|b| b.as_str().map(str::to_owned)).collect()).unwrap_or_default())
}

pub fn parse_diff(v: &Value) -> Result<LogDiff, String> {
    if !is_ok(v) {
        return Err(error_text(v));
    }
    let flag = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
    Ok(LogDiff { text: v.get("text").and_then(Value::as_str).unwrap_or_default().to_owned(), binary: flag("binary"), too_large: flag("tooLarge") })
}

#[derive(Clone, Debug, PartialEq)]
pub enum LogReply {
    Refs { run: u64, res: Result<RefsOk, String> },
    Page { run: u64, append: bool, res: Result<LogPage, String> },
    Commit { run: u64, hash: String, value: Value },
}

pub fn run_cmd(src: &dyn GitLogSource, cmd: &LogCmd) -> Option<LogReply> {
    match cmd {
        LogCmd::Refs { run, path } => Some(LogReply::Refs { run: *run, res: src.refs(path) }),
        LogCmd::Page { run, root, query, append } => Some(LogReply::Page { run: *run, append: *append, res: src.page(root, query) }),
        LogCmd::Commit { run, root, hash } => Some(LogReply::Commit { run: *run, hash: hash.clone(), value: src.commit(root, hash) }),
        LogCmd::Watch { .. } | LogCmd::Unwatch { .. } | LogCmd::Debounce { .. } | LogCmd::CancelDebounce => None,
    }
}

pub fn deliver(state: &mut LogState, reply: LogReply, now_ms: i64, zone: &dyn Zone) -> Vec<LogCmd> {
    match reply {
        LogReply::Refs { run, res } => state.on_refs(run, res, now_ms, zone),
        LogReply::Page { run, append, res } => state.on_page(run, append, res, now_ms, zone),
        LogReply::Commit { run, hash, value } => state.on_commit(run, &hash, value),
    }
}

pub fn local_offset_min(utc_ms: i64) -> i32 {
    let at = jiff::Timestamp::from_millisecond(utc_ms).unwrap_or_else(|_| jiff::Timestamp::now());
    jiff::tz::TimeZone::system().to_offset(at).seconds() / 60
}

pub fn now_ms() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}

#[cfg(test)]
mod tests;
