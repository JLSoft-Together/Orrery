use super::find::FindState;
use super::ime::{ImeState, cells};
use super::paint::{Overlay, PaintState, grid_size, measure, paint};
use super::select::{link_span, spans};
use super::session::TermSession;
use crate::ui::fonts;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, InputEvent, TextInput, Tone};
use crate::ui::theme::{hsla, theme};
use crate::ui::tokens::{Size, Space};
use alacritty_terminal::grid::Scroll;
use gpui::{
    App, Bounds, Context, ElementInputHandler, Entity, FocusHandle, Focusable, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point,
    Render, ScrollEvent, SharedString, Subscription, Task, TextAlign, TextRun, UnderlineStyle, Window, actions, canvas, div, fill, point, prelude::*, px, size,
};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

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
    OpenFile { path: String, line: Option<u32> },
}

pub struct TerminalView {
    pub(super) session: Option<Rc<TermSession>>,
    pub(super) failed: Option<String>,
    pub(super) paint: Rc<RefCell<PaintState>>,
    pub(super) bounds: Rc<RefCell<Bounds<Pixels>>>,
    pub(super) focus: FocusHandle,
    pub(super) ime: ImeState,
    pub(super) scroll_rem: f32,
    pub(super) selecting: bool,
    pub(super) hover: Option<HoverLink>,
    pub(super) find: FindState,
    pub(super) find_input: Option<(Entity<TextInput>, Subscription)>,
    pub(super) pending: bool,
    pub(super) unowned: bool,
    pub(super) _wake: Option<Task<()>>,
}

impl gpui::EventEmitter<TermEvent> for TerminalView {}

impl TerminalView {
    pub fn shell(cwd: Option<PathBuf>, cx: &mut Context<Self>) -> TerminalView {
        TerminalView::spawn(cwd, None, cx)
    }

    pub fn spawn(cwd: Option<PathBuf>, program: Option<&str>, cx: &mut Context<Self>) -> TerminalView {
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
            hover: None,
            find: FindState::default(),
            find_input: None,
            pending: false,
            unowned: false,
            _wake: None,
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
        {
            let mut m = s.model();
            super::select::clear(&mut m);
            m.term_mut().scroll_display(Scroll::Bottom);
        }
        s.write(bytes);
        cx.notify();
    }

    fn on_scroll(&mut self, ev: &ScrollEvent, cx: &mut Context<Self>) {
        let Some(s) = self.session.clone() else { return };
        let ch = self.paint.borrow().cell_h;
        self.scroll_rem += f32::from(ev.delta.pixel_delta(ch).y) / f32::from(ch);
        let lines = self.scroll_rem.trunc() as i32;
        if lines == 0 {
            return;
        }
        self.scroll_rem -= lines as f32;
        if s.model().term().mode().contains(alacritty_terminal::term::TermMode::ALT_SCREEN) {
            return;
        }
        s.model().term_mut().scroll_display(Scroll::Delta(lines));
        cx.notify();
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

fn paint_preedit(window: &mut Window, cx: &mut App, st: &PaintState, origin: Point<Pixels>, text: &str) {
    if text.is_empty() {
        return;
    }
    let t = theme(cx).clone();
    let n = cells(text).max(1);
    window.paint_quad(fill(Bounds::new(origin, size(st.cell_w * f32::from(n), st.cell_h)), hsla(t.term.selection)));
    let color = hsla(t.term.fg);
    let run = TextRun {
        len: text.len(),
        font: fonts::mono(),
        color,
        background_color: None,
        underline: Some(UnderlineStyle { thickness: px(1.0), color: Some(color), wavy: false }),
        strikethrough: None,
    };
    let force = st.cell_w * f32::from(n) / (text.chars().count().max(1) as f32);
    let shaped = window.text_system().shape_line(SharedString::from(text.to_owned()), px(st.font), &[run], Some(force));
    let _ = shaped.paint(origin, st.cell_h, TextAlign::Left, None, window, cx);
}

impl Render for TerminalView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = theme(cx);
        let well = hsla(th.term.bg);
        let palette = th.term.clone();
        let font = fonts::term_size(cx);
        let focused = self.focus.is_focused(window);
        let root = div().id("terminal").key_context("Terminal").track_focus(&self.focus).relative().size_full().bg(well).px(Space::XL).py(Space::MD);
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
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| this.mouse_move(ev, cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, ev: &MouseUpEvent, _, cx| this.mouse_up(ev, cx)))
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
                        if !s.measured || s.font != font {
                            measure(window, &mut s, font);
                        }
                        s.focused = focused;
                        let (cols, rows) = grid_size(&s, bounds);
                        session.resize(cols, rows);
                        paint(&mut s, &session, &palette, Overlay { spans: &over_spans, link: &link }, bounds, window, cx);
                        *bounds_slot.borrow_mut() = bounds;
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
