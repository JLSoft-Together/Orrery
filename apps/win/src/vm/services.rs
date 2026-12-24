use super::files::{FileSource, LocalFileSource, SampleFileSource};
use super::find::FindSource;
use super::find_sample::SampleFindSource;
use super::git::GitSource;
use super::git_log::GitLogSource;
use super::git_log_sample::SampleGitLogSource;
use super::git_process::ProcessGitSource;
use super::git_sample::SampleGitSource;
use super::notes::{MemoryNoteStore, NoteStore};
use super::notify::{LogNotifier, Notifier};
use super::pane_input::{DevPaneInput, PaneInput, UnavailablePaneInput};
use super::share::{MemoryShare, ShareBackend};
use super::watch::{FsWatcher, NoWatcher, RepoWatcher};
use std::sync::Arc;

#[derive(Clone)]
pub struct Services {
    pub input: Arc<dyn PaneInput>,
    pub git: Arc<dyn GitSource>,
    pub git_log: Arc<dyn GitLogSource>,
    pub files: Arc<dyn FileSource>,
    pub find: Arc<dyn FindSource>,
    pub notifier: Arc<dyn Notifier>,
    pub watcher: Arc<dyn RepoWatcher>,
    pub notes: Arc<dyn NoteStore>,
    pub share: Arc<dyn ShareBackend>,
    pub orbit_forced: bool,
}

#[cfg(feature = "host")]
fn real_git_log() -> Arc<dyn GitLogSource> {
    Arc::new(super::git_log_host::HostGitLogSource)
}

#[cfg(not(feature = "host"))]
fn real_git_log() -> Arc<dyn GitLogSource> {
    Arc::new(super::git_log::UnavailableGitLogSource)
}

#[cfg(feature = "host")]
fn real_find() -> Arc<dyn FindSource> {
    Arc::new(super::find_host::HostFindSource::default())
}

#[cfg(not(feature = "host"))]
fn real_find() -> Arc<dyn FindSource> {
    Arc::new(super::find::UnavailableFindSource)
}

impl Services {
    pub fn dev(fixture: bool, peers: bool) -> Services {
        let input: Arc<dyn PaneInput> = if fixture || peers { Arc::new(DevPaneInput::default()) } else { Arc::new(UnavailablePaneInput) };
        let git: Arc<dyn GitSource> = if fixture { Arc::new(SampleGitSource::default()) } else { Arc::new(ProcessGitSource::default()) };
        let git_log: Arc<dyn GitLogSource> = if fixture { Arc::new(SampleGitLogSource::default()) } else { real_git_log() };
        let files: Arc<dyn FileSource> = if fixture { Arc::new(SampleFileSource) } else { Arc::new(LocalFileSource) };
        let find: Arc<dyn FindSource> = if fixture { Arc::new(SampleFindSource::default()) } else { real_find() };
        let watcher: Arc<dyn RepoWatcher> = if fixture { Arc::new(NoWatcher) } else { Arc::new(FsWatcher) };
        Services { input, git, git_log, files, find, notifier: Arc::new(LogNotifier), watcher, notes: Arc::new(MemoryNoteStore::default()), share: Arc::new(MemoryShare::default()), orbit_forced: false }
    }

    pub fn with_input(input: Arc<dyn PaneInput>) -> Services {
        Services { input, orbit_forced: true, ..Services::dev(true, false) }
    }
}
