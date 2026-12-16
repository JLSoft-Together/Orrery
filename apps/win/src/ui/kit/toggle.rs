use super::e2e::{e2e_id, mark};
use super::text::{Tone, icon};
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Size, Space};
use gpui::{App, FocusHandle, IntoElement, KeyDownEvent, RenderOnce, SharedString, Window, div, prelude::*, relative};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToggleKind {
    Switch,
    Checkbox,
    Radio,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckState {
    Off,
    On,
    Mixed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToggleModel {
    pub kind: ToggleKind,
    pub state: CheckState,
    pub disabled: bool,
}

impl ToggleModel {
    pub fn new(kind: ToggleKind, state: CheckState) -> ToggleModel {
        ToggleModel { kind, state, disabled: false }
    }

    pub fn is_on(&self) -> bool {
        self.state == CheckState::On
    }

    pub fn toggle(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        let next = match (self.kind, self.state) {
            (ToggleKind::Radio, CheckState::On) => return false,
            (_, CheckState::On) => CheckState::Off,
            (_, _) => CheckState::On,
        };
        self.state = next;
        true
    }

    pub fn role(&self) -> &'static str {
        match self.kind {
            ToggleKind::Switch => "switch",
            ToggleKind::Checkbox => "checkbox",
            ToggleKind::Radio => "radio",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderModel {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub value: f64,
    pub disabled: bool,
}

impl SliderModel {
    pub fn new(min: f64, max: f64, step: f64, value: f64) -> SliderModel {
        let mut s = SliderModel { min, max: max.max(min), step: step.max(f64::EPSILON), value, disabled: false };
        s.value = s.snap(value);
        s
    }

    pub fn snap(&self, v: f64) -> f64 {
        let clamped = v.clamp(self.min, self.max);
        let steps = ((clamped - self.min) / self.step).round();
        (self.min + steps * self.step).min(self.max)
    }

    pub fn set(&mut self, v: f64) -> bool {
        let next = self.snap(v);
        let changed = (next - self.value).abs() > f64::EPSILON && !self.disabled;
        if changed {
            self.value = next;
        }
        changed
    }

    pub fn frac(&self) -> f32 {
        if self.max <= self.min { 0.0 } else { ((self.value - self.min) / (self.max - self.min)) as f32 }
    }

    pub fn key(&mut self, key: &str, shift: bool) -> bool {
        let big = self.step * 10.0;
        let amount = if shift { big } else { self.step };
        match key {
            "left" | "down" => self.set(self.value - amount),
            "right" | "up" => self.set(self.value + amount),
            "home" => self.set(self.min),
            "end" => self.set(self.max),
            _ => false,
        }
    }
}

type Handler = Rc<dyn Fn(CheckState, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Toggle {
    name: SharedString,
    model: ToggleModel,
    focus: Option<FocusHandle>,
    on_change: Option<Handler>,
}

impl Toggle {
    pub fn new(name: impl Into<SharedString>, model: ToggleModel) -> Toggle {
        Toggle { name: name.into(), model, focus: None, on_change: None }
    }

    pub fn focus(mut self, handle: FocusHandle) -> Toggle {
        self.focus = Some(handle);
        self
    }

    pub fn on_change(mut self, f: impl Fn(CheckState, &mut Window, &mut App) + 'static) -> Toggle {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Toggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let m = self.model;
        let focused = self.focus.as_ref().is_some_and(|f| f.is_focused(window));
        let ring = if focused { th.focus } else { gpui::transparent_black() };
        let kind = match m.kind {
            ToggleKind::Switch => "switch",
            ToggleKind::Checkbox => "checkbox",
            ToggleKind::Radio => "radio",
        };
        let mut d = div().id(e2e_id(kind, &self.name)).flex_none().flex().items_center().justify_center().border_1().border_color(ring);
        d = match m.kind {
            ToggleKind::Switch => {
                let knob = div().size(Size::SWITCH_KNOB).rounded_full().bg(if m.is_on() { th.canvas } else { th.surface });
                d.w(Size::SWITCH_W).h(Size::SWITCH_H).px(Space::XXS).rounded_full().bg(if m.is_on() { th.ink } else { th.line_strong }).when(m.is_on(), |d| d.justify_end()).child(knob)
            }
            ToggleKind::Checkbox => {
                let d = d.size(Size::CHECK).rounded(shape::radius(Corner::Tag, cx));
                match m.state {
                    CheckState::On => d.bg(th.ink).child(icon(Icon::Check, Tone::Primary, cx).size(Size::CHECK_ICON).text_color(th.canvas)),
                    CheckState::Mixed => d.bg(th.ink).child(icon(Icon::Minus, Tone::Primary, cx).size(Size::CHECK_ICON).text_color(th.canvas)),
                    CheckState::Off => d.bg(th.surface).border_color(if focused { th.focus } else { th.line_strong }),
                }
            }
            ToggleKind::Radio => {
                let d = d.size(Size::RADIO).rounded_full();
                if m.is_on() { d.border_4().border_color(th.ink) } else { d.border_color(if focused { th.focus } else { th.line_strong }) }
            }
        };
        let state = if m.is_on() { "on" } else { "off" };
        let role = if matches!(m.kind, ToggleKind::Switch) { "switch" } else { "checkbox" };
        d = d.children(mark(e2e_id(kind, &self.name), role).label(self.name.clone()).value(state).enabled(!m.disabled).focused(focused));
        if m.disabled {
            return d.opacity(0.45).cursor_not_allowed();
        }
        let mut d = d.cursor_pointer();
        if let Some(f) = &self.focus {
            d = d.track_focus(f);
        }
        if let Some(h) = self.on_change {
            let next = {
                let mut n = m;
                n.toggle();
                n.state
            };
            let on_key = h.clone();
            d = d.on_click(move |_, window, cx| h(next, window, cx)).on_key_down(move |ev: &KeyDownEvent, window, cx| {
                if ev.keystroke.key == "space" {
                    cx.stop_propagation();
                    on_key(next, window, cx);
                }
            });
        }
        d
    }
}

type SliderHandler = Rc<dyn Fn(f64, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Slider {
    name: SharedString,
    model: SliderModel,
    focus: Option<FocusHandle>,
    on_change: Option<SliderHandler>,
}

impl Slider {
    pub fn new(name: impl Into<SharedString>, model: SliderModel) -> Slider {
        Slider { name: name.into(), model, focus: None, on_change: None }
    }

    pub fn focus(mut self, handle: FocusHandle) -> Slider {
        self.focus = Some(handle);
        self
    }

    pub fn on_change(mut self, f: impl Fn(f64, &mut Window, &mut App) + 'static) -> Slider {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let focused = self.focus.as_ref().is_some_and(|f| f.is_focused(window));
        let track = div()
            .relative()
            .flex_1()
            .h(Size::METER_H)
            .rounded_full()
            .bg(th.line_strong)
            .child(div().h_full().w(relative(self.model.frac())).rounded_full().bg(th.ink))
            .child(div().absolute().top(-Space::XXS).left(relative(self.model.frac())).size(Size::SWITCH_KNOB).rounded_full().bg(th.canvas).border_2().border_color(if focused { th.focus } else { th.ink }));
        let mut d = div().id(e2e_id("slider", &self.name)).flex().items_center().w_full().h(Size::CONTROL).px(Space::XS).child(track);
        if self.model.disabled {
            return d.opacity(0.45).cursor_not_allowed();
        }
        if let Some(f) = &self.focus {
            d = d.track_focus(f);
        }
        if let Some(h) = self.on_change {
            let model = self.model;
            d = d.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                let mut m = model;
                if m.key(&ev.keystroke.key, ev.keystroke.modifiers.shift) {
                    cx.stop_propagation();
                    h(m.value, window, cx);
                }
            });
        }
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_and_checkbox_flip_radio_only_selects() {
        let mut s = ToggleModel::new(ToggleKind::Switch, CheckState::Off);
        assert!(s.toggle() && s.is_on());
        assert!(s.toggle() && !s.is_on());
        let mut r = ToggleModel::new(ToggleKind::Radio, CheckState::Off);
        assert!(r.toggle() && r.is_on());
        assert!(!r.toggle() && r.is_on());
    }

    #[test]
    fn mixed_becomes_on_and_disabled_is_inert() {
        let mut c = ToggleModel::new(ToggleKind::Checkbox, CheckState::Mixed);
        assert!(c.toggle());
        assert_eq!(c.state, CheckState::On);
        c.disabled = true;
        assert!(!c.toggle());
        assert_eq!(c.state, CheckState::On);
        assert_eq!(c.role(), "checkbox");
    }

    #[test]
    fn slider_snaps_clamps_and_keys() {
        let mut s = SliderModel::new(0.0, 100.0, 5.0, 12.0);
        assert_eq!(s.value, 10.0);
        assert!(s.key("right", false));
        assert_eq!(s.value, 15.0);
        assert!(s.key("right", true));
        assert_eq!(s.value, 65.0);
        assert!(s.key("end", false));
        assert!(!s.key("right", false));
        assert_eq!(s.value, 100.0);
        assert!(s.key("home", false));
        assert!(!s.key("left", false));
        assert_eq!(s.frac(), 0.0);
        s.disabled = true;
        assert!(!s.key("right", false));
    }
}
