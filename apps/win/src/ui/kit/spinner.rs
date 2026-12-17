use super::e2e::e2e_id;
use super::text::{Tone, caption};
use crate::ui::motion::{self, SpinnerPlan};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use core_vm::motion::SPINNER_PERIOD_MS;
use gpui::{Animation, AnimationExt, AnyElement, App, Hsla, IntoElement, PathBuilder, Pixels, RenderOnce, SharedString, Window, canvas, div, point, prelude::*, px};
use std::f32::consts::TAU;
use std::time::Duration;

const STEPS: f32 = 12.0;
const ARC: f32 = 0.25;
const TRACK: f32 = 0.25;
const POINTS: usize = 24;

pub fn step_turn(delta: f32) -> f32 {
    (delta.clamp(0.0, 1.0) * STEPS).floor() / STEPS
}

pub fn stroke_of(size: Pixels) -> Pixels {
    px(if size >= px(12.0) { 1.75 } else { 1.5 })
}

fn ring(turn: f32, color: Hsla, size: Pixels) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let stroke = stroke_of(size);
            let (c, r) = (b.center(), (size - stroke) / 2.0);
            for (from, span, ink) in [(0.0, 1.0, color.opacity(TRACK)), (turn, ARC, color)] {
                let mut p = PathBuilder::stroke(stroke);
                for i in 0..=POINTS {
                    let a = (from + span * i as f32 / POINTS as f32) * TAU;
                    let at = point(c.x + r * a.sin(), c.y - r * a.cos());
                    if i == 0 { p.move_to(at) } else { p.line_to(at) }
                }
                if let Ok(path) = p.build() {
                    window.paint_path(path, ink);
                }
            }
        },
    )
    .size_full()
}

pub fn arc(name: &str, color: Hsla, size: Pixels, cx: &App) -> AnyElement {
    let frame = div().size(size).flex_none();
    match motion::spinner_plan(&motion::prefs(cx), motion::visible()) {
        SpinnerPlan::Rotating => frame
            .with_animation(e2e_id("spinner", name), Animation::new(Duration::from_millis(u64::from(SPINNER_PERIOD_MS))).repeat(), move |d, delta| d.child(ring(step_turn(delta), color, size)))
            .into_any_element(),
        SpinnerPlan::Static => frame.child(ring(0.0, color, size)).into_any_element(),
    }
}

pub fn glyph(name: &str, color: Hsla, cx: &App) -> AnyElement {
    arc(name, color, Size::ICON, cx)
}

#[derive(IntoElement)]
pub struct Spinner {
    name: SharedString,
    label: SharedString,
    tone: Tone,
}

impl Spinner {
    pub fn new(name: impl Into<SharedString>, label: impl Into<SharedString>) -> Spinner {
        Spinner { name: name.into(), label: label.into(), tone: Tone::Secondary }
    }

    pub fn tone(mut self, tone: Tone) -> Spinner {
        self.tone = tone;
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.tone.color(theme(cx));
        div()
            .id(e2e_id("spinner-row", &self.name))
            .flex()
            .flex_none()
            .items_center()
            .gap(Space::SM)
            .child(glyph(&self.name, color, cx))
            .child(caption(self.label, cx).text_color(color))
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arc_turns_in_twelve_steps() {
        assert_eq!(step_turn(0.0), 0.0);
        assert_eq!(step_turn(0.08), 0.0);
        assert!((step_turn(0.5) - 0.5).abs() < 1e-6);
        let mut seen: Vec<u32> = (0..1000).map(|i| (step_turn(i as f32 / 1000.0) * STEPS).round() as u32).collect();
        seen.dedup();
        assert_eq!(seen, (0..12).collect::<Vec<u32>>());
    }
}
