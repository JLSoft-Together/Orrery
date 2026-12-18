use crate::ui::backdrop::{layers_for, sky_layer};
use crate::ui::shape::{self, Corner};
use crate::ui::theme::theme;
use crate::ui::tokens::Size;
use crate::ui::tokens::shell::Frame;
use gpui::{AnyElement, App, Bounds, Div, Hsla, IntoElement, Path, PathBuilder, Pixels, Point, Stateful, canvas, div, point, prelude::*};

const ARC: f32 = 0.552_284_8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Notch {
    pub corner: Point<Pixels>,
    pub along: Point<Pixels>,
    pub down: Point<Pixels>,
}

pub fn notches(b: &Bounds<Pixels>, r: Pixels) -> [Notch; 4] {
    let r = r.min(b.size.width / 2.0).min(b.size.height / 2.0);
    let (l, t, rt, bt) = (b.left(), b.top(), b.right(), b.bottom());
    let at = |x: Pixels, y: Pixels, dx: Pixels, dy: Pixels| Notch { corner: point(x, y), along: point(x + dx, y), down: point(x, y + dy) };
    [at(l, t, r, r), at(rt, t, -r, r), at(rt, bt, -r, -r), at(l, bt, r, -r)]
}

fn notch_path(n: &Notch) -> Option<Path> {
    let toward = |from: Point<Pixels>| point(from.x + (n.corner.x - from.x) * ARC, from.y + (n.corner.y - from.y) * ARC);
    let mut p = PathBuilder::fill();
    p.move_to(n.corner);
    p.line_to(n.along);
    p.cubic_bezier_to(n.down, toward(n.along), toward(n.down));
    p.close();
    p.build().ok()
}

fn cut_corners(radius: Pixels, frame: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            if radius <= Size::NONE {
                return;
            }
            for n in &notches(&bounds, radius) {
                if let Some(path) = notch_path(n) {
                    window.paint_path(path, frame);
                }
            }
        },
    )
    .absolute()
    .inset_0()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Inset {
    pub left: bool,
    pub bottom: bool,
    pub right: bool,
}

pub fn shell_card(id: &'static str, inset: Inset, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    div()
        .id(id)
        .debug_selector(|| "shell-card".into())
        .relative()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .p(Frame::CARD_LINE)
        .when(!inset.right, |d| d.mr(Frame::PAD_RIGHT))
        .when(inset.left, |d| d.ml(Frame::PAD_RIGHT))
        .when(inset.bottom, |d| d.mb(Frame::PAD_RIGHT))
        .rounded(shape::radius(Corner::Control, cx))
        .bg(th.canvas)
        .child(sky_layer(layers_for(th)))
}

pub fn card_edge(cx: &App) -> AnyElement {
    let th = theme(cx);
    let r = shape::radius(Corner::Control, cx);
    div().absolute().inset_0().child(cut_corners(r, th.chrome)).child(div().absolute().inset_0().rounded(r).border_1().border_color(th.line)).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{px, size};

    #[test]
    fn notches_sit_on_the_four_corners_and_never_cross() {
        let b = Bounds::new(point(px(10.0), px(20.0)), size(px(100.0), px(60.0)));
        let n = notches(&b, px(8.0));
        assert_eq!(n[0], Notch { corner: point(px(10.0), px(20.0)), along: point(px(18.0), px(20.0)), down: point(px(10.0), px(28.0)) });
        assert_eq!(n[2], Notch { corner: point(px(110.0), px(80.0)), along: point(px(102.0), px(80.0)), down: point(px(110.0), px(72.0)) });
        let tiny = notches(&Bounds::new(point(px(0.0), px(0.0)), size(px(10.0), px(6.0))), px(8.0));
        assert_eq!(tiny[0].along.x, px(3.0));
        assert!(n.iter().all(|x| notch_path(x).is_some()));
    }
}
