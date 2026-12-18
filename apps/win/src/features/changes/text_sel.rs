use super::model::DiffBuild;
use super::sel_state::{Press, edge_hold, plan_press};
use super::view::ChangesView;
use crate::ui::kit::{self, DiffItem, DiffSel, TextPos};
use crate::ui::tokens::parts::CodeView;
use core_vm::diff::Side;
use gpui::{AnyElement, ClipboardItem, Context, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point, Window, canvas, div, prelude::*};
use std::time::Duration;

const AUTO_TICK: Duration = Duration::from_millis(60);

pub fn items_of(diff: &DiffBuild, side: Option<Side>) -> &[DiffItem] {
    match side {
        None => &diff.inline.items,
        Some(Side::Left) => &diff.split_items.0,
        Some(Side::Right) => &diff.split_items.1,
    }
}

impl ChangesView {
    pub fn text_selection(&self) -> Option<DiffSel> {
        self.tsel.sel
    }

    pub fn text_selection_side(&self) -> Option<Side> {
        self.tsel.side
    }

    pub fn set_text_selection(&mut self, sel: Option<DiffSel>, cx: &mut Context<Self>) {
        self.tsel.side = None;
        self.tsel.sel = sel;
        cx.notify();
    }

    pub fn set_split_selection(&mut self, side: Side, sel: Option<DiffSel>, cx: &mut Context<Self>) {
        self.tsel.side = Some(side);
        self.tsel.last = Some(side);
        self.tsel.sel = sel;
        cx.notify();
    }

    fn sel_items(&self) -> &[DiffItem] {
        match (self.split_active(), self.tsel.side) {
            (false, None) | (true, Some(_)) => items_of(&self.state.diff, self.tsel.side),
            _ => &[],
        }
    }

    pub fn has_text_selection(&self) -> bool {
        let items = self.sel_items();
        self.tsel.sel.is_some_and(|s| !s.is_empty() && kit::diff_selection_valid(items, &s))
    }

    pub fn text_selection_string(&self) -> Option<String> {
        let items = self.sel_items();
        let sel = self.tsel.sel.filter(|s| !s.is_empty() && kit::diff_selection_valid(items, s))?;
        let text = kit::diff_selection_text(items, &sel);
        (!text.is_empty()).then_some(text)
    }

    pub fn select_all_text(&mut self, cx: &mut Context<Self>) -> bool {
        let side = self.split_active().then(|| self.tsel.last_side());
        let diff = self.state.diff.clone();
        let Some(sel) = kit::diff_select_all(items_of(&diff, side)) else { return false };
        self.tsel.side = side;
        self.tsel.sel = Some(sel);
        cx.notify();
        true
    }

    pub fn copy_text_selection(&mut self, cx: &mut Context<Self>) -> Option<String> {
        let text = self.text_selection_string()?;
        cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
        Some(text)
    }

    pub fn clear_text_selection(&mut self, cx: &mut Context<Self>) {
        if self.tsel.sel.is_some() {
            self.tsel.reset();
            cx.notify();
        }
    }

    pub(super) fn diff_key(&mut self, ev: &KeyDownEvent, window: &Window, cx: &mut Context<Self>) -> bool {
        if !self.focus.is_focused(window) {
            return false;
        }
        let ks = &ev.keystroke;
        let secondary = if cfg!(target_os = "macos") { ks.modifiers.platform } else { ks.modifiers.control };
        let plain = secondary && !ks.modifiers.shift && !ks.modifiers.alt;
        match ks.key.as_str() {
            "c" if plain => self.copy_text_selection(cx).is_some(),
            "a" if plain => self.select_all_text(cx),
            "escape" if self.tsel.sel.is_some() && self.ctx.is_none() && self.menu.is_none() && self.state.confirm.is_none() => {
                self.clear_text_selection(cx);
                if self.state.sel.is_some() {
                    self.clear_selection(cx);
                }
                true
            }
            _ => false,
        }
    }

    fn text_hit(&self, side: Option<Side>, ix: usize, at: Point<Pixels>, window: &Window) -> Option<TextPos> {
        let DiffItem::Row(r) = items_of(&self.state.diff, side).get(ix)? else { return None };
        let x = match side {
            None => at.x - self.tsel.area.get().origin.x - self.code.offset_x() - kit::diff_text_left(self.state.can_revert_blocks()),
            Some(s) => at.x - self.tsel.pane(s).get().origin.x - kit::split_text_left(),
        };
        Some(TextPos { item: ix, col: kit::diff_col_at(window, &r.text, x) })
    }

    pub(super) fn text_down(&mut self, ix: usize, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.text_press(None, ix, ev, window, cx);
    }

    pub fn text_press(&mut self, side: Option<Side>, ix: usize, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.tsel.side != side {
            self.tsel.sel = None;
        }
        self.tsel.side = side;
        if side.is_some() {
            self.tsel.last = side;
        }
        self.tsel.claimed = true;
        window.focus(&self.focus, cx);
        let wrap = side.is_none() && self.wrap(cx);
        let hit = if wrap { Some(TextPos { item: ix, col: 0 }) } else { self.text_hit(side, ix, ev.position, window) };
        let Some(pos) = hit else { return };
        let diff = self.state.diff.clone();
        let items = items_of(&diff, side);
        let press = plan_press(self.tsel.has_text(), ev.modifiers.shift, ev.click_count, wrap);
        let sel = match press {
            Press::Grow => {
                let keep = self.tsel.sel.unwrap_or(DiffSel::caret(pos));
                if wrap { kit::diff_rows_sel(items, keep.anchor.item, ix) } else { DiffSel { head: pos, ..keep } }
            }
            Press::Line => kit::diff_select_line(items, ix),
            Press::Word => kit::diff_select_word(items, pos),
            Press::Caret => DiffSel::caret(pos),
        };
        self.tsel.handled = press == Press::Grow;
        if side.is_none() && ev.click_count >= 2 && !sel.is_empty() && self.comment_input.read(cx).text().is_empty() {
            self.clear_selection(cx);
        }
        self.tsel.sel = Some(sel);
        self.tsel.dragging = ev.click_count < 2;
        self.tsel.last_hit = None;
        self.tsel.press = Some(ev.position);
        self.tsel.moved = false;
        self.note_mouse(ev.position);
        if self.tsel.dragging {
            self.start_auto(cx);
        }
        cx.notify();
    }

    pub(super) fn text_move(&mut self, ix: usize, ev: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.text_drag(None, ix, ev, window, cx);
    }

    pub fn text_drag(&mut self, side: Option<Side>, ix: usize, ev: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.tsel.dragging {
            return;
        }
        if !ev.dragging() {
            self.finish_drag(cx);
            return;
        }
        self.note_mouse(ev.position);
        if self.tsel.side != side {
            return;
        }
        let key = (ix, f32::from(ev.position.x) as i32);
        if self.tsel.last_hit == Some(key) {
            return;
        }
        self.tsel.last_hit = Some(key);
        let Some(anchor) = self.tsel.sel.map(|s| s.anchor) else { return };
        let diff = self.state.diff.clone();
        let next = if side.is_none() && self.wrap(cx) {
            kit::diff_rows_sel(items_of(&diff, side), anchor.item, ix)
        } else {
            let Some(head) = self.text_hit(side, ix, ev.position, window) else { return };
            DiffSel { anchor, head }
        };
        if self.tsel.sel != Some(next) {
            self.tsel.sel = Some(next);
            cx.notify();
        }
    }

    pub(super) fn text_track(&mut self, ev: &MouseMoveEvent, cx: &mut Context<Self>) {
        if !self.tsel.dragging {
            return;
        }
        if ev.dragging() {
            self.note_mouse(ev.position);
        } else {
            self.finish_drag(cx);
        }
    }

    pub fn finish_drag(&mut self, cx: &mut Context<Self>) {
        self.tsel.stop_drag();
        if self.tsel.sel.is_some_and(|s| s.is_empty()) {
            self.tsel.sel = None;
            cx.notify();
        }
    }

    fn note_mouse(&mut self, pos: Point<Pixels>) {
        self.tsel.mouse = Some(pos);
        if self.tsel.press.is_some_and(|p| p != pos) {
            self.tsel.moved = true;
        }
        let area = self.tsel.region();
        self.tsel.hold = edge_hold(f32::from(pos.y), f32::from(area.origin.y), f32::from(area.size.height), self.tsel.moved);
    }

    fn text_blank(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.tsel.claimed) {
            return;
        }
        window.focus(&self.focus, cx);
        self.clear_text_selection(cx);
    }

    fn start_auto(&mut self, cx: &mut Context<Self>) {
        self.tsel.auto = Some(cx.spawn(async move |this, cx| {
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
        if !self.tsel.dragging {
            return false;
        }
        let (Some(mouse), Some(sel)) = (self.tsel.mouse, self.tsel.sel) else { return true };
        let area = self.tsel.region();
        if f32::from(area.size.height) <= 0.0 {
            return true;
        }
        let (top, bottom) = (f32::from(area.origin.y), f32::from(area.origin.y + area.size.height));
        let mut rows = kit::diff_edge_rows(f32::from(mouse.y), top, bottom, f32::from(CodeView::ROW));
        if rows == 0 {
            rows = self.tsel.hold;
        }
        if rows == 0 {
            return true;
        }
        let side = self.tsel.side;
        let diff = self.state.diff.clone();
        let items = items_of(&diff, side);
        let Some(head) = kit::diff_step_head(items, sel.head, rows) else { return true };
        let next = if side.is_none() && self.wrap(cx) { kit::diff_rows_sel(items, sel.anchor.item, head.item) } else { DiffSel { head, ..sel } };
        self.tsel.sel = Some(next);
        match side {
            None => self.code.reveal(head.item),
            Some(s) => self.split.reveal(s, head.item),
        }
        cx.notify();
        true
    }

    pub(super) fn text_stage(&self, body: AnyElement, cx: &mut Context<Self>) -> AnyElement {
        let slot = self.tsel.area.clone();
        let hook = canvas(|bounds, _, _| bounds, move |bounds, _, _, _| slot.set(bounds)).absolute().top_0().left_0().size_full();
        div()
            .id("chg-diff-stage")
            .relative()
            .size_full()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _: &MouseDownEvent, window, cx| this.text_blank(window, cx)))
            .child(body)
            .child(hook)
            .into_any_element()
    }
}
