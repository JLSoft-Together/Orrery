use crate::ui::kit::DiffSel;
use core_vm::diff::Side;
use gpui::{Bounds, Pixels, Point, Task};
use std::cell::Cell;
use std::rc::Rc;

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

pub fn side_index(side: Side) -> usize {
    match side {
        Side::Left => 0,
        Side::Right => 1,
    }
}

#[derive(Default)]
pub struct TextSel {
    pub(super) sel: Option<DiffSel>,
    pub(super) side: Option<Side>,
    pub(super) last: Option<Side>,
    pub(super) dragging: bool,
    pub(super) claimed: bool,
    pub(super) handled: bool,
    pub(super) hold: i32,
    pub(super) moved: bool,
    pub(super) press: Option<Point<Pixels>>,
    pub(super) mouse: Option<Point<Pixels>>,
    pub(super) last_hit: Option<(usize, i32)>,
    pub(super) auto: Option<Task<()>>,
    pub(super) area: Rc<Cell<Bounds<Pixels>>>,
    pub(super) panes: [Rc<Cell<Bounds<Pixels>>>; 2],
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

    pub fn side(&self) -> Option<Side> {
        self.side
    }

    pub fn last_side(&self) -> Side {
        self.last.unwrap_or(Side::Right)
    }

    pub(super) fn region(&self) -> Bounds<Pixels> {
        match self.side {
            None => self.area.get(),
            Some(side) => self.panes[side_index(side)].get(),
        }
    }

    pub(super) fn pane(&self, side: Side) -> Rc<Cell<Bounds<Pixels>>> {
        self.panes[side_index(side)].clone()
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
        self.side = None;
        self.claimed = false;
        self.handled = false;
        self.stop_drag();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::kit::TextPos;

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
    fn reset_clears_selection_side_and_drag_state_but_remembers_the_last_pane() {
        let mut t = TextSel { sel: Some(DiffSel::caret(TextPos { item: 1, col: 2 })), side: Some(Side::Left), last: Some(Side::Left), dragging: true, claimed: true, mouse: Some(Point::default()), last_hit: Some((1, 2)), ..TextSel::default() };
        assert!(!t.has_text());
        t.sel = Some(DiffSel { anchor: TextPos { item: 1, col: 0 }, head: TextPos { item: 1, col: 3 } });
        assert!(t.has_text());
        t.reset();
        assert!(t.sel.is_none() && t.side.is_none() && !t.dragging && !t.claimed && t.mouse.is_none() && t.last_hit.is_none());
        assert_eq!(t.last_side(), Side::Left);
        assert_eq!(TextSel::default().last_side(), Side::Right);
    }
}
