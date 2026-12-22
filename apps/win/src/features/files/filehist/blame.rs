use super::BLAME_DEADLINE;
use super::blame_model::{Blame, is_cancelled, parse_blame};
use super::history_model::Slot;
use crate::ui::i18n::{I18n, t};
use crate::ui::kit::Timer;
use crate::vm::channels::{ChannelError, ChannelHub};
use crate::vm::git_log::local_offset_min;
use crate::vm::remote_model::now_secs;
use crate::vm::watch::RepoWatcher;
use gpui::{AppContext, Context, Task};
use parking_lot::Mutex;
use serde_json::json;
use std::sync::Arc;

static RETRIES: Mutex<()> = Mutex::new(());

pub struct BlameColumn {
    path: String,
    state: Slot<Blame>,
    token: u64,
    busy: bool,
    dirty: bool,
    retried: bool,
    timer: Timer,
    watcher: Option<Arc<dyn RepoWatcher>>,
    watched: Option<(String, Task<()>)>,
}

impl BlameColumn {
    pub fn new(path: String, root: &str, watcher: Option<Arc<dyn RepoWatcher>>, cx: &mut Context<Self>) -> BlameColumn {
        let mut c = BlameColumn { path, state: Slot::Loading, token: 0, busy: false, dirty: false, retried: false, timer: Timer::default(), watcher, watched: None };
        c.watch(root, cx);
        c.load(cx);
        c
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn state(&self) -> &Slot<Blame> {
        &self.state
    }

    pub fn retry(&mut self, cx: &mut Context<Self>) {
        self.load(cx);
    }

    pub fn time_out(&mut self, cx: &mut Context<Self>) {
        self.token += 1;
        self.busy = false;
        self.dirty = false;
        self.timer.cancel();
        self.state = Slot::Failed("filehist.timeout");
        cx.notify();
    }

    pub fn load(&mut self, cx: &mut Context<Self>) {
        self.state = Slot::Loading;
        self.start(cx);
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            self.dirty = true;
        } else {
            self.start(cx);
        }
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        self.token += 1;
        self.busy = true;
        self.dirty = false;
        self.retried = false;
        let mine = self.token;
        self.timer.set(cx, BLAME_DEADLINE, move |c: &mut BlameColumn, cx| {
            if c.token == mine {
                c.time_out(cx);
            }
        });
        self.ask(mine, false, cx);
        cx.notify();
    }

    fn ask(&mut self, mine: u64, alone: bool, cx: &mut Context<Self>) {
        let hub = cx.try_global::<ChannelHub>().map(|h| h.0.clone());
        let locale = if cx.global::<I18n>().locale() == ui_base::i18n::Locale::Vi { "vi" } else { "en" };
        let uncommitted = t(cx, "filehist.blame.uncommitted");
        let path = self.path.clone();
        let task = cx.background_spawn(async move {
            let _turn = alone.then(|| RETRIES.lock());
            let reply = match hub {
                Some(h) => h.call("ccm:git-blame", &[json!(path)]),
                None => Err(ChannelError::Offline),
            };
            (is_cancelled(&reply), parse_blame(&reply, locale, &uncommitted, &local_offset_min, now_secs()))
        });
        cx.spawn(async move |this, cx| {
            let (cancelled, parsed) = task.await;
            let _ = this.update(cx, |c, cx| c.landed(mine, cancelled, parsed, cx));
        })
        .detach();
    }

    fn landed(&mut self, mine: u64, cancelled: bool, parsed: Result<Blame, &'static str>, cx: &mut Context<Self>) {
        if self.token != mine {
            return;
        }
        if cancelled && !self.retried {
            self.retried = true;
            self.ask(mine, true, cx);
            return;
        }
        self.busy = false;
        self.timer.cancel();
        match parsed {
            Ok(b) => {
                let root = b.root.clone();
                self.state = Slot::Ready(b);
                self.watch(&root, cx);
            }
            Err(k) => self.state = Slot::Failed(k),
        }
        if self.dirty {
            self.start(cx);
        }
        cx.notify();
    }

    fn watch(&mut self, root: &str, cx: &mut Context<Self>) {
        if root.is_empty() || self.watched.as_ref().is_some_and(|(r, _)| r == root) {
            return;
        }
        let Some(handle) = self.watcher.as_ref().and_then(|w| w.watch(root)) else { return };
        let task = cx.spawn(async move |this, cx| {
            while handle.tick().await {
                if this.update(cx, BlameColumn::refresh).is_err() {
                    break;
                }
            }
        });
        self.watched = Some((root.to_owned(), task));
    }
}
