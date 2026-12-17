use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{Dismiss, InputEvent, TextInput};
use crate::vm::find::{FindError, FindSource, join_rel};
use crate::vm::quick_open::{Esc, PAGE, QuickList, escape, rank_unless};
use gpui::{App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent, Subscription};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub const ID: &str = "quickopen";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuickEvent {
    Open { root: String, rel: String, path: String, line: Option<u32>, right: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuickPhase {
    NoRoot,
    Loading,
    Ready,
    Failed(FindError),
}

pub struct QuickOpenView {
    pub(super) root: Option<String>,
    pub(super) phase: QuickPhase,
    pub(super) truncated: bool,
    pub(super) total: usize,
    pub(super) list: QuickList,
    pub(super) input: Entity<TextInput>,
    files: Arc<Vec<String>>,
    recent: Vec<String>,
    query: String,
    token: u64,
    cancel: Arc<AtomicBool>,
    _sub: Subscription,
}

impl EventEmitter<Dismiss> for QuickOpenView {}
impl EventEmitter<QuickEvent> for QuickOpenView {}

impl Focusable for QuickOpenView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.focus_handle(cx)
    }
}

impl QuickOpenView {
    pub fn new(root: Option<String>, src: Arc<dyn FindSource>, recent: Vec<String>, cx: &mut Context<Self>) -> QuickOpenView {
        let input = cx.new(|cx| TextInput::new(t(cx, "quick.placeholder"), Some(Icon::Search), cx));
        let sub = cx.subscribe(&input, |this, _, ev: &InputEvent, cx| match ev {
            InputEvent::Changed(q) => this.set_query_text(q, cx),
        });
        let mut v = QuickOpenView {
            phase: if root.is_some() { QuickPhase::Loading } else { QuickPhase::NoRoot },
            root: root.clone(),
            truncated: false,
            total: 0,
            list: QuickList::default(),
            input,
            files: Arc::new(Vec::new()),
            recent,
            query: String::new(),
            token: 0,
            cancel: Arc::new(AtomicBool::new(false)),
            _sub: sub,
        };
        if let Some(root) = root {
            v.load(root, src, cx);
        }
        v
    }

    pub fn phase(&self) -> QuickPhase {
        self.phase
    }

    pub fn list(&self) -> &QuickList {
        &self.list
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    fn load(&mut self, root: String, src: Arc<dyn FindSource>, cx: &mut Context<Self>) {
        let task = cx.background_spawn(async move { src.files(&root) });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |v, cx| {
                match res {
                    Ok(list) => {
                        v.total = list.files.len();
                        v.truncated = list.truncated;
                        v.files = Arc::new(list.files);
                        v.phase = QuickPhase::Ready;
                    }
                    Err(e) => v.phase = QuickPhase::Failed(e),
                }
                v.refilter(cx);
            });
        })
        .detach();
    }

    pub fn set_query_text(&mut self, q: &str, cx: &mut Context<Self>) {
        q.clone_into(&mut self.query);
        self.refilter(cx);
    }

    pub fn set_query(&mut self, q: &str, cx: &mut Context<Self>) {
        self.input.update(cx, |i, cx| i.set_text(q, cx));
    }

    fn refilter(&mut self, cx: &mut Context<Self>) {
        self.token += 1;
        let mine = self.token;
        self.cancel.store(true, Ordering::SeqCst);
        self.cancel = Arc::new(AtomicBool::new(false));
        if self.phase != QuickPhase::Ready {
            cx.notify();
            return;
        }
        let (files, input, recent) = (self.files.clone(), self.query.clone(), self.recent.clone());
        let flag = self.cancel.clone();
        let task = cx.background_spawn(async move { rank_unless(&files, &input, &recent, &flag) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |v, cx| {
                if let Some(result) = result.filter(|_| v.token == mine) {
                    v.list.set(result);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn move_by(&mut self, delta: isize, cx: &mut Context<Self>) {
        self.list.move_by(delta);
        cx.notify();
    }

    pub fn commit(&mut self, right: bool, cx: &mut Context<Self>) {
        let (Some(root), Some(hit)) = (self.root.clone(), self.list.current().cloned()) else { return };
        let path = join_rel(&root, &hit.path);
        cx.emit(QuickEvent::Open { root, rel: hit.path, path, line: self.list.result.line, right });
        cx.emit(Dismiss);
    }

    pub fn escape(&mut self, cx: &mut Context<Self>) {
        match escape(self.query.is_empty()) {
            Esc::Cleared => self.set_query("", cx),
            Esc::Close => cx.emit(Dismiss),
        }
    }

    pub(super) fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let m = ev.keystroke.modifiers;
        match ev.keystroke.key.as_str() {
            "escape" => self.escape(cx),
            "down" => self.move_by(1, cx),
            "up" => self.move_by(-1, cx),
            "pagedown" => self.move_by(PAGE as isize, cx),
            "pageup" => self.move_by(-(PAGE as isize), cx),
            "enter" => self.commit(m.control || m.platform, cx),
            _ => return,
        }
        cx.stop_propagation();
    }
}
