mod list;
mod offer;
mod queue;

use super::edit::EditState;
use super::view::FilesView;
use crate::ui::kit::Timer;
use crate::vm::channels::{self, Reply};
use core_vm::file_links::hover::is_secret_path;
use gpui::{App, Context};
use serde_json::{Value, json};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

pub use list::{DraftList, OpenDraft};
pub(super) use offer::Offers;
pub use offer::{Compare, DraftRow};
pub(super) use queue::Job;
pub use queue::Refusal;

pub const IDLE: Duration = Duration::from_secs(2);
pub const CAP: Duration = Duration::from_secs(10);
const MAX_BYTES: usize = 2 * 1024 * 1024;
const MOVED_SEQ: u64 = u64::MAX >> 12;

pub(super) struct DraftState {
    owner: String,
    token: Rc<()>,
    pub base: Option<String>,
    pub sent: Option<String>,
    written: Option<String>,
    replaces: Option<(String, String, u64)>,
    refused: Option<Refusal>,
    idle: Timer,
    cap: Timer,
}

fn same_text(a: &str, b: &str) -> bool {
    fn plain(s: &str) -> impl Iterator<Item = u8> + '_ {
        s.trim_start_matches('\u{feff}').bytes().filter(|b| *b != b'\r')
    }
    plain(a).eq(plain(b))
}

impl DraftState {
    pub fn new(base: &str, cx: &mut App) -> DraftState {
        let (owner, token) = (queue::new_owner(cx), Rc::new(()));
        queue::hold(&owner, &token, cx);
        DraftState { owner, token, base: Some(base.to_owned()), sent: None, written: None, replaces: None, refused: None, idle: Timer::default(), cap: Timer::default() }
    }

    fn stop(&mut self) {
        self.idle.cancel();
        self.cap.cancel();
    }

    pub fn clear(&mut self, cx: &mut App) {
        self.stop();
        self.refused = None;
        if let Some(path) = self.written.take() {
            let job = queue::delete_job(&path, &self.owner, cx);
            queue::push(job, cx);
        }
        if let Some((path, owner, seq)) = self.replaces.take() {
            queue::push(queue::drop_job(&path, &owner, seq), cx);
        }
    }

    fn renew(&mut self, cx: &mut App) {
        self.stop();
        self.owner = queue::new_owner(cx);
        self.written = None;
        queue::hold(&self.owner, &self.token, cx);
    }

    pub fn refusal(&self, cx: &App) -> Option<Refusal> {
        self.refused.or_else(|| queue::refusal(&self.owner, cx))
    }
}

impl EditState {
    fn draft_jobs(&mut self, root: &str, exit: bool, cx: &mut App) -> Vec<Job> {
        let text = self.session.is_dirty().then(|| self.editor.read(cx).text());
        let text = text.filter(|t| !self.draft.base.as_deref().is_some_and(|b| same_text(b, t)));
        self.draft.refused = match &text {
            Some(_) if is_secret_path(&self.path) => Some(Refusal::Secret),
            Some(t) if t.len() > MAX_BYTES => Some(Refusal::TooLarge),
            _ => None,
        };
        if self.draft.refused == Some(Refusal::TooLarge) {
            return Vec::new();
        }
        let Some(text) = text.filter(|_| self.draft.refused.is_none()) else {
            let mut out: Vec<Job> = self.draft.written.take().map(|p| queue::delete_job(&p, &self.draft.owner, cx)).into_iter().collect();
            if self.draft.refused.is_none() {
                out.extend(self.draft.replaces.take().map(|(p, o, seq)| queue::drop_job(&p, &o, seq)));
            }
            return out;
        };
        let moved = self.draft.written.replace(self.path.clone()).filter(|p| *p != self.path);
        let args = json!({"path": self.path, "root": root, "owner": self.draft.owner, "text": text, "baseMtime": self.mtime_ms, "exit": exit});
        let mut job = queue::write_job(args, &self.draft.owner, cx);
        let replaced = self.draft.replaces.take().map(|(p, o, seq)| queue::drop_job(&p, &o, seq));
        job.then = replaced.or_else(|| moved.map(|p| queue::drop_job(&p, &self.draft.owner, MOVED_SEQ))).map(Box::new);
        vec![job]
    }
}

impl FilesView {
    pub(super) fn draft_arm(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_mut() else { return };
        if e.draft.replaces.is_some() && e.session.is_dirty() && !e.editor.read(cx).is_composing() {
            self.draft_flush(cx);
            return;
        }
        e.draft.idle.set(cx, IDLE, |v: &mut FilesView, cx| v.draft_flush(cx));
        if !e.draft.cap.is_set() {
            e.draft.cap.set(cx, CAP, |v: &mut FilesView, cx| v.draft_flush(cx));
        }
    }

    fn draft_flush(&mut self, cx: &mut Context<Self>) {
        let root = self.tree.root.clone();
        let Some(e) = self.edit.as_mut() else { return };
        e.draft.stop();
        if e.session.is_dirty() && e.editor.read(cx).is_composing() {
            self.draft_arm(cx);
            return;
        }
        let before = e.draft.refused;
        for job in e.draft_jobs(&root, false, cx) {
            queue::push(job, cx);
        }
        if before != e.draft.refused {
            cx.notify();
        }
    }

    fn draft_exit(&mut self, cx: &mut App) -> Vec<Job> {
        let root = self.tree.root.clone();
        let Some(e) = self.edit.as_mut().filter(|e| e.session.is_dirty()) else { return Vec::new() };
        e.draft.stop();
        e.draft_jobs(&root, true, cx)
    }
}

pub(super) fn exit_jobs(cx: &mut App) -> Vec<Job> {
    let mut last = Vec::new();
    for view in super::registry::views(cx) {
        last.extend(view.update(cx, |v, cx| v.draft_exit(cx)));
    }
    queue::drain(last, cx)
}

pub(super) fn run_jobs(hub: &Arc<dyn channels::Channels>, jobs: &[Job]) {
    for job in jobs {
        let _ = queue::run(hub, job);
    }
}

pub(crate) fn startup_args(cx: &App) -> Value {
    json!({"live": queue::live_owners(cx)})
}

pub(crate) fn startup_count(reply: &Reply, cx: &App) -> Option<usize> {
    offer::parse_rows(reply).map(|rows| rows.iter().filter(|r| queue::offerable(&r.owner, cx)).count())
}
