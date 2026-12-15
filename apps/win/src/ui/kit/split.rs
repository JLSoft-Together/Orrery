use super::drag::seam_hit;
use super::surface::{sidebar, split_divider};
use crate::ui::tokens::Size;
use gpui::{AnyElement, ClickEvent, Context, DragMoveEvent, EmptyView, Pixels, Stateful, Window, div, prelude::*, relative};

pub const SIDE_MAX_FRAC: f32 = 0.45;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SideDrag(pub &'static str);

pub fn clamp_side(width: f32, total: f32) -> f32 {
    let (min, max) = (f32::from(Size::SIDE_MIN), (total * SIDE_MAX_FRAC).max(f32::from(Size::SIDE_MIN)));
    width.clamp(min, max)
}

pub fn side_width(saved: Option<f32>) -> Pixels {
    saved.map(gpui::px).unwrap_or(Size::SIDE)
}

pub struct SplitSpec {
    pub id: &'static str,
    pub width: Option<f32>,
    pub collapsed: bool,
}

pub fn resizable_split<V: 'static>(
    spec: SplitSpec,
    side: AnyElement,
    main: AnyElement,
    cx: &mut Context<V>,
    on_width: impl Fn(&mut V, Option<f32>, &mut Context<V>) + Clone + 'static,
) -> Stateful<Div> {
    let id = spec.id;
    let mut root = div().id(id).relative().flex().size_full().min_w_0();
    if !spec.collapsed {
        let reset = on_width.clone();
        let hit = seam_hit((id, 1usize), cx).on_drag(SideDrag(id), |_, _, _, cx| cx.new(|_| EmptyView)).on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
            if ev.click_count() >= 2 {
                reset(this, None, cx);
            }
        }));
        let panel = sidebar(cx).w(side_width(spec.width)).min_w(Size::SIDE_MIN).max_w(relative(SIDE_MAX_FRAC)).flex_none().h_full().overflow_hidden().child(side);
        root = root.child(panel).child(split_divider(cx).relative().child(hit));
    }
    root.child(div().flex_1().min_w_0().h_full().child(main)).on_drag_move(cx.listener(move |this, ev: &DragMoveEvent<SideDrag>, _: &mut Window, cx| {
        if ev.drag(cx).0 != id {
            return;
        }
        let x = f32::from(ev.event.position.x - ev.bounds.left());
        on_width(this, Some(clamp_side(x, f32::from(ev.bounds.size.width))), cx);
    }))
}

use crate::ui::theme::theme;
use crate::ui::tokens::{Space, Type};
use gpui::{App, Div, SharedString};

pub fn path_chars(width: Pixels, reserved: Pixels) -> usize {
    let w = f32::from(width - reserved).max(0.0);
    (w / (f32::from(Type::SM) * 0.58)) as usize
}

pub fn path_label(path: &str, max_chars: usize, cx: &App) -> Div {
    let th = theme(cx);
    let (name, parent) = split_path(path);
    let room = max_chars.saturating_sub(name.chars().count() + 1);
    let mut d = div().flex().flex_1().min_w_0().items_baseline().gap(Space::SM).overflow_hidden().whitespace_nowrap();
    d = d.child(div().flex_none().text_color(th.ink).child(SharedString::from(middle_ellipsis(name, max_chars.max(8)))));
    if !parent.is_empty() && room >= 4 {
        d = d.child(div().min_w_0().text_size(Type::XS).text_color(th.ink_faint).child(SharedString::from(middle_ellipsis(parent, room))));
    }
    d
}

pub fn middle_ellipsis(s: &str, max: usize) -> String {
    let n = s.chars().count();
    if n <= max || max < 3 {
        return if n <= max { s.to_owned() } else { s.chars().take(max).collect() };
    }
    let keep = max - 1;
    let head = keep / 2;
    let tail = keep - head;
    let start: String = s.chars().take(head).collect();
    let end: String = s.chars().skip(n - tail).collect();
    format!("{start}…{end}")
}

pub fn split_path(path: &str) -> (&str, &str) {
    match path.trim_end_matches(['/', '\\']).rfind(['/', '\\']) {
        Some(i) => (&path[i + 1..], &path[..i]),
        None => (path, ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_to_min_and_fraction() {
        assert_eq!(clamp_side(50.0, 1000.0), 160.0);
        assert_eq!(clamp_side(300.0, 1000.0), 300.0);
        assert_eq!(clamp_side(900.0, 1000.0), 450.0);
        assert_eq!(clamp_side(900.0, 200.0), 160.0);
        assert_eq!(side_width(None), Size::SIDE);
    }

    #[test]
    fn ellipsis_keeps_both_ends() {
        assert_eq!(middle_ellipsis("abc", 5), "abc");
        assert_eq!(middle_ellipsis("apps/win/src/features/changes", 11), "apps/…anges");
        assert_eq!(middle_ellipsis("apps/win/src/features/changes", 11).chars().count(), 11);
        assert_eq!(middle_ellipsis("đường/dẫn/rất/dài", 7).chars().count(), 7);
        assert_eq!(split_path("a/b/c.rs"), ("c.rs", "a/b"));
        assert_eq!(split_path("c.rs"), ("c.rs", ""));
        assert_eq!(split_path("a\\b.rs"), ("b.rs", "a"));
    }
}
