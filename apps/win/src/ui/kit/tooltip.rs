use super::surface::own_radius;
use crate::ui::theme::theme;
use crate::ui::shape::Corner;
use crate::ui::tokens::parts::{Keycap, Tip};
use crate::ui::tokens::{Size, Space, Type};
use gpui::{AnyView, App, Context, IntoElement, Render, SharedString, Window, div, prelude::*};

pub const TOOLTIP_DELAY_MS: u64 = Tip::DELAY.as_millis() as u64;
const KEY_FILL: f32 = 0.15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooltipTrigger {
    Hover,
    Focus,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TooltipGate {
    since_ms: Option<u64>,
    keyboard_focus: bool,
}

impl TooltipGate {
    pub fn enter(&mut self, now_ms: u64) {
        self.since_ms = Some(now_ms);
    }

    pub fn leave(&mut self) {
        self.since_ms = None;
    }

    pub fn focus(&mut self, keyboard: bool) {
        self.keyboard_focus = keyboard;
    }

    pub fn blur(&mut self) {
        self.keyboard_focus = false;
    }

    pub fn visible(&self, now_ms: u64) -> Option<TooltipTrigger> {
        if self.keyboard_focus {
            return Some(TooltipTrigger::Focus);
        }
        self.since_ms.filter(|s| now_ms.saturating_sub(*s) >= TOOLTIP_DELAY_MS).map(|_| TooltipTrigger::Hover)
    }
}

pub struct Tooltip {
    text: SharedString,
    keys: Option<SharedString>,
}

impl Tooltip {
    pub fn new(text: impl Into<SharedString>, keys: Option<SharedString>) -> Tooltip {
        Tooltip { text: text.into(), keys }
    }

    pub fn text(&self) -> &SharedString {
        &self.text
    }

    pub fn keys(&self) -> Option<&SharedString> {
        self.keys.as_ref()
    }

    pub fn description(&self) -> String {
        match &self.keys {
            Some(k) => format!("{} ({k})", self.text),
            None => self.text.to_string(),
        }
    }
}

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = theme(cx);
        let keys = self.keys.as_ref().map(|k| div().flex_none().px(Keycap::PAD_X_SM).rounded(Keycap::RADIUS).bg(th.canvas.opacity(KEY_FILL)).text_size(Keycap::TEXT_SM).child(k.clone()));
        div()
            .id("kit.tooltip")
            .debug_selector(|| "kit.tooltip".into())
            .flex()
            .items_center()
            .gap(Space::MD)
            .max_w(Size::EMPTY_MAX)
            .px(Tip::PAD_X)
            .py(Tip::PAD_Y)
            .rounded(own_radius(Tip::RADIUS, Corner::Control, cx))
            .bg(th.ink)
            .text_color(th.canvas)
            .text_size(Tip::TEXT)
            .line_height(Type::SM_LINE)
            .child(div().min_w_0().child(self.text.clone()))
            .children(keys)
    }
}

pub fn tooltip(text: SharedString, keys: Option<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_, cx| cx.new(|_| Tooltip::new(text.clone(), keys.clone())).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hover_needs_600ms() {
        let mut g = TooltipGate::default();
        g.enter(1000);
        assert_eq!(g.visible(1599), None);
        assert_eq!(g.visible(1600), Some(TooltipTrigger::Hover));
        g.leave();
        assert_eq!(g.visible(5000), None);
    }

    #[test]
    fn keyboard_focus_shows_at_once_and_blur_hides() {
        let mut g = TooltipGate::default();
        g.focus(true);
        assert_eq!(g.visible(0), Some(TooltipTrigger::Focus));
        g.blur();
        assert_eq!(g.visible(0), None);
        g.focus(false);
        assert_eq!(g.visible(0), None);
    }

    #[test]
    fn description_includes_shortcut() {
        let label = String::from("Open");
        assert_eq!(Tooltip::new(label.clone(), Some("Ctrl+K".into())).description(), "Open (Ctrl+K)");
        assert_eq!(Tooltip::new(label, None).description(), "Open");
    }
}
