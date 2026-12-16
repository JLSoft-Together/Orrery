use super::e2e::{e2e_id, e2e_part};
use crate::ui::theme::theme;
use crate::ui::tokens::Size;
use gpui::{AnyElement, App, ClickEvent, DragMoveEvent, EmptyView, FocusHandle, KeyDownEvent, Pixels, SharedString, Window, div, prelude::*, px};
use std::rc::Rc;

pub const KEY_STEP: f32 = 16.0;
pub const KEY_STEP_BIG: f32 = 64.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitterModel {
    pub total: f32,
    pub pos: f32,
    pub min_a: f32,
    pub min_b: f32,
    pub default: f32,
    pub axis: Axis,
}

impl SplitterModel {
    pub fn new(total: f32, default: f32, min_a: f32, min_b: f32, axis: Axis) -> SplitterModel {
        let mut m = SplitterModel { total, pos: default, min_a, min_b, default, axis };
        m.pos = m.clamp(default);
        m
    }

    pub fn clamp(&self, pos: f32) -> f32 {
        let hi = (self.total - self.min_b).max(self.min_a);
        pos.clamp(self.min_a.min(hi), hi)
    }

    pub fn set_total(&mut self, total: f32) {
        let ratio = self.ratio();
        self.total = total;
        self.pos = self.clamp(ratio * total);
    }

    pub fn ratio(&self) -> f32 {
        if self.total <= 0.0 { 0.0 } else { self.pos / self.total }
    }

    pub fn drag_to(&mut self, pos: f32) -> bool {
        let next = self.clamp(pos);
        let changed = (next - self.pos).abs() > f32::EPSILON;
        self.pos = next;
        changed
    }

    pub fn reset(&mut self) -> bool {
        let d = self.default;
        self.drag_to(d)
    }

    pub fn value_now(&self) -> u32 {
        let (lo, hi) = (self.clamp(f32::MIN), self.clamp(f32::MAX));
        if hi <= lo { 0 } else { (((self.pos - lo) / (hi - lo)) * 100.0).round() as u32 }
    }

    pub fn key(&mut self, key: &str, big: bool) -> bool {
        let step = if big { KEY_STEP_BIG } else { KEY_STEP };
        let (dec, inc) = match self.axis {
            Axis::Horizontal => ("left", "right"),
            Axis::Vertical => ("up", "down"),
        };
        let next = match key {
            k if k == dec => self.pos - step,
            k if k == inc => self.pos + step,
            "home" => f32::MIN,
            "end" => f32::MAX,
            "enter" => return self.reset(),
            _ => return false,
        };
        self.drag_to(next)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaneDrag(pub SharedString);

type Change = Rc<dyn Fn(f32, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Splitter {
    name: SharedString,
    model: SplitterModel,
    a: AnyElement,
    b: AnyElement,
    focus: Option<FocusHandle>,
    on_change: Option<Change>,
}

impl Splitter {
    pub fn new(name: impl Into<SharedString>, model: SplitterModel, a: impl IntoElement, b: impl IntoElement) -> Splitter {
        Splitter { name: name.into(), model, a: a.into_any_element(), b: b.into_any_element(), focus: None, on_change: None }
    }

    pub fn focus(mut self, h: FocusHandle) -> Splitter {
        self.focus = Some(h);
        self
    }

    pub fn on_change(mut self, f: impl Fn(f32, &mut Window, &mut App) + 'static) -> Splitter {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Splitter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let m = self.model;
        let horizontal = m.axis == Axis::Horizontal;
        let focused = self.focus.as_ref().is_some_and(|f| f.is_focused(window));
        let hairline = if focused { th.focus } else { th.line };
        let hover = th.focus.opacity(0.25);
        let mut handle = div().id(e2e_part("splitter", &self.name, "handle")).relative().flex_none().bg(hairline);
        let mut hit = div().id(e2e_part("splitter", &self.name, "hit")).absolute().hover(move |s| s.bg(hover));
        if horizontal {
            handle = handle.w(Size::HAIRLINE).h_full();
            hit = hit.top_0().bottom_0().left(-(Size::SEAM_HIT / 2.0)).w(Size::SEAM_HIT).cursor_col_resize();
        } else {
            handle = handle.h(Size::HAIRLINE).w_full();
            hit = hit.left_0().right_0().top(-(Size::SEAM_HIT / 2.0)).h(Size::SEAM_HIT).cursor_row_resize();
        }
        let name = self.name.clone();
        hit = hit.on_drag(PaneDrag(name.clone()), |_, _, _, cx| cx.new(|_| EmptyView));
        if let Some(h) = self.on_change.clone() {
            hit = hit.on_click(move |ev: &ClickEvent, window, cx| {
                if ev.click_count() >= 2 {
                    h(m.default, window, cx);
                }
            });
        }
        handle = handle.child(hit);
        if let Some(f) = &self.focus {
            handle = handle.track_focus(f);
        }
        if let Some(h) = self.on_change.clone() {
            handle = handle.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                let mut next = m;
                if next.key(ev.keystroke.key.as_str(), ev.keystroke.modifiers.shift) {
                    cx.stop_propagation();
                    h(next.pos, window, cx);
                }
            });
        }
        let size = |p: f32| -> Pixels { px(p) };
        let first = div().flex_none().overflow_hidden().when(horizontal, |d| d.w(size(m.pos)).h_full()).when(!horizontal, |d| d.h(size(m.pos)).w_full()).child(self.a);
        let second = div().flex_1().min_w_0().min_h_0().overflow_hidden().child(self.b);
        let mut root = div().id(e2e_id("splitter", &self.name)).flex().size_full().when(!horizontal, |d| d.flex_col()).child(first).child(handle).child(second);
        if let Some(h) = self.on_change {
            let id = self.name.clone();
            root = root.on_drag_move(move |ev: &DragMoveEvent<PaneDrag>, window, cx| {
                if ev.drag(cx).0 != id {
                    return;
                }
                let at = if horizontal { ev.event.position.x - ev.bounds.left() } else { ev.event.position.y - ev.bounds.top() };
                h(m.clamp(f32::from(at)), window, cx);
            });
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> SplitterModel {
        SplitterModel::new(1000.0, 300.0, 160.0, 240.0, Axis::Horizontal)
    }

    #[test]
    fn drag_clamps_to_both_minimums() {
        let mut m = model();
        assert!(m.drag_to(50.0));
        assert_eq!(m.pos, 160.0);
        assert!(m.drag_to(5000.0));
        assert_eq!(m.pos, 760.0);
        assert!(!m.drag_to(760.0));
    }

    #[test]
    fn keys_step_and_home_end_reset() {
        let mut m = model();
        assert!(m.key("right", false));
        assert_eq!(m.pos, 316.0);
        assert!(m.key("left", true));
        assert_eq!(m.pos, 252.0);
        assert!(m.key("home", false));
        assert_eq!(m.pos, 160.0);
        assert!(!m.key("left", false));
        assert!(m.key("end", false));
        assert_eq!(m.pos, 760.0);
        assert!(m.key("enter", false));
        assert_eq!(m.pos, 300.0);
        assert!(!m.key("up", false));
        let mut v = SplitterModel::new(500.0, 200.0, 100.0, 100.0, Axis::Vertical);
        assert!(v.key("down", false));
        assert!(!v.key("right", false));
    }

    #[test]
    fn value_now_reports_percent_of_range() {
        let mut m = model();
        assert_eq!(m.value_now(), 23);
        m.drag_to(0.0);
        assert_eq!(m.value_now(), 0);
        m.drag_to(9999.0);
        assert_eq!(m.value_now(), 100);
    }

    #[test]
    fn resize_keeps_ratio_inside_minimums() {
        let mut m = model();
        m.set_total(500.0);
        assert_eq!(m.pos, 160.0);
        m.set_total(2000.0);
        assert!(m.pos >= 160.0 && m.pos <= 1760.0);
        let tiny = SplitterModel::new(100.0, 50.0, 80.0, 80.0, Axis::Horizontal);
        assert_eq!(tiny.pos, 80.0);
    }
}
