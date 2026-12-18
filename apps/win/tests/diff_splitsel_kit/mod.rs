use core_vm::diff::{DiffLayout, Side};
use gpui::{IntoElement, Render, Window, div, prelude::*, Bounds, Entity, Modifiers, MouseButton, MouseDownEvent, Pixels, Point, TestAppContext, VisualTestContext, point, px};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::changes::{ChangesDeps, ChangesView};
use orrery_win::ui::kit::{DiffItem, split_text_left};
use orrery_win::ui::theme::Theme;
use orrery_win::ui::tokens::parts::CodeView;
use orrery_win::vm::git::{GitChangeKind, GitError, GitFileChange, GitSource, GitWorktree};
use orrery_win::vm::notes::MemoryNoteStore;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs::Prefs;
use orrery_win::vm::prefs_store::PrefsStore;
use orrery_win::vm::watch::ManualWatcher;
use orrery_win::window::main_win::install_globals;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

pub const TEXT: &str = "diff --git a/f.txt b/f.txt\n--- a/f.txt\n+++ b/f.txt\n@@ -1,6 +1,7 @@\n keep one\n-old alpha\n-old beta\n+new alpha Vie\u{0302}\u{0323}t\n+new beta\n+new gamma\n mid line\n-gone line\n tail\n";
pub const LEFT_ALL: &str = "keep one\nold alpha\nold beta\nmid line\ngone line\ntail";
pub const RIGHT_ALL: &str = "keep one\nnew alpha Vie\u{0302}\u{0323}t\nnew beta\nnew gamma\nmid line\ntail";

pub struct Fixed(pub Mutex<String>);

impl Fixed {
    pub fn new(text: &str) -> Arc<Fixed> {
        Arc::new(Fixed(Mutex::new(text.to_owned())))
    }

    pub fn set(&self, text: &str) {
        if let Ok(mut t) = self.0.lock() {
            *t = text.to_owned();
        }
    }
}

impl GitSource for Fixed {
    fn status(&self, _: &str) -> Result<Vec<GitFileChange>, GitError> {
        Ok(vec![GitFileChange::new("f.txt", GitChangeKind::Modified, false)])
    }

    fn diff(&self, _: &str, _: &GitFileChange) -> Result<String, GitError> {
        Ok(self.0.lock().map(|t| t.clone()).unwrap_or_default())
    }

    fn worktrees(&self, _: &str) -> Result<Vec<GitWorktree>, GitError> {
        Ok(Vec::new())
    }
}

pub fn deps(git: Arc<dyn GitSource>) -> ChangesDeps {
    ChangesDeps { git, watcher: Arc::new(ManualWatcher::default()), input: Arc::new(DevPaneInput::default()), notes: Arc::new(MemoryNoteStore::default()), targets: Rc::new(|_| vec![]) }
}

pub struct Host {
    view: Entity<ChangesView>,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>();
        div().size_full().bg(t.canvas).text_color(t.ink).child(self.view.clone())
    }
}

pub fn paint(_: &Entity<ChangesView>, cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| {
        let drawn = window.draw(cx);
        drawn.clear(cx);
    });
}

pub fn open(cx: &mut TestAppContext, git: Arc<Fixed>) -> (Entity<ChangesView>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(PrefsStore::memory(Prefs::default()));
    });
    let d = deps(git);
    let handle = cx.add_window(move |_, cx| Host { view: cx.new(|cx| ChangesView::new("/r/orrery".into(), d, cx)) });
    let view = handle.read_with(cx, |h, _| h.view.clone()).expect("host");
    let vcx: &mut VisualTestContext = Box::leak(Box::new(VisualTestContext::from_window(handle.into(), cx)));
    vcx.simulate_resize(gpui::size(px(1280.0), px(800.0)));
    vcx.run_until_parked();
    view.update(vcx, |v, cx| v.set_layout(DiffLayout::Split, cx));
    vcx.run_until_parked();
    paint(&view, vcx);
    (view, vcx)
}

pub fn row(view: &Entity<ChangesView>, cx: &VisualTestContext, side: Side, text: &str) -> usize {
    view.read_with(cx, |v, _| {
        let items = &v.state().diff.split_items;
        let items = if side == Side::Left { &items.0 } else { &items.1 };
        items.iter().position(|i| matches!(i, DiffItem::Row(r) if r.text == text)).expect("row in that column")
    })
}

#[derive(Clone, Copy)]
pub enum Col {
    Start,
    End,
}

pub fn spot(view: &Entity<ChangesView>, cx: &VisualTestContext, side: Side, ix: usize, col: Col) -> Point<Pixels> {
    let b: Bounds<Pixels> = view.read_with(cx, |v, _| v.split_pane_bounds(side));
    assert!(b.size.width > px(100.0) && b.size.height > px(100.0), "pane was not painted: {b:?}");
    let y = b.origin.y + px(f32::from(CodeView::ROW) * (ix as f32 + 0.5));
    let x = match col {
        Col::Start => b.origin.x + split_text_left() - px(2.0),
        Col::End => b.origin.x + b.size.width - px(2.0),
    };
    point(x, y)
}

thread_local! {
    pub static LAST: std::cell::Cell<Point<Pixels>> = const { std::cell::Cell::new(Point { x: px(0.0), y: px(0.0) }) };
}

pub fn down(view: &Entity<ChangesView>, cx: &mut VisualTestContext, side: Side, ix: usize, col: Col, clicks: usize, mods: Modifiers) {
    let at = spot(view, cx, side, ix, col);
    LAST.with(|l| l.set(at));
    cx.simulate_event(MouseDownEvent { position: at, modifiers: mods, button: MouseButton::Left, click_count: clicks, first_mouse: false });
}

pub fn drag(view: &Entity<ChangesView>, cx: &mut VisualTestContext, side: Side, ix: usize, col: Col) {
    let at = spot(view, cx, side, ix, col);
    LAST.with(|l| l.set(at));
    cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
}

pub fn up(_: &Entity<ChangesView>, cx: &mut VisualTestContext) {
    cx.simulate_mouse_up(LAST.with(|l| l.get()), MouseButton::Left, Modifiers::none());
}

pub fn copied(view: &Entity<ChangesView>, cx: &VisualTestContext) -> Option<String> {
    view.read_with(cx, |v, _| v.text_selection_string())
}
