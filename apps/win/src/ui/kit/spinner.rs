use super::e2e::e2e_id;
use super::text::{Tone, caption};
use crate::ui::icons::Icon;
use crate::ui::motion::{self, SpinnerPlan};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use core_vm::motion::SPINNER_PERIOD_MS;
use gpui::{Animation, AnimationExt, AnyElement, App, Hsla, IntoElement, RenderOnce, SharedString, Transformation, Window, div, percentage, prelude::*};
use std::time::Duration;

pub fn glyph(name: &str, color: Hsla, cx: &App) -> AnyElement {
    let prefs = motion::prefs(cx);
    match motion::spinner_plan(&prefs, motion::visible()) {
        SpinnerPlan::Rotating => crate::ui::icons::sized(Icon::Refresh, color, Size::ICON)
            .with_animation(e2e_id("spinner", name), Animation::new(Duration::from_millis(u64::from(SPINNER_PERIOD_MS))).repeat(), move |s, delta| {
                match motion::spinner_angle_deg(&prefs, delta) {
                    Some(_) => s.with_transformation(Transformation::rotate(percentage(delta))),
                    None => s,
                }
            })
            .into_any_element(),
        SpinnerPlan::Static => div().size(Size::DOT).flex_none().rounded_full().bg(color).into_any_element(),
    }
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

