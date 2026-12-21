use super::colorpicker::local;
use crate::ui::theme::{mix, theme};
use crate::vm::sunburst::{Wedge, hit, ring_bounds};
use gpui::{App, Bounds, ElementId, MouseButton, MouseDownEvent, MouseMoveEvent, PathBuilder, Pixels, Window, canvas, div, point, prelude::*, px};
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunWedge {
    pub wedge: Wedge,
    pub group: usize,
    pub selected: bool,
}

type Pick = Rc<dyn Fn(usize, bool, &mut Window, &mut App)>;
type Hover = Rc<dyn Fn(Option<usize>, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Sunburst {
    id: ElementId,
    wedges: Vec<SunWedge>,
    rings: usize,
    side: f32,
    on_pick: Option<Pick>,
    on_hover: Option<Hover>,
}

impl Sunburst {
    pub fn new(id: impl Into<ElementId>, wedges: Vec<SunWedge>, rings: usize, side: f32) -> Sunburst {
        Sunburst { id: id.into(), wedges, rings, side, on_pick: None, on_hover: None }
    }

    pub fn on_pick(mut self, f: impl Fn(usize, bool, &mut Window, &mut App) + 'static) -> Sunburst {
        self.on_pick = Some(Rc::new(f));
        self
    }

    pub fn on_hover(mut self, f: impl Fn(Option<usize>, &mut Window, &mut App) + 'static) -> Sunburst {
        self.on_hover = Some(Rc::new(f));
        self
    }
}

fn offset(bounds: Bounds<Pixels>, pos: gpui::Point<Pixels>) -> (f32, f32) {
    let (x, y) = local(bounds, pos);
    (((x - 0.5) * 2.0) as f32, ((y - 0.5) * 2.0) as f32)
}

impl RenderOnce for Sunburst {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let bounds = Rc::new(Cell::new(Bounds::default()));
        let wedges = Rc::new(self.wedges);
        let rings = self.rings;
        let (b_paint, w_paint) = (bounds.clone(), wedges.clone());
        let plot = canvas(
            move |b, _, _| b_paint.set(b),
            move |b, _, window, _| {
                let c = b.center();
                let radius = f32::from(b.size.width.min(b.size.height)) / 2.0;
                for w in w_paint.iter() {
                    let (lo, hi) = ring_bounds(w.wedge.ring, rings);
                    let (r0, r1) = (radius * lo + 0.5, radius * hi - 0.5);
                    let steps = (((w.wedge.span() / 0.05).ceil()) as usize).max(2);
                    let at = |r: f32, a: f32| point(c.x + px(r * a.sin()), c.y - px(r * a.cos()));
                    let mut pb = PathBuilder::fill();
                    pb.move_to(at(r1, w.wedge.a0));
                    for i in 1..=steps {
                        pb.line_to(at(r1, w.wedge.a0 + w.wedge.span() * i as f32 / steps as f32));
                    }
                    for i in (0..=steps).rev() {
                        pb.line_to(at(r0, w.wedge.a0 + w.wedge.span() * i as f32 / steps as f32));
                    }
                    pb.close();
                    let base = [th.working, th.waiting, th.done, th.error, th.accent, th.ink_faint, th.ink_muted][w.group % 7];
                    let fill = mix(th.surface, base, if w.selected { 0.75 } else { 0.4 });
                    if let Ok(path) = pb.build() {
                        window.paint_path(path, fill);
                    }
                }
            },
        )
        .size_full();
        let mut stage = div().id(self.id).relative().w(px(self.side)).h(px(self.side)).flex_none().child(plot);
        if let Some(f) = self.on_pick.clone() {
            let (b, w) = (bounds.clone(), wedges.clone());
            stage = stage.on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, window, cx| {
                let (dx, dy) = offset(b.get(), ev.position);
                let list: Vec<Wedge> = w.iter().map(|x| x.wedge).collect();
                if let Some(i) = hit(&list, rings, dx, dy) {
                    f(i, ev.modifiers.platform || ev.modifiers.control, window, cx);
                }
            });
        }
        if let Some(f) = self.on_hover.clone() {
            let (b, w) = (bounds, wedges);
            stage = stage.on_mouse_move(move |ev: &MouseMoveEvent, window, cx| {
                let (dx, dy) = offset(b.get(), ev.position);
                let list: Vec<Wedge> = w.iter().map(|x| x.wedge).collect();
                f(hit(&list, rings, dx, dy), window, cx);
            });
        }
        stage
    }
}
