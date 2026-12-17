use super::view::ChangesView;
use crate::ui::kit::{self, DiffItem, DiffSel, TextPos};
use crate::ui::tokens::Size;
use gpui::{AnyElement, Bounds, ClipboardItem, Context, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point, Task, Window, canvas, div, prelude::*};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

const AUTO_TICK: Duration = Duration::from_millis(60);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Grow,
    Line,
    Word,
    Caret,
}

pub fn plan_press(has_text: bool, shift: bool, clicks: usize, wrap: bool) -> Press {
    if shift && has_text {
        Press::Grow
    } else if clicks >= 3 || (wrap && clicks == 2) {
        Press::Line
    } else if clicks == 2 {
        Press::Word
    } else {
        Press::Caret
    }
}

pub const EDGE_BAND: f32 = 3.0;

pub fn edge_hold(y: f32, top: f32, height: f32, moved: bool) -> i32 {
    if !moved || height <= 0.0 {
        0
    } else if y < top + EDGE_BAND {
        -1
    } else if y > top + height - EDGE_BAND {
        1
    } else {
        0
    }
}

#[derive(Default)]
pub struct TextSel {
    pub(super) sel: Option<DiffSel>,
    dragging: bool,
    claimed: bool,
    handled: bool,
    hold: i32,
    moved: bool,
    press: Option<Point<Pixels>>,
    mouse: Option<Point<Pixels>>,
    last_hit: Option<(usize, i32)>,
    auto: Option<Task<()>>,
    area: Rc<Cell<Bounds<Pixels>>>,
}

impl TextSel {
    pub fn has_text(&self) -> bool {
        self.sel.is_some_and(|s| !s.is_empty())
    }

    pub fn take_handled(&mut self) -> bool {
        std::mem::take(&mut self.handled)
    }

    pub fn is_dragging(&self) -> bool {
        self.dragging
    }

    pub fn reset_swallowing(&mut self) {
        let was_dragging = self.dragging;
        self.reset();
        self.handled = was_dragging;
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
        self.claimed = false;
        self.handled = false;
        self.stop_drag();
    }
}

impl ChangesView {
    pub fn text_selection(&self) -> Option<DiffSel> {
        self.tsel.sel
    }

    pub fn set_text_selection(&mut self, sel: Option<DiffSel>, cx: &mut Context<Self>) {
        self.tsel.sel = sel;
        cx.notify();
    }

    pub fn has_text_selection(&self) -> bool {
        let items = &self.state.diff.inline.items;
        self.tsel.sel.is_some_and(|s| !s.is_empty() && kit::diff_selection_valid(items, &s))
    }

    pub fn text_selection_string(&self) -> Option<String> {
        let items = &self.state.diff.inline.items;
        let sel = self.tsel.sel.filter(|s| !s.is_empty() && kit::diff_selection_valid(items, s))?;
        let text = kit::diff_selection_text(items, &sel);
        (!text.is_empty()).then_some(text)
    }

    pub fn select_all_text(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(sel) = kit::diff_select_all(&self.state.diff.inline.items) else { return false };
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

    fn text_hit(&self, ix: usize, at: Point<Pixels>, window: &Window) -> Option<TextPos> {
        let DiffItem::Row(r) = self.state.diff.inline.items.get(ix)? else { return None };
        let x = at.x - self.tsel.area.get().origin.x - self.code.offset_x() - kit::diff_text_left(self.state.can_revert_blocks());
        Some(TextPos { item: ix, col: kit::diff_col_at(window, &r.text, x) })
    }

    pub(super) fn text_down(&mut self, ix: usize, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.tsel.claimed = true;
        window.focus(&self.focus, cx);
        let wrap = self.wrap(cx);
        let hit = if wrap { Some(TextPos { item: ix, col: 0 }) } else { self.text_hit(ix, ev.position, window) };
        let Some(pos) = hit else { return };
        let diff = self.state.diff.clone();
        let items = &diff.inline.items;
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
        if ev.click_count >= 2 && !sel.is_empty() && self.comment_input.read(cx).text().is_empty() {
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
        if !self.tsel.dragging {
            return;
        }
        if !ev.dragging() {
            self.finish_drag(cx);
            return;
        }
        self.note_mouse(ev.position);
        let key = (ix, f32::from(ev.position.x) as i32);
        if self.tsel.last_hit == Some(key) {
            return;
        }
        self.tsel.last_hit = Some(key);
        let Some(anchor) = self.tsel.sel.map(|s| s.anchor) else { return };
        let diff = self.state.diff.clone();
        let next = if self.wrap(cx) {
            kit::diff_rows_sel(&diff.inline.items, anchor.item, ix)
        } else {
            let Some(head) = self.text_hit(ix, ev.position, window) else { return };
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

    pub(super) fn finish_drag(&mut self, cx: &mut Context<Self>) {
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
        let area = self.tsel.area.get();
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
        let area = self.tsel.area.get();
        if f32::from(area.size.height) <= 0.0 {
            return true;
        }
        let (top, bottom) = (f32::from(area.origin.y), f32::from(area.origin.y + area.size.height));
        let mut rows = kit::diff_edge_rows(f32::from(mouse.y), top, bottom, f32::from(Size::CODE_ROW));
        if rows == 0 {
            rows = self.tsel.hold;
        }
        if rows == 0 {
            return true;
        }
        let diff = self.state.diff.clone();
        let items = &diff.inline.items;
        let Some(head) = kit::diff_step_head(items, sel.head, rows) else { return true };
        let next = if self.wrap(cx) { kit::diff_rows_sel(items, sel.anchor.item, head.item) } else { DiffSel { head, ..sel } };
        self.tsel.sel = Some(next);
        self.code.reveal(head.item);
        cx.notify();
        true
    }

    pub(super) fn text_stage(&self, body: AnyElement, cx: &mut Context<Self>) -> AnyElement {
        let slot = self.tsel.area.clone();
        let hook = canvas(|bounds, _, _| bounds, move |bounds, _, _, _| slot.set(bounds)).absolute().size_full();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn press_plan_covers_shift_with_and_without_text_selection() {
        assert_eq!(plan_press(true, true, 1, false), Press::Grow);
        assert_eq!(plan_press(true, true, 1, true), Press::Grow);
        assert_eq!(plan_press(false, true, 1, false), Press::Caret);
        assert_eq!(plan_press(false, false, 1, false), Press::Caret);
        assert_eq!(plan_press(false, false, 2, false), Press::Word);
        assert_eq!(plan_press(false, false, 2, true), Press::Line);
        assert_eq!(plan_press(false, false, 3, false), Press::Line);
        assert_eq!(plan_press(true, false, 2, false), Press::Word);
    }

    #[test]
    fn reset_swallowing_only_arms_the_click_filter_mid_drag() {
        let mut idle = TextSel { sel: Some(DiffSel::caret(TextPos { item: 0, col: 1 })), ..TextSel::default() };
        idle.reset_swallowing();
        assert!(idle.sel.is_none() && !idle.take_handled());
        let mut drag = TextSel { sel: Some(DiffSel::caret(TextPos { item: 0, col: 1 })), dragging: true, ..TextSel::default() };
        drag.reset_swallowing();
        assert!(drag.sel.is_none() && !drag.is_dragging() && drag.take_handled());
        assert!(!drag.take_handled());
    }

    #[test]
    fn edge_hold_needs_real_movement_and_a_thin_band() {
        assert_eq!(edge_hold(101.0, 100.0, 400.0, false), 0);
        assert_eq!(edge_hold(499.0, 100.0, 400.0, false), 0);
        assert_eq!(edge_hold(110.0, 100.0, 400.0, true), 0);
        assert_eq!(edge_hold(490.0, 100.0, 400.0, true), 0);
        assert_eq!(edge_hold(50.0, 100.0, 400.0, true), -1);
        assert_eq!(edge_hold(101.0, 100.0, 400.0, true), -1);
        assert_eq!(edge_hold(520.0, 100.0, 400.0, true), 1);
        assert_eq!(edge_hold(300.0, 100.0, 0.0, true), 0);
    }

    #[test]
    fn handled_flag_is_consumed_once_and_cleared_on_reset() {
        let mut t = TextSel { handled: true, hold: 1, ..TextSel::default() };
        assert!(t.take_handled());
        assert!(!t.take_handled());
        t.handled = true;
        t.reset();
        assert!(!t.take_handled() && t.hold == 0);
    }

    #[test]
    fn reset_clears_selection_and_drag_state() {
        let mut t = TextSel { sel: Some(DiffSel::caret(TextPos { item: 1, col: 2 })), dragging: true, claimed: true, mouse: Some(Point::default()), last_hit: Some((1, 2)), ..TextSel::default() };
        assert!(!t.has_text());
        t.sel = Some(DiffSel { anchor: TextPos { item: 1, col: 0 }, head: TextPos { item: 1, col: 3 } });
        assert!(t.has_text());
        t.reset();
        assert!(t.sel.is_none() && !t.dragging && !t.claimed && t.mouse.is_none() && t.last_hit.is_none());
    }
}
