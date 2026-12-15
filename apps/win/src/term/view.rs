use super::ime::{ImeState, cells};
use super::keys::encode;
use super::paint::{PaintState, grid_size, measure, paint};
use super::session::TermSession;
use crate::ui::fonts;
use crate::ui::theme::{hsla, theme};
use alacritty_terminal::grid::Scroll;
use alacritty_terminal::term::TermMode;
use gpui::{
    App, Bounds, Context, ElementInputHandler, EntityInputHandler, FocusHandle, Focusable, InteractiveElement, IntoElement, KeyDownEvent, MouseButton, ParentElement, Pixels,
    Point, Render, ScrollEvent, SharedString, Styled, Task, TextAlign, TextRun, UTF16Selection, UnderlineStyle, Window, canvas, div, fill, point, px, size,
};
use std::cell::RefCell;
use std::ops::Range;
use std::path::PathBuf;
use std::rc::Rc;

pub struct TerminalView {
    session: Option<Rc<TermSession>>,
    failed: Option<String>,
    paint: Rc<RefCell<PaintState>>,
    bounds: Rc<RefCell<Bounds<Pixels>>>,
    focus: FocusHandle,
    ime: ImeState,
    scroll_rem: f32,
    _wake: Option<Task<()>>,
}

impl TerminalView {
    pub fn shell(cwd: Option<PathBuf>, cx: &mut Context<Self>) -> TerminalView {
        let (tx, rx) = async_channel::bounded::<()>(1);
        let mut view = TerminalView::blank(cx);
        match TermSession::shell(80, 24, cwd, tx) {
            Ok(s) => {
                view.session = Some(Rc::new(s));
                view._wake = Some(cx.spawn(async move |this, cx| {
                    while rx.recv().await.is_ok() {
                        let alive = this.update(cx, |v, cx| {
                            if let Some(s) = &v.session {
                                s.answer_queries();
                            }
                            cx.notify();
                        });
                        if alive.is_err() {
                            break;
                        }
                    }
                }));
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

    fn blank(cx: &mut Context<Self>) -> TerminalView {
        TerminalView {
            session: None,
            failed: None,
            paint: Rc::new(RefCell::new(PaintState::default())),
            bounds: Rc::new(RefCell::new(Bounds::default())),
            focus: cx.focus_handle(),
            ime: ImeState::default(),
            scroll_rem: 0.0,
            _wake: None,
        }
    }

    pub fn failed(&self) -> Option<&str> {
        self.failed.as_deref()
    }

    pub fn exited(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.has_pty() && !s.is_live())
    }

    fn send(&mut self, bytes: &[u8], cx: &mut Context<Self>) {
        let Some(s) = &self.session else { return };
        if bytes.is_empty() || !s.is_live() {
            return;
        }
        s.model().term_mut().scroll_display(Scroll::Bottom);
        s.write(bytes);
        cx.notify();
    }

    fn commit_preedit(&mut self, cx: &mut Context<Self>) {
        let bytes = self.ime.unmark();
        self.send(&bytes, cx);
    }

    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let ks = &ev.keystroke;
        if ev.prefer_character_input && ks.key_char.is_some() && !ks.modifiers.control {
            return;
        }
        let Some(s) = self.session.clone() else { return };
        let mode = *s.model().term().mode();
        if !mode.contains(TermMode::ALT_SCREEN) && (ks.key == "pageup" || ks.key == "pagedown") && ks.modifiers.shift {
            s.model().term_mut().scroll_display(if ks.key == "pageup" { Scroll::PageUp } else { Scroll::PageDown });
            cx.notify();
            return;
        }
        if let Some(bytes) = encode(ks, mode.contains(TermMode::APP_CURSOR)) {
            self.commit_preedit(cx);
            self.send(&bytes, cx);
            cx.stop_propagation();
        }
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
        if s.model().term().mode().contains(TermMode::ALT_SCREEN) {
            return;
        }
        s.model().term_mut().scroll_display(Scroll::Delta(lines));
        cx.notify();
    }

    fn cursor_cell(&self) -> (u16, u16) {
        let Some(s) = &self.session else { return (0, 0) };
        let cur = s.model().term().grid().cursor.point;
        (cur.line.0.max(0) as u16, cur.column.0 as u16)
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
    let shaped = window.text_system().shape_line(SharedString::from(text.to_owned()), px(fonts::TERM_SIZE), &[run], Some(force));
    let _ = shaped.paint(origin, st.cell_h, TextAlign::Left, None, window, cx);
}

impl Render for TerminalView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        let well = hsla(t.term.bg);
        let palette = t.term.clone();
        let focused = self.focus.is_focused(window);
        let root = div().id("terminal").key_context("Terminal").track_focus(&self.focus).size_full().bg(well).px(px(12.0)).py(px(8.0));
        let Some(session) = self.session.clone() else { return root };
        let (st, bounds_slot, focus, entity) = (self.paint.clone(), self.bounds.clone(), self.focus.clone(), cx.entity());
        let marked = self.ime.marked().to_owned();
        let cursor = self.cursor_cell();
        root.on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_scroll(cx.listener(|this, ev: &ScrollEvent, _, cx| this.on_scroll(ev, cx)))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| window.focus(&this.focus, cx)))
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, cx| {
                        let mut s = st.borrow_mut();
                        if !s.measured {
                            measure(window, &mut s);
                        }
                        s.focused = focused;
                        let (cols, rows) = grid_size(&s, bounds);
                        session.resize(cols, rows);
                        paint(&mut s, &session, &palette, bounds, window, cx);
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
    }
}

impl EntityInputHandler for TerminalView {
    fn text_for_range(&mut self, range: Range<usize>, adjusted: &mut Option<Range<usize>>, _: &mut Window, _: &mut Context<Self>) -> Option<String> {
        let (text, got) = self.ime.text_for_range(range)?;
        *adjusted = Some(got);
        Some(text)
    }

    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        let c = self.ime.caret();
        Some(UTF16Selection { range: c..c, reversed: false })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.ime.marked_range()
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.commit_preedit(cx);
    }

    fn replace_text_in_range(&mut self, _: Option<Range<usize>>, text: &str, _: &mut Window, cx: &mut Context<Self>) {
        let bytes = self.ime.insert(text);
        self.send(&bytes, cx);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(&mut self, _: Option<Range<usize>>, text: &str, sel: Option<Range<usize>>, _: &mut Window, cx: &mut Context<Self>) {
        self.ime.set_marked(text, sel);
        cx.notify();
    }

    fn bounds_for_range(&mut self, range: Range<usize>, _: Bounds<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<Bounds<Pixels>> {
        let (row, col) = self.cursor_cell();
        let st = self.paint.borrow();
        let (from, to) = (self.ime.cells_before(range.start), self.ime.cells_before(range.end));
        let origin = self.bounds.borrow().origin + point(st.cell_w * f32::from(col + from), st.cell_h * f32::from(row));
        Some(Bounds::new(origin, size(st.cell_w * f32::from(to.saturating_sub(from).max(1)), st.cell_h)))
    }

    fn character_index_for_point(&mut self, _: Point<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(0)
    }
}
