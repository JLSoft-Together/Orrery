use super::find::FindState;
use super::ime::ImeState;
use super::element::{BLINK, blink_idle, blink_on};
use super::paint::{Overlay, PaintState, PaintStats, grid_size, measure, needs_measure, paint, paint_preedit};
use super::select::{link_span, spans};
use super::session::{LocalPty, TermSession};
use crate::ui::fonts;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, InputEvent, TextInput, Tone};
use crate::ui::theme::{hsla, theme};
use crate::ui::tokens::shell::PaneHead;
use crate::ui::tokens::{Size, Space};
use alacritty_terminal::grid::Scroll;
use gpui::{
    App, Bounds, Context, ElementInputHandler, Entity, FocusHandle, Focusable, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Render,
    ScrollEvent, Subscription, Task, Window, actions, canvas, div, point, prelude::*, size,
};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

actions!(terminal, [Copy, Paste, Find]);

#[derive(Clone, Debug, PartialEq)]
pub enum LinkKind {
    Url(String),
    File { path: String, line: Option<u32> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct HoverLink {
    pub start: (i64, u16),
    pub end: (i64, u16),
    pub kind: LinkKind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TermEvent {
    LinkCopied,
    Pasted(crate::vm::pasted::PastedItem),
    OpenFile { path: String, line: Option<u32> },
    Commands(Vec<term_core::history::CmdEntry>),
}

pub type AgentProbe = Rc<dyn Fn(Option<u32>, &App) -> Option<crate::vm::launch::LaunchAgent>>;

pub struct TerminalView {
    pub(super) session: Option<Rc<TermSession>>,
    pub(super) failed: Option<String>,
    pub(super) paint: Rc<RefCell<PaintState>>,
    pub(super) bounds: Rc<RefCell<Bounds<Pixels>>>,
    pub(super) focus: FocusHandle,
    pub(super) ime: ImeState,
    pub(super) scroll_rem: f32,
    pub(super) selecting: bool,
    pub(super) reporting: bool,
    pub(super) mouse_cell: Option<(u16, u16)>,
    pub(super) hover: Option<HoverLink>,
    pub(super) find: FindState,
    pub(super) find_input: Option<(Entity<TextInput>, Subscription)>,
    pub(super) pending: bool,
    pub(super) unowned: bool,
    pub(super) _wake: Option<Task<()>>,
    last_input: Instant,
    blink_task: Option<Task<()>>,
    blink_done: bool,
    was_focused: bool,
    cursor_always: bool,
    fixed: bool,
    pub(super) agent: Option<AgentProbe>,
}

impl gpui::EventEmitter<TermEvent> for TerminalView {}

impl TerminalView {
    pub fn shell(cwd: Option<PathBuf>, cx: &mut Context<Self>) -> TerminalView {
        TerminalView::spawn(cwd, None, cx)
    }

    pub fn spawn(cwd: Option<PathBuf>, program: Option<&str>, cx: &mut Context<Self>) -> TerminalView {
        if cx.try_global::<LocalPty>().is_some_and(|p| !p.0) {
            return TerminalView::screen("", cx);
        }
        let (tx, rx) = async_channel::bounded::<()>(1);
        let mut view = TerminalView::blank(cx);
        match TermSession::spawn(80, 24, cwd, program, tx) {
            Ok(s) => {
                view.session = Some(Rc::new(s));
                view._wake = Some(cx.spawn(async move |this, cx| super::remote::pump(rx, this, cx).await));
            }
            Err(e) => view.failed = Some(e.to_string()),
        }
        view
    }

    pub fn screen(ansi: &str, cx: &mut Context<Self>) -> TerminalView {
        let mut view = TerminalView::blank(cx);
        view.session = Some(Rc::new(TermSession::screen(ansi, 100, 30)));
        view
    }

    pub fn fixture(bytes: &[u8], cols: u16, rows: u16, cursor: bool, cx: &mut Context<Self>) -> TerminalView {
        TerminalView::with_model(TermSession::bytes(bytes, cols, rows), cursor, cx)
    }

    pub fn with_model(session: TermSession, cursor: bool, cx: &mut Context<Self>) -> TerminalView {
        let mut view = TerminalView::blank(cx);
        view.session = Some(Rc::new(session));
        view.cursor_always = cursor;
        view.fixed = true;
        view
    }

    pub fn paint_stats(&self) -> PaintStats {
        self.paint.borrow().stats
    }

    pub fn grid_bounds(&self) -> Option<Bounds<Pixels>> {
        let s = self.session.as_ref()?;
        let st = self.paint.borrow();
        let (cols, rows) = {
            let m = s.model();
            (m.cols(), m.rows())
        };
        let origin = self.bounds.borrow().origin;
        Some(Bounds::new(origin, size(st.cell_w * f32::from(cols), st.cell_h * f32::from(rows))))
    }

    fn ensure_blink(&mut self, focused: bool, cx: &mut Context<Self>) {
        if focused && !self.was_focused {
            self.last_input = Instant::now();
            self.blink_task = None;
        }
        self.was_focused = focused;
        if !focused || self.blink_done {
            self.blink_task = None;
            self.blink_done = false;
        }
        if !focused || self.blink_task.is_some() || blink_idle(self.last_input.elapsed()) {
            return;
        }
        self.blink_task = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(BLINK).await;
                let go = this.update(cx, |v, cx| {
                    cx.notify();
                    let alive = !blink_idle(v.last_input.elapsed());
                    v.blink_done = !alive;
                    alive
                });
                if !matches!(go, Ok(true)) {
                    break;
                }
            }
        }));
    }

    pub(super) fn blank(cx: &mut Context<Self>) -> TerminalView {
        TerminalView {
            session: None,
            failed: None,
            paint: Rc::new(RefCell::new(PaintState::default())),
            bounds: Rc::new(RefCell::new(Bounds::default())),
            focus: cx.focus_handle(),
            ime: ImeState::default(),
            scroll_rem: 0.0,
            selecting: false,
            reporting: false,
            mouse_cell: None,
            hover: None,
            find: FindState::default(),
            find_input: None,
            pending: false,
            unowned: false,
            _wake: None,
            last_input: Instant::now(),
            blink_task: None,
            blink_done: false,
            was_focused: false,
            cursor_always: false,
            fixed: false,
            agent: None,
        }
    }

    pub fn pending(&self) -> bool {
        self.pending
    }

    pub fn unowned(&self) -> bool {
        self.unowned
    }

    pub fn failed(&self) -> Option<&str> {
        self.failed.as_deref()
    }

    pub fn exited(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.has_pty() && !s.is_live())
    }

    pub fn session(&self) -> Option<&Rc<TermSession>> {
        self.session.as_ref()
    }

    pub fn find_state(&self) -> &FindState {
        &self.find
    }

    pub(super) fn send(&mut self, bytes: &[u8], cx: &mut Context<Self>) {
        let Some(s) = &self.session else { return };
        if bytes.is_empty() || !s.is_live() {
            return;
        }
        self.last_input = Instant::now();
        self.blink_task = None;
        {
            let mut m = s.model();
            super::select::clear(&mut m);
            m.term_mut().scroll_display(Scroll::Bottom);
        }
        s.write(bytes);
        cx.notify();
    }

    pub(super) fn focused_now(&self) -> bool {
        self.was_focused
    }

    pub(super) fn cursor_cell(&self) -> (u16, u16) {
        let Some(s) = &self.session else { return (0, 0) };
        let cur = s.model().term().grid().cursor.point;
        (cur.line.0.max(0) as u16, cur.column.0 as u16)
    }

    pub fn open_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.find_input.is_none() {
            let input = cx.new(|cx| TextInput::new(t(cx, "find.placeholder"), Some(Icon::Search), cx));
            let sub = cx.subscribe(&input, |this, _, ev: &InputEvent, cx| match ev {
                InputEvent::Changed(q) => this.search(q, cx),
            });
            self.find_input = Some((input, sub));
        }
        self.find.open = true;
        if let Some((input, _)) = &self.find_input {
            let h = input.focus_handle(cx);
            window.focus(&h, cx);
        }
        cx.notify();
    }

    pub fn set_find_query(&mut self, query: &str, cx: &mut Context<Self>) {
        if let Some((input, _)) = &self.find_input {
            input.update(cx, |i, cx| i.set_text(query, cx));
        }
        self.search(query, cx);
    }

    pub fn search(&mut self, query: &str, cx: &mut Context<Self>) {
        let Some(s) = self.session.clone() else { return };
        let hits = super::find::search_model(&s.model(), query);
        self.find.set_hits(hits);
        if let Some(h) = self.find.current() {
            super::select::reveal(&mut s.model(), h.abs);
        }
        cx.notify();
    }

    pub fn find_step(&mut self, forward: bool, cx: &mut Context<Self>) {
        let Some(s) = self.session.clone() else { return };
        if let Some(h) = self.find.step(forward) {
            super::select::reveal(&mut s.model(), h.abs);
        }
        cx.notify();
    }

    pub fn close_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.find.close();
        self.find_input = None;
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn on_find_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match ev.keystroke.key.as_str() {
            "escape" => self.close_find(window, cx),
            "enter" => self.find_step(!ev.keystroke.modifiers.shift, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn find_bar(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let (input, _) = self.find_input.as_ref()?;
        let n = self.find.hits.len();
        let label = match self.find.active {
            Some(i) if n > 0 => t_args(cx, "find.count", &[("at", (i + 1).to_string()), ("total", n.to_string())]),
            _ => t(cx, "find.none"),
        };
        Some(
            kit::popover(cx)
                .id("find-bar")
                .absolute()
                .top(Space::MD)
                .right(Space::XL)
                .w(Size::FIND_W)
                .flex_row()
                .items_center()
                .gap(Space::XS)
                .px(Space::MD)
                .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.on_find_key(ev, window, cx)))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(div().flex_1().min_w_0().child(input.clone()))
                .child(kit::caption(label, cx).flex_none())
                .child(kit::icon_button("find-prev", Icon::ChevronUp, cx).on_click(cx.listener(|this, _, _, cx| this.find_step(false, cx))))
                .child(kit::icon_button("find-next", Icon::ChevronDown, cx).on_click(cx.listener(|this, _, _, cx| this.find_step(true, cx))))
                .child(kit::icon_button("find-close", Icon::Close, cx).on_click(cx.listener(|this, _, window, cx| this.close_find(window, cx))))
                .into_any_element(),
        )
    }
}

impl Focusable for TerminalView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for TerminalView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = theme(cx);
        let well = hsla(th.term.bg);
        let palette = th.term.clone();
        let font = fonts::term_size(cx);
        let focused = self.focus.is_focused(window);
        let active = focused && window.is_window_active();
        self.ensure_blink(active, cx);
        let blink = blink_on(active, self.last_input.elapsed());
        let (fixed, drag) = (self.fixed, self.selecting || self.reporting);
        let show_cursor = self.cursor_always || self.session.as_deref().is_some_and(TermSession::has_pty);
        let root = div().id("terminal").key_context("Terminal").track_focus(&self.focus).relative().size_full().bg(well).p(PaneHead::TERM_PAD);
        let Some(session) = self.session.clone() else { return root };
        let (st, bounds_slot, focus, entity) = (self.paint.clone(), self.bounds.clone(), self.focus.clone(), cx.entity());
        let marked = self.ime.marked().to_owned();
        let cursor = self.cursor_cell();
        let (over_spans, link) = {
            let m = session.model();
            (spans(&m, &self.find), self.hover.as_ref().map(|h| link_span(&m, h.start, h.end)).unwrap_or_default())
        };
        let bar = self.find_bar(cx);
        let marks = session.marks().lock().clone();
        let strip = super::marks_strip::strip(&marks, cx);
        root.on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.on_key(ev, window, cx)))
            .on_scroll(cx.listener(|this, ev: &ScrollEvent, _, cx| this.on_scroll(ev, cx)))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, ev: &MouseDownEvent, window, cx| this.mouse_down(ev, window, cx)))
            .on_mouse_down(MouseButton::Right, cx.listener(|this, ev: &MouseDownEvent, window, cx| this.right_click(ev, window, cx)))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| this.mouse_move(ev, cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, ev: &MouseUpEvent, _, cx| this.mouse_up(ev, cx)))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|this, ev: &MouseUpEvent, _, cx| this.mouse_up(ev, cx)))
            .on_action(cx.listener(|this, _: &Copy, _, cx| {
                this.copy(cx);
            }))
            .on_action(cx.listener(|this, _: &Paste, _, cx| this.paste(cx)))
            .on_action(cx.listener(|this, _: &Find, window, cx| this.open_find(window, cx)))
            .when(self.hover.is_some(), |d| d.cursor_pointer())
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, cx| {
                        let mut s = st.borrow_mut();
                        if needs_measure(&s, font, window.scale_factor()) {
                            measure(window, &mut s, font);
                        }
                        s.focused = focused;
                        s.blink_on = blink;
                        if !fixed {
                            let (cols, rows) = grid_size(&s, bounds);
                            session.resize(cols, rows);
                        }
                        paint(&mut s, &session, &palette, Overlay { spans: &over_spans, link: &link }, show_cursor, bounds, window, cx);
                        *bounds_slot.borrow_mut() = bounds;
                        if drag {
                            super::mouse::watch_drag(window, entity.clone(), bounds);
                        }
                        if focused {
                            window.handle_input(&focus, ElementInputHandler::new(bounds, entity.clone()), cx);
                            let origin = bounds.origin + point(s.cell_w * f32::from(cursor.1), s.cell_h * f32::from(cursor.0));
                            paint_preedit(window, cx, &s, origin, &marked);
                        }
                    },
                )
                .size_full(),
            )
            .when_some(bar, |d, bar| d.child(bar))
            .when_some(strip, |d, s| d.child(s.absolute().bottom(Space::MD).left(Space::XL).px(Space::SM).bg(well)))
            .when(self.exited(), |d| d.child(kit::caption(t(cx, "term.exited"), cx).absolute().bottom(Space::MD).right(Space::XL).text_color(Tone::Tertiary.color(theme(cx)))))
    }
}
