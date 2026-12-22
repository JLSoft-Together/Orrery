use super::md_rows::selection_text;
use super::view::{FilesView, Viewer};
use crate::ui::kit::{self, DiffItem, DiffSel, Press, TextPos};
use gpui::{AnyElement, App, Bounds, ClipboardItem, Context, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point, Task, Window, canvas, div, prelude::*};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

const AUTO_TICK: Duration = Duration::from_millis(60);

#[derive(Default)]
pub(super) struct FileSel {
    pub sel: Option<DiffSel>,
    pub caret: Option<TextPos>,
    pub dragging: bool,
    pub claimed: bool,
    pub hold: i32,
    pub moved: bool,
    pub press: Option<Point<Pixels>>,
    pub mouse: Option<Point<Pixels>>,
    pub last_hit: Option<(usize, i32)>,
    pub auto: Option<Task<()>>,
    pub area: Rc<Cell<Bounds<Pixels>>>,
}

impl FileSel {
    pub fn has_text(&self) -> bool {
        self.sel.is_some_and(|s| !s.is_empty())
    }

    pub fn stop_drag(&mut self) {
        self.dragging = false;
        self.hold = 0;
        self.moved = false;
        self.press = None;
        self.mouse = None;
        self.last_hit = None;
        self.auto = None;
    }

    pub fn reset(&mut self) {
        self.sel = None;
        self.caret = None;
        self.claimed = false;
        self.stop_drag();
    }
}

impl FilesView {
    fn selectable(&self) -> bool {
        self.viewer == Viewer::Text && !self.doc.tree_on()
    }

    pub(super) fn sel_items(&self) -> &[DiffItem] {
        match self.doc.md.as_ref().filter(|_| self.doc.md_on()) {
            Some(d) => &d.items,
            None => &self.items,
        }
    }

    pub fn text_selection(&self) -> Option<DiffSel> {
        self.fsel.sel
    }

    pub fn has_text_selection(&self) -> bool {
        kit::sel_valid_in(self.sel_items(), self.fsel.sel).is_some()
    }

    pub fn text_selection_string(&self) -> Option<String> {
        let sel = kit::sel_valid_in(self.sel_items(), self.fsel.sel)?;
        let text = match self.doc.md.as_ref().filter(|_| self.doc.md_on()) {
            Some(d) => selection_text(d, &sel),
            None => kit::diff_selection_text(&self.items, &sel),
        };
        (!text.is_empty()).then_some(text)
    }

    pub fn select_all_text(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(sel) = kit::diff_select_all(self.sel_items()) else { return false };
        self.fsel.sel = Some(sel);
        cx.notify();
        true
    }

    pub fn copy_text_selection(&mut self, cx: &mut Context<Self>) -> Option<String> {
        let text = self.text_selection_string()?;
        cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
        Some(text)
    }

    pub fn clear_text_selection(&mut self, cx: &mut Context<Self>) {
        if self.fsel.sel.is_some() {
            self.fsel.reset();
            cx.notify();
        }
    }

    pub fn items_addr(&self) -> usize {
        std::sync::Arc::as_ptr(&self.items) as usize
    }

    pub fn code_bounds(&self) -> Bounds<Pixels> {
        self.fsel.area.get()
    }

    pub(super) fn code_key(&mut self, ev: &KeyDownEvent, window: &Window, cx: &mut Context<Self>) -> bool {
        if !self.focus.is_focused(window) || !self.selectable() {
            return false;
        }
        let ks = &ev.keystroke;
        let secondary = if cfg!(target_os = "macos") { ks.modifiers.platform } else { ks.modifiers.control };
        let plain = secondary && !ks.modifiers.shift && !ks.modifiers.alt;
        match ks.key.as_str() {
            "c" if plain => self.copy_text_selection(cx).is_some(),
            "a" if plain => self.select_all_text(cx),
            "escape" if self.fsel.sel.is_some() => {
                self.clear_text_selection(cx);
                true
            }
            _ => false,
        }
    }

    fn row_select(&self, cx: &App) -> bool {
        !self.doc.md_on() && self.wrap(cx)
    }

    fn text_hit(&self, ix: usize, at: Point<Pixels>, window: &Window) -> Option<TextPos> {
        if self.doc.md_on() {
            return self.md_hit(ix, at);
        }
        let DiffItem::Row(r) = self.items.get(ix)? else { return None };
        let end = kit::shown_end(&r.text);
        let x = at.x - self.fsel.area.get().origin.x - self.code.offset_x() - kit::code_text_left_for(self.lines.len()) - self.hist.blame_offset() - kit::mark_slot(&self.problems.lines);
        let col = kit::diff_col_at(window, &r.text[..end], x);
        Some(TextPos { item: ix, col: kit::clamp_pos_to_line(col, end, r.text.len()) })
    }

    pub(super) fn text_press(&mut self, ix: usize, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.fsel.claimed = true;
        window.focus(&self.focus, cx);
        let wrap = self.row_select(cx);
        let hit = if wrap { Some(TextPos { item: ix, col: 0 }) } else { self.text_hit(ix, ev.position, window) };
        let Some(pos) = hit else { return };
        let items = self.sel_items();
        let press = kit::plan_press(self.fsel.has_text(), ev.modifiers.shift, ev.click_count, wrap);
        let sel = match press {
            Press::Grow => {
                let keep = self.fsel.sel.unwrap_or(DiffSel::caret(pos));
                if wrap { kit::diff_rows_sel(items, keep.anchor.item, ix) } else { DiffSel { head: pos, ..keep } }
            }
            Press::Line => kit::diff_select_line(items, ix),
            Press::Word => kit::diff_select_word(items, pos),
            Press::Caret => DiffSel::caret(pos),
        };
        self.fsel.sel = Some(sel);
        self.fsel.caret = (!wrap && !self.doc.md_on()).then_some(pos);
        self.fsel.dragging = ev.click_count < 2;
        self.fsel.last_hit = None;
        self.fsel.press = Some(ev.position);
        self.fsel.moved = false;
        self.note_mouse(ev.position);
        if self.fsel.dragging {
            self.start_auto(cx);
        }
        cx.notify();
    }

    pub(super) fn text_drag(&mut self, ix: usize, ev: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.fsel.dragging {
            return;
        }
        if !ev.dragging() {
            self.finish_drag(cx);
            return;
        }
        self.note_mouse(ev.position);
        let key = (ix, f32::from(ev.position.x) as i32);
        if self.fsel.last_hit == Some(key) {
            return;
        }
        self.fsel.last_hit = Some(key);
        let Some(anchor) = self.fsel.sel.map(|s| s.anchor) else { return };
        let next = if self.row_select(cx) {
            kit::diff_rows_sel(self.sel_items(), anchor.item, ix)
        } else {
            let Some(head) = self.text_hit(ix, ev.position, window) else { return };
            DiffSel { anchor, head }
        };
        if self.fsel.sel != Some(next) {
            self.fsel.sel = Some(next);
            cx.notify();
        }
    }

    pub(super) fn text_track(&mut self, ev: &MouseMoveEvent, cx: &mut Context<Self>) {
        if !self.fsel.dragging {
            return;
        }
        if ev.dragging() {
            self.note_mouse(ev.position);
        } else {
            self.finish_drag(cx);
        }
    }

    pub(super) fn finish_drag(&mut self, cx: &mut Context<Self>) {
        self.fsel.stop_drag();
        if self.fsel.sel.is_some_and(|s| s.is_empty()) {
            self.fsel.sel = None;
            cx.notify();
        }
    }

    fn note_mouse(&mut self, pos: Point<Pixels>) {
        self.fsel.mouse = Some(pos);
        if self.fsel.press.is_some_and(|p| p != pos) {
            self.fsel.moved = true;
        }
        let area = self.fsel.area.get();
        self.fsel.hold = kit::edge_hold(f32::from(pos.y), f32::from(area.origin.y), f32::from(area.size.height), self.fsel.moved);
    }

    fn text_blank(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.fsel.claimed) {
            return;
        }
        window.focus(&self.focus, cx);
        self.clear_text_selection(cx);
    }

    fn start_auto(&mut self, cx: &mut Context<Self>) {
        self.fsel.auto = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(AUTO_TICK).await;
                match this.update(cx, |v, cx| v.auto_tick(cx)) {
                    Ok(true) => {}
                    _ => break,
                }
            }
        }));
    }

    fn auto_tick(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.fsel.dragging {
            return false;
        }
        let (Some(mouse), Some(sel)) = (self.fsel.mouse, self.fsel.sel) else { return true };
        let area = self.fsel.area.get();
        if f32::from(area.size.height) <= 0.0 {
            return true;
        }
        let (top, bottom) = (f32::from(area.origin.y), f32::from(area.origin.y + area.size.height));
        let mut rows = kit::diff_edge_rows(f32::from(mouse.y), top, bottom, self.code.row());
        if rows == 0 {
            rows = self.fsel.hold;
        }
        if rows == 0 {
            return true;
        }
        let Some(head) = kit::diff_step_head(self.sel_items(), sel.head, rows) else { return true };
        let next = if self.row_select(cx) { kit::diff_rows_sel(self.sel_items(), sel.anchor.item, head.item) } else { DiffSel { head, ..sel } };
        self.fsel.sel = Some(next);
        match self.doc.md_on() {
            true => self.doc.md_list.scroll_to_reveal_item(head.item),
            false => self.code.reveal(head.item),
        }
        cx.notify();
        true
    }

    pub(super) fn code_stage(&self, body: AnyElement, cx: &mut Context<Self>) -> AnyElement {
        let slot = self.fsel.area.clone();
        let hook = canvas(|bounds, _, _| bounds, move |bounds, _, _, _| slot.set(bounds)).absolute().top_0().left_0().size_full();
        div()
            .id("files-code-stage")
            .relative()
            .size_full()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _: &MouseDownEvent, window, cx| this.text_blank(window, cx)))
            .child(body)
            .child(hook)
            .into_any_element()
    }
}
