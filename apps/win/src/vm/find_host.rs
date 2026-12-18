use super::find::{FileList, FindError, FindSource, MAX_FILES, SearchHits, join_rel, parse_files, parse_search};
use super::git::{GitChangeKind, GitSource};
use super::git_process::ProcessGitSource;
use core_vm::devices::inspect::SearchQuery;
use host_core::preview::files::FileListCache;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

#[derive(Default)]
pub struct HostFindSource {
    cache: FileListCache,
    git: ProcessGitSource,
}

impl FindSource for HostFindSource {
    fn files(&self, root: &str) -> Result<FileList, FindError> {
        let raw = self.cache.get_with(root, |r| host_core::find::files(r, MAX_FILES));
        parse_files(&raw)
    }

    fn search(&self, root: &str, query: &SearchQuery, cancel: Arc<AtomicBool>) -> Result<SearchHits, FindError> {
        let raw = serde_json::to_value(query).map_err(|_| FindError::Failed)?;
        parse_search(&host_core::find::search(root, &raw, cancel))
    }

    fn is_repo(&self, root: &str) -> bool {
        host_core::find::is_repo(root)
    }

    fn marks(&self, root: &str) -> Vec<(String, GitChangeKind)> {
        let Ok(top) = self.git.top_level(root) else { return Vec::new() };
        let Ok(changes) = self.git.status(root) else { return Vec::new() };
        changes.into_iter().map(|c| (join_rel(&top, &c.path), c.kind)).collect()
    }
}
