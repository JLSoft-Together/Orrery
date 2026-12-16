use super::e2e::{e2e_id, e2e_part};
use super::chart::series_color;
use crate::ui::theme::theme;
use crate::ui::tokens::{Radius, Size};
use core_vm::chart::{GaugeLevel, gauge, heatmap, heatmap_size, sparkline};
use gpui::{App, Bounds, Hsla, PathBuilder, SharedString, Window, canvas, div, fill, point, prelude::*, px, size};

#[derive(IntoElement)]
pub struct Sparkline {
    name: SharedString,
    values: Vec<f64>,
    width: f32,
    height: f32,
}

impl Sparkline {
    pub fn new(name: impl Into<SharedString>, values: Vec<f64>, width: f32, height: f32) -> Sparkline {
        Sparkline { name: name.into(), values, width, height }
    }
}

impl RenderOnce for Sparkline {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = series_color(theme(cx), 0);
        let pts = sparkline(&self.values, f64::from(self.width), f64::from(self.height));
        let paint = canvas(
            |_, _, _| (),
            move |b, _, window, _| {
                let mut p = PathBuilder::stroke(px(1.5));
                if let Some(f) = pts.first() {
                    p.move_to(point(b.origin.x + px(f.x as f32), b.origin.y + px(f.y as f32)));
                    for q in &pts[1..] {
                        p.line_to(point(b.origin.x + px(q.x as f32), b.origin.y + px(q.y as f32)));
                    }
                }
                if let Ok(path) = p.build() {
                    window.paint_path(path, color);
                }
            },
        )
        .size_full();
        div().id(e2e_id("sparkline", &self.name)).w(px(self.width)).h(px(self.height)).flex_none().child(paint)
    }
}

pub fn gauge_color(level: GaugeLevel, cx: &App) -> Hsla {
    let t = theme(cx);
    match level {
        GaugeLevel::Ok => t.done,
        GaugeLevel::Warn => t.waiting,
        GaugeLevel::Crit => t.error,
    }
}

#[derive(IntoElement)]
pub struct Gauge {
    name: SharedString,
    value: f64,
    max: f64,
    width: f32,
}

impl Gauge {
    pub fn new(name: impl Into<SharedString>, value: f64, max: f64, width: f32) -> Gauge {
        Gauge { name: name.into(), value, max, width }
    }
}

impl RenderOnce for Gauge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let g = gauge(self.value, self.max, f64::from(self.width), f64::from(f32::from(Size::METER_H)));
        div()
            .id(e2e_id("gauge", &self.name))
            .w(px(self.width))
            .h(Size::METER_H)
            .flex_none()
            .rounded_full()
            .bg(th.fill)
            .overflow_hidden()
            .child(div().id(e2e_part("gauge", &self.name, "fill")).h_full().w(px(g.fill.w as f32)).rounded_full().bg(gauge_color(g.level, cx)))
    }
}

#[derive(IntoElement)]
pub struct Heatmap {
    name: SharedString,
    values: Vec<f64>,
    columns: usize,
}

impl Heatmap {
    pub fn new(name: impl Into<SharedString>, values: Vec<f64>, columns: usize) -> Heatmap {
        Heatmap { name: name.into(), values, columns }
    }
}

impl RenderOnce for Heatmap {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let (cell, gap) = (f64::from(f32::from(Size::HEAT_CELL)), 2.0);
        let cells = heatmap(&self.values, self.columns, cell, gap);
        let (w, h) = heatmap_size(self.values.len(), self.columns, cell, gap);
        let ramp = [th.fill, th.done.opacity(0.3), th.done.opacity(0.5), th.done.opacity(0.75), th.done];
        let paint = canvas(
            |_, _, _| (),
            move |b, _, window, _| {
                for c in &cells {
                    let r = Bounds { origin: point(b.origin.x + px(c.rect.x as f32), b.origin.y + px(c.rect.y as f32)), size: size(px(c.rect.w as f32), px(c.rect.h as f32)) };
                    window.paint_quad(fill(r, ramp[usize::from(c.level)]).corner_radii(Radius::TAG / 3.0));
                }
            },
        )
        .size_full();
        div().id(e2e_id("heatmap", &self.name)).w(px(w as f32)).h(px(h as f32)).flex_none().child(paint)
    }
}
