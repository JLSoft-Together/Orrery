use crate::ime::ImeState;
use crate::ime_replay::{Fixture, Opts};
use crate::keys::encode;
use crate::metrics::{Csv, Metrics};
use crate::pane::{Geo, Pane, Up};
use crate::paint::{measure, grid_size, paint_pane, PaintState};
use crate::select::{abs_at, Selection};
use crate::util::lock;
use alacritty_terminal::grid::Scroll;
use alacritty_terminal::term::TermMode;
use gpui::{
    ClipboardItem, Context, ElementInputHandler, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Render, ScrollDelta, ScrollEvent, Styled, Subscription, Window, canvas, div, px,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Instant;

pub(crate) struct PaneUi {
    pub(crate) pane: Arc<Pane>,
    pub(crate) paint: Rc<RefCell<PaintState>>,
    dragging: bool,
    scroll_rem: f32,
}

pub struct TermView {
    pub(crate) focus: FocusHandle,
    pub(crate) panes: Vec<PaneUi>,
    pub(crate) active: usize,
    pub(crate) ime: Rc<RefCell<ImeState>>,
    _subs: Vec<Subscription>,
    metrics: Arc<Metrics>,
}

impl TermView {
    pub fn new(panes: Vec<Arc<Pane>>, metrics: Arc<Metrics>, wake: Arc<tokio::sync::Notify>, replay: Option<(Vec<Fixture>, Arc<Csv>, Opts)>, window: &mut Window, cx: &mut Context<Self>) -> TermView {
        let watched = panes.clone();
        let eager = std::env::var_os("S1_NO_EAGER").is_none();
        let own_hwnd = {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            match window.window_handle().map(|h| h.as_raw()) {
                Ok(RawWindowHandle::Win32(h)) => Some(crate::win::Hwnd(h.hwnd.get() as windows_sys::Win32::Foundation::HWND)),
                _ => None,
            }
        };
        cx.spawn(async move |this, cx| {
            let mut hwnd = own_hwnd;
            loop {
                wake.notified().await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
                if eager && watched.iter().any(|p| p.take_typed()) {
                    hwnd = hwnd.or_else(|| crate::win::find_hwnd(std::process::id()).map(crate::win::Hwnd));
                    if let Some(h) = hwnd {
                        h.redraw_now();
                    }
                }
            }
        })
        .detach();
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        if crate::ime_rec::enabled() {
            panes.iter().for_each(|p| *lock(&p.tap) = Some(Vec::new()));
        }
        let first = panes.first().cloned();
        let panes = panes
            .into_iter()
            .map(|pane| PaneUi { pane, paint: Rc::new(RefCell::new(PaintState::new())), dragging: false, scroll_rem: 0.0 })
            .collect();
        let blur = cx.on_blur(&focus, window, |this, _, cx| this.commit_preedit(cx));
        let inactive = cx.observe_window_activation(window, |this, window, cx| {
            if !window.is_window_active() {
                this.commit_preedit(cx);
            }
        });
        if let (Some((fixtures, csv, opts)), Some(pane)) = (replay, first) {
            cx.spawn_in(window, async move |this, cx| crate::ime_replay::drive(this, cx, pane, fixtures, csv, opts).await).detach();
        }
        TermView { focus, panes, active: 0, ime: Rc::new(RefCell::new(ImeState::default())), _subs: vec![blur, inactive], metrics }
    }

    pub(crate) fn paste_text(&mut self, text: &str) {
        let pane = self.panes[self.active].pane.clone();
        let bracketed = pane.ui_model().term().mode().contains(TermMode::BRACKETED_PASTE);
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

    fn pane_at(&self, window: &Window, pos: gpui::Point<gpui::Pixels>) -> Option<usize> {
        let _ = window;
        self.panes.iter().position(|p| p.paint.borrow().bounds.contains(&pos))
    }

    fn cell(&self, i: usize, pos: gpui::Point<gpui::Pixels>) -> (u16, u16) {
        let st = self.panes[i].paint.borrow();
        let rel = pos - st.bounds.origin;
        let col = (f32::from(rel.x) / f32::from(st.cell_w)).floor().max(0.0) as u16;
        let row = (f32::from(rel.y) / f32::from(st.cell_h)).floor().max(0.0) as u16;
        let m = self.panes[i].pane.ui_model();
        (row.min(m.rows().saturating_sub(1)), col.min(m.cols().saturating_sub(1)))
    }

    fn copy_selection(&mut self, i: usize, cx: &mut Context<Self>) -> bool {
        let Some(sel) = self.panes[i].paint.borrow().selection else { return false };
        let text = sel.text(&self.panes[i].pane.ui_model());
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
        if let Some(t0) = lock(&self.metrics.key_t0).take() {
            lock(&self.metrics.handler_ms).push((now - t0).as_secs_f32() * 1000.0);
        }
        let ks = &ev.keystroke;
        if ev.prefer_character_input && ks.key_char.is_some() {
            return;
        }
        let i = self.active;
        let pane = self.panes[i].pane.clone();
        let mods = ks.modifiers;
        let alt_screen = pane.ui_model().term().mode().contains(TermMode::ALT_SCREEN);
        if (mods.shift || !alt_screen) && (ks.key == "pageup" || ks.key == "pagedown") {
            let mut m = pane.ui_model();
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
                self.commit_preedit(cx);
                self.paste_text(&text);
            }
            return;
        }
        let app_cursor = pane.ui_model().term().mode().contains(TermMode::APP_CURSOR);
        if let Some(bytes) = encode(ks, app_cursor) {
            self.commit_preedit(cx);
            self.panes[i].paint.borrow_mut().selection = None;
            pane.ui_model().term_mut().scroll_display(Scroll::Bottom);
            pane.input(&bytes);
            crate::ime_rec::key(&pane, &ks.key);
            cx.notify();
        }
    }

    fn mouse_mode(&self, i: usize) -> bool {
        self.panes[i].pane.ui_model().term().mode().intersects(TermMode::MOUSE_MODE)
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
        let m = self.panes[i].pane.ui_model();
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
        let m = self.panes[i].pane.ui_model();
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
            *lock(&self.metrics.selection_text) = sel.text(&self.panes[i].pane.ui_model());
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
        let mut m = ui.pane.ui_model();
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
        self.metrics.render_mark();
        let n = self.panes.len();
        let active = self.active;
        let per_row = if n <= 1 { 1 } else if n <= 4 { 2 } else { 3 };
        let mut rows: Vec<gpui::Div> = Vec::new();
        for chunk_start in (0..n).step_by(per_row) {
            let mut row = div().flex().flex_1().min_h_0().w_full().gap_px();
            for i in chunk_start..(chunk_start + per_row).min(n) {
                let ui = &self.panes[i];
                let (pane, st, metrics) = (ui.pane.clone(), ui.paint.clone(), self.metrics.clone());
                let (entity, focus, ime) = (cx.entity(), self.focus.clone(), self.ime.clone());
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
                            let (wait_ns, shaped) = paint_pane(&mut s, &pane, bounds, window, cx);
                            metrics.pane_painted(wait_ns, shaped);
                            if i == active {
                                window.handle_input(&focus, ElementInputHandler::new(bounds, entity.clone()), cx);
                                let t = Instant::now();
                                let cur = crate::ime_view::cursor_cell(&pane);
                                metrics.pane_painted(t.elapsed().as_nanos() as u64, 0);
                                crate::ime_view::paint_preedit(window, cx, &s, &ime.borrow(), cur);
                            }
                            *lock(&pane.geo) = Geo { x: f32::from(bounds.origin.x), y: f32::from(bounds.origin.y), w: f32::from(bounds.size.width), h: f32::from(bounds.size.height), cell_w: f32::from(s.cell_w), cell_h: f32::from(s.cell_h), scale: window.scale_factor() };
                            if i == last {
                                metrics.frame_end(pane.feed_seq.load(Ordering::Acquire), window.is_window_active());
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

