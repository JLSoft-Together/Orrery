use super::colorpicker::local;
use super::e2e::{e2e_id, e2e_part};
use crate::ui::theme::{Theme, theme};
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Space, Type};
use core_vm::chart::{AltRow, ChartGeom, ChartSpec, Kind, Pt, alt_rows, hit_index, layout};
use gpui::{App, Bounds, Hsla, MouseMoveEvent, Pixels, PathBuilder, SharedString, Window, canvas, div, fill, point, prelude::*, px, size};
use std::cell::Cell;
use std::rc::Rc;

pub fn series_color(t: &Theme, i: usize) -> Hsla {
    [t.accent, t.working, t.waiting, t.done, t.error, t.idle][i % 6]
}

fn at(origin: gpui::Point<Pixels>, p: &Pt) -> gpui::Point<Pixels> {
    point(origin.x + px(p.x as f32), origin.y + px(p.y as f32))
}

pub fn paint_geom(geom: &ChartGeom, kind: Kind, t: &Theme, origin: gpui::Point<Pixels>, hover: Option<usize>, window: &mut Window) {
    for tick in &geom.y_ticks {
        let row = Bounds { origin: point(origin.x + px(geom.plot.x as f32), origin.y + px(tick.y as f32)), size: size(px(geom.plot.w as f32), px(1.0)) };
        window.paint_quad(fill(row, t.line));
    }
    for (si, rects) in geom.bars.iter().enumerate() {
        for r in rects.iter().filter(|r| r.h > 0.0) {
            window.paint_quad(fill(Bounds { origin: point(origin.x + px(r.x as f32), origin.y + px(r.y as f32)), size: size(px(r.w as f32), px(r.h as f32)) }, series_color(t, si)).corner_radii(px(2.0)));
        }
    }
    for (si, poly) in geom.areas.iter().enumerate() {
        let mut b = PathBuilder::fill();
        if let Some(first) = poly.first() {
            b.move_to(at(origin, first));
            for p in &poly[1..] {
                b.line_to(at(origin, p));
            }
            b.close();
        }
        if let Ok(path) = b.build() {
            window.paint_path(path, series_color(t, si).opacity(0.18));
        }
    }
    if kind != Kind::Bar {
        for (si, line) in geom.lines.iter().enumerate() {
            let mut b = PathBuilder::stroke(px(1.5));
            if let Some(first) = line.first() {
                b.move_to(at(origin, first));
                for p in &line[1..] {
                    b.line_to(at(origin, p));
                }
            }
            if let Ok(path) = b.build() {
                window.paint_path(path, series_color(t, si));
            }
        }
    }
    if let Some(i) = hover.filter(|i| *i < geom.x_centers.len()) {
        let x = origin.x + px(geom.x_centers[i] as f32);
        window.paint_quad(fill(Bounds { origin: point(x, origin.y + px(geom.plot.y as f32)), size: size(px(1.0), px(geom.plot.h as f32)) }, t.line_strong));
        for (si, line) in geom.lines.iter().enumerate() {
            if let Some(p) = line.get(i) {
                let c = at(origin, p);
                window.paint_quad(fill(Bounds { origin: point(c.x - px(3.0), c.y - px(3.0)), size: size(px(6.0), px(6.0)) }, series_color(t, si)).corner_radii(px(3.0)));
            }
        }
    }
}

type Hover = Rc<dyn Fn(Option<usize>, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Chart {
    name: SharedString,
    spec: ChartSpec,
    series_names: Vec<SharedString>,
    hover: Option<usize>,
    table: bool,
    on_hover: Option<Hover>,
}

impl Chart {
    pub fn new(name: impl Into<SharedString>, spec: ChartSpec, series_names: Vec<SharedString>) -> Chart {
        Chart { name: name.into(), spec, series_names, hover: None, table: false, on_hover: None }
    }

    pub fn hover(mut self, i: Option<usize>) -> Chart {
        self.hover = i;
        self
    }

    pub fn table(mut self, on: bool) -> Chart {
        self.table = on;
        self
    }

    pub fn on_hover(mut self, f: impl Fn(Option<usize>, &mut Window, &mut App) + 'static) -> Chart {
        self.on_hover = Some(Rc::new(f));
        self
    }

    pub fn alt(&self) -> Vec<AltRow> {
        alt_rows(&self.spec, &self.series_names.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }
}

impl RenderOnce for Chart {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let geom = Rc::new(layout(&self.spec));
        let (w, h) = (px(self.spec.width as f32), px(self.spec.height as f32));
        let bounds = Rc::new(Cell::new(Bounds::default()));
        let (b_paint, g_paint, t_paint, kind, hover) = (bounds.clone(), geom.clone(), th.clone(), self.spec.kind, self.hover);
        let plot = canvas(move |b, _, _| b_paint.set(b), move |b, _, window, _| paint_geom(&g_paint, kind, &t_paint, b.origin, hover, window)).size_full();
        let mut stage = div().id(e2e_part("chart", &self.name, "plot")).relative().w(w).h(h).flex_none().child(plot);
        for t in &geom.y_ticks {
            stage = stage.child(div().absolute().left_0().top(px(t.y as f32 - 7.0)).w(px(geom.plot.x as f32 - 4.0)).flex().justify_end().text_size(Type::XS).text_color(th.ink_faint).child(SharedString::from(t.label.clone())));
        }
        for l in &geom.x_labels {
            stage = stage.child(div().absolute().top(px((geom.plot.y + geom.plot.h) as f32 + 4.0)).left(px(l.x as f32 - 20.0)).w(px(40.0)).flex().justify_center().text_size(Type::XS).text_color(th.ink_faint).child(SharedString::from(l.text.clone())));
        }
        if let Some(f) = self.on_hover.clone() {
            let g = geom.clone();
            stage = stage.on_mouse_move(move |ev: &MouseMoveEvent, window, cx| {
                let x = local(bounds.get(), ev.position).0 * f64::from(f32::from(bounds.get().size.width));
                f(hit_index(&g, x), window, cx);
            });
        }
        let mut root = div().id(e2e_id("chart", &self.name)).flex().flex_col().gap(Space::MD).child(stage);
        if self.table {
            let mut t = div().id(e2e_part("chart", &self.name, "table")).flex().flex_col().rounded(shape::radius(Corner::Control, cx)).border_1().border_color(th.line).text_size(Type::XS).text_color(th.ink_muted);
            for row in self.alt() {
                t = t.child(div().flex().gap(Space::LG).px(Space::MD).py(Space::XXS).child(div().w(px(64.0)).child(SharedString::from(row.label))).children(row.values.into_iter().map(|v| div().child(SharedString::from(v)))));
            }
            root = root.child(t);
        }
        root
    }
}
