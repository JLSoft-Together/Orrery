use super::git_log::{GitLogSource, LogDiff, parse_contains, parse_diff, parse_page, parse_refs};
use core_vm::git_refs::{LogPage, LogQuery, RefsOk};
use serde_json::Value;

pub struct HostGitLogSource;

impl GitLogSource for HostGitLogSource {
    fn refs(&self, root: &str) -> Result<RefsOk, String> {
        parse_refs(host_core::git_log::refs(root))
    }

    fn page(&self, root: &str, query: &LogQuery) -> Result<LogPage, String> {
        let raw = serde_json::to_value(query).map_err(|e| e.to_string())?;
        parse_page(host_core::git_log::page(root, &raw))
    }

    fn commit(&self, root: &str, hash: &str) -> Value {
        host_core::git_log::commit(root, hash)
    }

    fn contains(&self, root: &str, hash: &str) -> Result<Vec<String>, String> {
        parse_contains(&host_core::git_log::contains(root, hash))
    }

    fn diff(&self, root: &str, hash: &str, path: &str, orig_path: Option<&str>) -> Result<LogDiff, String> {
        parse_diff(&host_core::git_log::diff(root, hash, path, orig_path))
    }
}
