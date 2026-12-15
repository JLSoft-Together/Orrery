use super::files::{FileSource, LocalFileSource, SampleFileSource};
use super::git::GitSource;
use super::git_process::ProcessGitSource;
use super::git_sample::SampleGitSource;
use super::notes::{MemoryNoteStore, NoteStore};
use super::notify::{LogNotifier, Notifier};
use super::pane_input::{DevPaneInput, PaneInput, UnavailablePaneInput};
use super::watch::{FsWatcher, NoWatcher, RepoWatcher};
use std::sync::Arc;

#[derive(Clone)]
pub struct Services {
    pub input: Arc<dyn PaneInput>,
    pub git: Arc<dyn GitSource>,
    pub files: Arc<dyn FileSource>,
    pub notifier: Arc<dyn Notifier>,
    pub watcher: Arc<dyn RepoWatcher>,
    pub notes: Arc<dyn NoteStore>,
}

impl Services {
    pub fn dev(fixture: bool, peers: bool) -> Services {
        let input: Arc<dyn PaneInput> = if fixture || peers { Arc::new(DevPaneInput::default()) } else { Arc::new(UnavailablePaneInput) };
        let git: Arc<dyn GitSource> = if fixture { Arc::new(SampleGitSource::default()) } else { Arc::new(ProcessGitSource::default()) };
        let files: Arc<dyn FileSource> = if fixture { Arc::new(SampleFileSource) } else { Arc::new(LocalFileSource) };
        let watcher: Arc<dyn RepoWatcher> = if fixture { Arc::new(NoWatcher) } else { Arc::new(FsWatcher) };
        Services { input, git, files, notifier: Arc::new(LogNotifier), watcher, notes: Arc::new(MemoryNoteStore::default()) }
    }

    pub fn with_input(input: Arc<dyn PaneInput>) -> Services {
        Services { input, ..Services::dev(true, false) }
    }
}
