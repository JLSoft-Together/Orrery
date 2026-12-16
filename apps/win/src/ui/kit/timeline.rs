use super::surface::popover;
use crate::ui::theme::{Theme, mix, theme};
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Size, Space};
use crate::vm::orbit::{Segment, SpanTone};
use crate::vm::status::Status;
use gpui::{AnyElement, App, Div, Hsla, IntoElement, MouseButton, Pixels, Point, anchored, deferred, div, prelude::*, relative};

pub const MIN_SEG: f32 = 0.004;

pub fn seg_color(tone: SpanTone, th: &Theme) -> Hsla {
    match tone {
        SpanTone::Running => Status::Working.color(th),
        SpanTone::Ok => mix(th.line_strong, Status::Done.color(th), 0.55),
        SpanTone::Failed => Status::Error.color(th),
    }
}

pub fn timeline_strip(segs: &[Segment], tall: bool, cx: &App) -> Div {
    let th = theme(cx);
    let h = if tall { Size::TIMELINE_H } else { Size::METER_H };
    let mut track = div().relative().w_full().h(h).flex_none().rounded(shape::radius(Corner::Tag, cx)).bg(th.fill);
    for s in segs {
        let w = (s.end - s.start).max(MIN_SEG);
        let left = s.start.min(1.0 - w).max(0.0);
        track = track.child(div().absolute().top_0().bottom_0().left(relative(left)).w(relative(w)).rounded(Size::HAIRLINE * 2.0).bg(seg_color(s.tone, th)));
    }
    track
}

pub fn context_menu(at: Point<Pixels>, content: impl IntoElement, cx: &App) -> AnyElement {
    floating(at, Size::MENU_W, content, cx)
}

pub fn floating(at: Point<Pixels>, width: Pixels, content: impl IntoElement, cx: &App) -> AnyElement {
    let menu = popover(cx).w(width).flex().flex_col().p(Space::XS).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(content);
    deferred(anchored().position(at).snap_to_window_with_margin(Space::MD).child(menu)).with_priority(2).into_any_element()
}
