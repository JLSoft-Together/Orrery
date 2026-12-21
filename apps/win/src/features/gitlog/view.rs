use super::detail::{CommitInfo, parse_detail, tree_rows};
use super::filediff::FileDiff;
use super::ops::OpsState;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{CodeScroll, InputEvent, TextInput, Timer};
use crate::vm::git_remote::Access;
use crate::vm::git_log::{GitLogSource, LogReply, deliver, local_offset_min, now_ms, run_cmd};
use crate::vm::watch::RepoWatcher;
use core_vm::derive::local::Zone;
use core_vm::git_refs::{LOG_DEBOUNCE_MS, LogCmd, LogState};
use core_vm::git_view::ChangesTreeRow;
use gpui::{App, AppContext, Context, Entity, FocusHandle, Focusable, Pixels, Point, Subscription, Task, UniformListScrollHandle};
use serde_json::{Map, Value, json};
use std::cell::Cell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone)]
pub struct LogDeps {
    pub src: Arc<dyn GitLogSource>,
    pub watcher: Arc<dyn RepoWatcher>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    Branch,
    User,
    Row { at: Point<Pixels>, ix: usize },
}

pub struct LogView {
    pub(super) repo: String,
    pub(super) deps: LogDeps,
    pub(super) state: LogState,
    pub(super) info: Option<CommitInfo>,
    pub(super) info_hash: Option<String>,
    pub(super) collapsed: BTreeSet<String>,
    pub(super) tree: Vec<ChangesTreeRow>,
    pub(super) diff: FileDiff,
    pub(super) contains: Option<Vec<String>>,
    pub(super) menu: Option<Menu>,
    pub(super) copied: bool,
    pub(super) diff_full: bool,
    pub(super) text_input: Entity<TextInput>,
    pub(super) path_input: Entity<TextInput>,
    pub(super) from_input: Entity<TextInput>,
    pub(super) to_input: Entity<TextInput>,
    pub(super) table: UniformListScrollHandle,
    pub(super) code: CodeScroll,
    pub(super) table_w: Rc<Cell<f32>>,
    pub(super) table_h: Rc<Cell<f32>>,
    pub(super) focus: FocusHandle,
    pub(super) pending_refresh: bool,
    pub(super) refreshes: usize,
    pub(super) ops: OpsState,
    pub(super) compact: Option<super::compact::OpenCommitFn>,
    pub(super) outgoing: std::collections::HashSet<String>,
    pub(super) boundary: Option<usize>,
    debounce: Timer,
    pub(super) diff_token: u64,
    pub(super) contains_token: u64,
    pub(super) range_token: u64,
    pub(super) range: Option<super::range::RangeSel>,
    pub(super) tracking: Option<core_vm::git_refs::Tracking>,
    pub(super) incoming: bool,
    watch: Option<Task<()>>,
    _subs: Vec<Subscription>,
}

impl Focusable for LogView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

pub(super) fn zone() -> impl Zone {
    local_offset_min
}

impl LogView {
    pub fn new(repo: String, deps: LogDeps, cx: &mut Context<Self>) -> LogView {
        let text_input = cx.new(|cx| TextInput::search(t(cx, "log.filter.text"), "log-text", cx));
        let path_input = cx.new(|cx| TextInput::new(t(cx, "log.filter.path"), Some(Icon::Folder), cx).named("log-path"));
        let from_input = cx.new(|cx| TextInput::new(t(cx, "log.filter.from"), Some(Icon::Clock), cx).named("log-from"));
        let to_input = cx.new(|cx| TextInput::new(t(cx, "log.filter.to"), Some(Icon::Clock), cx).named("log-to"));
        let subs = vec![
            cx.subscribe(&from_input, |this, _, ev: &InputEvent, cx| match ev {
                InputEvent::Changed(q) => this.set_day("from", q, cx),
            }),
            cx.subscribe(&to_input, |this, _, ev: &InputEvent, cx| match ev {
                InputEvent::Changed(q) => this.set_day("to", q, cx),
            }),
            cx.subscribe(&text_input, |this, _, ev: &InputEvent, cx| match ev {
                InputEvent::Changed(q) => this.patch_new(json!({ "text": q }), cx),
            }),
            cx.subscribe(&path_input, |this, _, ev: &InputEvent, cx| match ev {
                InputEvent::Changed(q) => {
                    let paths: Vec<String> = Some(q.trim()).filter(|p| !p.is_empty()).map(str::to_owned).into_iter().collect();
                    this.patch_new(json!({ "paths": paths }), cx)
                }
            }),
        ];
        let (state, cmds) = LogState::new(&repo, LOG_DEBOUNCE_MS);
        let mut v = LogView {
            repo,
            deps,
            state,
            info: None,
            info_hash: None,
            collapsed: BTreeSet::new(),
            tree: Vec::new(),
            diff: FileDiff::default(),
            contains: None,
            menu: None,
            copied: false,
            diff_full: false,
            text_input,
            path_input,
            from_input,
            to_input,
            table: UniformListScrollHandle::new(),
            code: CodeScroll::default(),
            table_w: Rc::new(Cell::new(0.0)),
            table_h: Rc::new(Cell::new(0.0)),
            focus: cx.focus_handle(),
            pending_refresh: false,
            refreshes: 0,
            ops: OpsState::new(cx),
            compact: None,
            outgoing: Default::default(),
            boundary: None,
            debounce: Timer::default(),
            diff_token: 0,
            contains_token: 0,
            range_token: 0,
            range: None,
            tracking: None,
            incoming: false,
            watch: None,
            _subs: subs,
        };
        v.dispatch(cmds, cx);
        v
    }

    pub fn state(&self) -> &LogState {
        &self.state
    }

    pub fn repo(&self) -> &str {
        &self.repo
    }

    pub fn commit_info(&self) -> Option<&CommitInfo> {
        self.info.as_ref()
    }

    pub fn file_diff(&self) -> &FileDiff {
        &self.diff
    }

    pub fn menu(&self) -> Option<&Menu> {
        self.menu.as_ref()
    }

    pub fn diff_full(&self) -> bool {
        self.diff_full
    }

    pub fn pending_refresh(&self) -> bool {
        self.pending_refresh
    }

    pub fn day_invalid(&self, from: bool, cx: &App) -> bool {
        if from { self.from_input.read(cx).is_invalid() } else { self.to_input.read(cx).is_invalid() }
    }

    pub fn filter_text(&mut self, q: &str, cx: &mut Context<Self>) {
        self.patch(json!({ "text": q }), cx);
    }

    pub fn refresh_count(&self) -> usize {
        self.refreshes
    }

    pub(super) fn dispatch(&mut self, cmds: Vec<LogCmd>, cx: &mut Context<Self>) {
        for cmd in cmds {
            match cmd {
                LogCmd::Debounce { ms } => self.arm_debounce(ms, cx),
                LogCmd::CancelDebounce => self.debounce.cancel(),
                LogCmd::Watch { root } => self.start_watch(&root, cx),
                LogCmd::Unwatch { .. } => self.watch = None,
                LogCmd::Commit { .. } if self.compact.is_some() => {}
                run => self.run_async(run, cx),
            }
        }
        cx.notify();
    }

    fn arm_debounce(&mut self, ms: u64, cx: &mut Context<Self>) {
        self.debounce.set(cx, Duration::from_millis(ms), |v, cx| {
            let cmds = v.state.debounce_fired(now_ms(), &zone());
            v.dispatch(cmds, cx);
        });
    }

    fn run_async(&mut self, cmd: LogCmd, cx: &mut Context<Self>) {
        let src = self.deps.src.clone();
        let task = cx.background_spawn(async move { run_cmd(src.as_ref(), &cmd) });
        cx.spawn(async move |this, cx| {
            let Some(reply) = task.await else { return };
            let _ = this.update(cx, |v, cx| v.on_reply(reply, cx));
        })
        .detach();
    }

    fn on_reply(&mut self, reply: LogReply, cx: &mut Context<Self>) {
        let refs = matches!(reply, LogReply::Refs { .. });
        let moved = refs || matches!(reply, LogReply::Page { .. });
        let next = deliver(&mut self.state, reply, now_ms(), &zone());
        if moved {
            self.sync_outgoing();
            self.refresh_range(cx);
        }
        if refs {
            self.rebuild_refs(cx);
            self.sync_stash_root(cx);
        }
        self.after_state(cx);
        self.dispatch(next, cx);
        self.check_reveal(cx);
    }

    pub(super) fn after_state(&mut self, cx: &mut Context<Self>) {
        let bad = self.state.page_error.is_some() && self.state.filters.regex && !self.state.filters.text.trim().is_empty();
        if self.text_input.read(cx).is_invalid() != bad {
            self.text_input.update(cx, |i, cx| i.set_invalid(bad, cx));
        }
        self.sync_detail(cx);
    }

    fn sync_detail(&mut self, cx: &mut Context<Self>) {
        let info = self.state.detail.as_ref().and_then(parse_detail);
        let hash = info.as_ref().map(|i| i.hash.clone());
        if hash == self.info_hash {
            return;
        }
        self.range = None;
        self.range_token += 1;
        self.info_hash = hash.clone();
        self.diff_full = self.diff_full && info.is_some();
        self.info = info;
        self.collapsed.clear();
        self.diff = FileDiff::default();
        self.contains = None;
        self.diff_token += 1;
        self.contains_token += 1;
        self.rebuild_tree();
        let Some(hash) = hash else { return };
        self.load_contains(&hash, cx);
        if let Some(first) = super::detail::file_paths(&self.tree).into_iter().next() {
            self.open_file(&first, cx);
        }
    }

    pub(super) fn rebuild_tree(&mut self) {
        self.tree = self.info.as_ref().map(|i| tree_rows(&i.files, &self.collapsed)).unwrap_or_default();
    }

    fn load_contains(&mut self, hash: &str, cx: &mut Context<Self>) {
        let Some(root) = self.state.root.clone() else { return };
        self.contains_token += 1;
        let mine = self.contains_token;
        let (src, hash) = (self.deps.src.clone(), hash.to_owned());
        let task = cx.background_spawn(async move { src.contains(&root, &hash) });
        cx.spawn(async move |this, cx| {
            let found = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.contains_token == mine {
                    v.contains = found.ok();
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn open_file(&mut self, path: &str, cx: &mut Context<Self>) {
        if self.range.is_some() {
            return self.open_range_file(path, cx);
        }
        let (Some(info), Some(root)) = (self.info.as_ref(), self.state.root.clone()) else { return };
        let orig = info.files.iter().find(|f| f.path == path).and_then(|f| f.orig_path.clone());
        let hash = info.hash.clone();
        self.diff = FileDiff::loading(path);
        self.diff_token += 1;
        let mine = self.diff_token;
        let (src, p) = (self.deps.src.clone(), path.to_owned());
        let task = cx.background_spawn(async move {
            match src.diff(&root, &hash, &p, orig.as_deref()) {
                Ok(d) => FileDiff::build(&p, d),
                Err(e) => FileDiff::failed(&p, e),
            }
        });
        cx.spawn(async move |this, cx| {
            let built = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.diff_token == mine {
                    v.code.sync(built.rows.len());
                    v.diff = built;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn start_watch(&mut self, root: &str, cx: &mut Context<Self>) {
        let Some(handle) = self.deps.watcher.watch(root) else { return };
        self.watch = Some(cx.spawn(async move |this, cx| {
            while handle.tick().await {
                if this.update(cx, |v, cx| v.on_tick(cx)).is_err() {
                    break;
                }
            }
        }));
    }

    fn on_tick(&mut self, cx: &mut Context<Self>) {
        self.pending_refresh = true;
        cx.notify();
    }

    pub(super) fn refresh_now(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.state.root.clone() else { return };
        self.refreshes += 1;
        let cmds = self.state.changes_updated(&root, true, false);
        self.dispatch(cmds, cx);
        self.load_stashes(Access::Quiet, cx);
        self.reload_preview(Access::Quiet, cx);
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        let cmds = self.state.reload();
        self.dispatch(cmds, cx);
    }

    pub(super) fn patch(&mut self, patch: Value, cx: &mut Context<Self>) {
        let map: Map<String, Value> = patch.as_object().cloned().unwrap_or_default();
        let cmds = self.state.set_filters(&map);
        self.dispatch(cmds, cx);
    }

    pub(super) fn patch_new(&mut self, patch: Value, cx: &mut Context<Self>) {
        let cur = serde_json::to_value(&self.state.filters).unwrap_or(Value::Null);
        let same = patch.as_object().is_some_and(|p| p.iter().all(|(k, v)| cur.get(k) == Some(v)));
        if !same {
            self.patch(patch, cx);
        }
    }

    pub(super) fn request_more(&mut self, cx: &mut Context<Self>) {
        if !self.state.more || self.state.loading || self.state.loading_more {
            return;
        }
        cx.spawn(async move |this, cx| {
            let _ = this.update(cx, |v, cx| {
                let cmds = v.state.load_more(now_ms(), &zone());
                v.dispatch(cmds, cx);
            });
        })
        .detach();
    }

    pub(super) fn tick_refresh_later(&mut self, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.pending_refresh) {
            return;
        }
        cx.spawn(async move |this, cx| {
            let _ = this.update(cx, |v, cx| v.refresh_now(cx));
        })
        .detach();
    }
}
