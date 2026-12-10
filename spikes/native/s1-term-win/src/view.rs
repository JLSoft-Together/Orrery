use crate::keys::encode;
use crate::metrics::Metrics;
use crate::pane::{Geo, Pane, Up};
use crate::paint::{measure, grid_size, paint_pane, PaintState};
use crate::select::{abs_at, Selection};
use crate::util::lock;
use alacritty_terminal::grid::Scroll;
use alacritty_terminal::term::TermMode;
use gpui::{
    ClipboardItem, Context, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Render, ScrollDelta, ScrollEvent, Styled, Window, canvas, div, px,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Instant;

struct PaneUi {
    pane: Arc<Pane>,
    paint: Rc<RefCell<PaintState>>,
    dragging: bool,
    scroll_rem: f32,
}

pub struct TermView {
    focus: FocusHandle,
    panes: Vec<PaneUi>,
    active: usize,
    metrics: Arc<Metrics>,
}

impl TermView {
    pub fn new(panes: Vec<Arc<Pane>>, metrics: Arc<Metrics>, wake: Arc<tokio::sync::Notify>, window: &mut Window, cx: &mut Context<Self>) -> TermView {
        cx.spawn(async move |this, cx| {
            loop {
                wake.notified().await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        })
        .detach();
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let panes = panes
            .into_iter()
            .map(|pane| PaneUi { pane, paint: Rc::new(RefCell::new(PaintState::new())), dragging: false, scroll_rem: 0.0 })
            .collect();
        TermView { focus, panes, active: 0, metrics }
    }

    fn pane_at(&self, window: &Window, pos: gpui::Point<gpui::Pixels>) -> Option<usize> {
        let _ = window;
        self.panes.iter().position(|p| p.paint.borrow().bounds.contains(&pos))
    }

    fn cell(&self, i: usize, pos: gpui::Point<gpui::Pixels>) -> (u16, u16) {
        let st = self.panes[i].paint.borrow();
        let rel = pos - st.bounds.origin;
        let col = (f32::from(rel.x) / f32::from(st.cell_w)).floor().max(0.0) as u16;
        let row = (f32::from(rel.y) / f32::from(st.cell_h)).floor().max(0.0) as u16;
        let m = lock(&self.panes[i].pane.model);
        (row.min(m.rows().saturating_sub(1)), col.min(m.cols().saturating_sub(1)))
    }

    fn copy_selection(&mut self, i: usize, cx: &mut Context<Self>) -> bool {
        let Some(sel) = self.panes[i].paint.borrow().selection else { return false };
        let text = sel.text(&lock(&self.panes[i].pane.model));
        if text.is_empty() {
            return false;
        }
        *lock(&self.metrics.last_copy) = text.clone();
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        true
    }

    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let now = Instant::now();
        self.metrics.key_events.fetch_add(1, Ordering::Relaxed);
        if let Some(p) = *lock(&self.metrics.probe) {
            lock(&self.metrics.handler_ms).push((now - p.t0).as_secs_f32() * 1000.0);
        }
        let i = self.active;
        let ks = &ev.keystroke;
        let pane = self.panes[i].pane.clone();
        let mods = ks.modifiers;
        let alt_screen = lock(&pane.model).term().mode().contains(TermMode::ALT_SCREEN);
        if (mods.shift || !alt_screen) && (ks.key == "pageup" || ks.key == "pagedown") {
            let mut m = lock(&pane.model);
            m.term_mut().scroll_display(if ks.key == "pageup" { Scroll::PageUp } else { Scroll::PageDown });
            drop(m);
            cx.notify();
            return;
        }
        if mods.control && ks.key == "c" && (mods.shift || self.panes[i].paint.borrow().selection.is_some_and(|s| !s.is_empty())) {
            self.copy_selection(i, cx);
            self.panes[i].paint.borrow_mut().selection = None;
            cx.notify();
            return;
        }
        if mods.control && ks.key == "v" {
            if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                let bracketed = lock(&pane.model).term().mode().contains(TermMode::BRACKETED_PASTE);
                let mut bytes = Vec::new();
                if bracketed {
                    bytes.extend_from_slice(b"\x1b[200~");
                }
                bytes.extend_from_slice(text.as_bytes());
                if bracketed {
                    bytes.extend_from_slice(b"\x1b[201~");
                }
                pane.input(&bytes);
            }
            return;
        }
        let app_cursor = lock(&pane.model).term().mode().contains(TermMode::APP_CURSOR);
        if let Some(bytes) = encode(ks, app_cursor) {
            self.panes[i].paint.borrow_mut().selection = None;
            lock(&pane.model).term_mut().scroll_display(Scroll::Bottom);
            pane.input(&bytes);
            cx.notify();
        }
    }

    fn mouse_mode(&self, i: usize) -> bool {
        lock(&self.panes[i].pane.model).term().mode().intersects(TermMode::MOUSE_MODE)
    }

    fn report(&self, i: usize, button: u8, row: u16, col: u16, press: bool) {
        let tail = if press { 'M' } else { 'm' };
        self.panes[i].pane.input(format!("\x1b[<{button};{};{}{tail}", col + 1, row + 1).as_bytes());
    }

    fn on_down(&mut self, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.pane_at(window, ev.position) else { return };
        self.active = i;
        let (row, col) = self.cell(i, ev.position);
        if self.mouse_mode(i) && !ev.modifiers.shift {
            self.report(i, 0, row, col, true);
            return;
        }
        let m = lock(&self.panes[i].pane.model);
        let at = (abs_at(&m, row), col);
        let sel = Selection::start(at, ev.click_count, &m);
        drop(m);
        self.panes[i].paint.borrow_mut().selection = Some(sel);
        self.panes[i].dragging = true;
        cx.notify();
    }

    fn on_move(&mut self, ev: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.pane_at(window, ev.position) else { return };
        if ev.pressed_button != Some(MouseButton::Left) || !self.panes[i].dragging {
            return;
        }
        let (row, col) = self.cell(i, ev.position);
        let m = lock(&self.panes[i].pane.model);
        let at = (abs_at(&m, row), col);
        drop(m);
        if let Some(sel) = self.panes[i].paint.borrow_mut().selection.as_mut() {
            sel.head = at;
        }
        cx.notify();
    }

    fn on_up(&mut self, ev: &MouseUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.pane_at(window, ev.position) else { return };
        let (row, col) = self.cell(i, ev.position);
        if self.mouse_mode(i) && !ev.modifiers.shift && !self.panes[i].dragging {
            self.report(i, 0, row, col, false);
            return;
        }
        self.panes[i].dragging = false;
        if let Some(sel) = self.panes[i].paint.borrow().selection {
            *lock(&self.metrics.selection_text) = sel.text(&lock(&self.panes[i].pane.model));
        }
        cx.notify();
    }

    fn on_scroll(&mut self, ev: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.pane_at(window, ev.position) else { return };
        let ch = self.panes[i].paint.borrow().cell_h;
        let dy = match ev.delta {
            ScrollDelta::Pixels(p) => f32::from(p.y) / f32::from(ch),
            ScrollDelta::Lines(l) => l.y,
        };
        let ui = &mut self.panes[i];
        ui.scroll_rem += dy;
        let lines = ui.scroll_rem.trunc() as i32;
        if lines == 0 {
            return;
        }
        ui.scroll_rem -= lines as f32;
        let mut m = lock(&ui.pane.model);
        let mode = *m.term().mode();
        if mode.intersects(TermMode::MOUSE_MODE) && !ev.modifiers.shift {
            drop(m);
            let btn = if lines > 0 { 64 } else { 65 };
            let (row, col) = self.cell(i, ev.position);
            for _ in 0..lines.unsigned_abs() {
                self.report(i, btn, row, col, true);
            }
        } else if mode.contains(TermMode::ALT_SCREEN) && mode.contains(TermMode::ALTERNATE_SCROLL) {
            drop(m);
            let key: &[u8] = if lines > 0 { b"\x1b[A" } else { b"\x1b[B" };
            for _ in 0..lines.unsigned_abs() {
                ui.pane.input(key);
            }
        } else {
            m.term_mut().scroll_display(Scroll::Delta(lines));
            drop(m);
        }
        cx.notify();
    }
}

impl Render for TermView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let n = self.panes.len();
        let per_row = if n <= 1 { 1 } else if n <= 4 { 2 } else { 3 };
        let mut rows: Vec<gpui::Div> = Vec::new();
        for chunk_start in (0..n).step_by(per_row) {
            let mut row = div().flex().flex_1().min_h_0().w_full().gap_px();
            for i in chunk_start..(chunk_start + per_row).min(n) {
                let ui = &self.panes[i];
                let (pane, st, metrics) = (ui.pane.clone(), ui.paint.clone(), self.metrics.clone());
                let last = n - 1;
                let cell = div().flex_1().min_w_0().h_full().child(
                    canvas(
                        |bounds, _, _| bounds,
                        move |bounds, _, window, cx| {
                            if i == 0 {
                                metrics.frame_begin();
                            }
                            let mut s = st.borrow_mut();
                            if s.cell_w == px(8.0) && s.total_rows == 0 {
                                measure(window, &mut s);
                            }
                            let (cols, rows) = grid_size(&s, bounds);
                            if pane.resize_model(cols, rows) {
                                pane.send(Up::Resize(cols, rows));
                            }
                            s.active = true;
                            paint_pane(&mut s, &pane.model, bounds, window, cx);
                            *lock(&pane.geo) = Geo { x: f32::from(bounds.origin.x), y: f32::from(bounds.origin.y), w: f32::from(bounds.size.width), h: f32::from(bounds.size.height), cell_w: f32::from(s.cell_w), cell_h: f32::from(s.cell_h), scale: window.scale_factor() };
                            if i == last {
                                metrics.frame_end(pane.feed_seq.load(Ordering::Acquire));
                                if metrics.continuous.load(Ordering::Relaxed) {
                                    window.request_animation_frame();
                                }
                            }
                        },
                    )
                    .size_full(),
                );
                row = row.child(cell);
            }
            rows.push(row);
        }
        let mut root = div()
            .id("s1-root")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, ev: &MouseDownEvent, w, cx| this.on_down(ev, w, cx)))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, w, cx| this.on_move(ev, w, cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, ev: &MouseUpEvent, w, cx| this.on_up(ev, w, cx)))
            .on_scroll(cx.listener(|this, ev: &ScrollEvent, w, cx| this.on_scroll(ev, w, cx)))
            .size_full()
            .flex()
            .flex_col()
            .gap_px();
        for r in rows {
            root = root.child(r);
        }
        root
    }
}

