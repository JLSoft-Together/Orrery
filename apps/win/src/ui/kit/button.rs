use super::controls::ButtonKind;
use super::e2e::{e2e_id, mark};
use super::feedback::Feedback;
use super::text::{Tone, icon, text_width};
use crate::ui::icons::Icon;
use crate::ui::theme::{Theme, theme};
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Size, Space, Type};
use gpui::Pixels;
use gpui::{App, FocusHandle, FontWeight, Hsla, IntoElement, KeyDownEvent, RenderOnce, SharedString, Window, div, prelude::*};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonState {
    Default,
    Hover,
    Pressed,
    FocusVisible,
    Disabled,
    Loading,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonPaint {
    pub bg: Hsla,
    pub ink: Hsla,
    pub border: Hsla,
    pub opacity: f32,
}

pub fn activatable(state: ButtonState) -> bool {
    !matches!(state, ButtonState::Disabled | ButtonState::Loading)
}

pub fn idle_width(label: Pixels, glyph: bool) -> Pixels {
    let icon = if glyph { Size::ICON + Space::SM } else { Size::NONE };
    Space::XL * 2.0 + Size::HAIRLINE * 2.0 + icon + label
}

pub fn is_activation_key(key: &str) -> bool {
    matches!(key, "enter" | "space")
}

pub fn paint(kind: ButtonKind, state: ButtonState, th: &Theme) -> ButtonPaint {
    let clear = gpui::transparent_black();
    let (bg, ink, border) = match kind {
        ButtonKind::Primary => (th.ink, th.canvas, clear),
        ButtonKind::Secondary => (th.surface, th.ink, th.line_strong),
        ButtonKind::Ghost => (clear, th.ink_muted, clear),
        ButtonKind::Danger => (th.error, th.canvas, clear),
    };
    match state {
        ButtonState::Disabled => ButtonPaint { bg: th.fill, ink: th.ink_faint, border: clear, opacity: 1.0 },
        ButtonState::Loading => ButtonPaint { bg, ink, border, opacity: 0.7 },
        ButtonState::Hover => {
            let bg = match kind {
                ButtonKind::Primary | ButtonKind::Danger => bg,
                _ => th.hover,
            };
            let opacity = if matches!(kind, ButtonKind::Primary | ButtonKind::Danger) { 0.9 } else { 1.0 };
            ButtonPaint { bg, ink, border, opacity }
        }
        ButtonState::Pressed => ButtonPaint { bg: if matches!(kind, ButtonKind::Primary | ButtonKind::Danger) { bg } else { th.fill_strong }, ink, border, opacity: 0.8 },
        ButtonState::FocusVisible => ButtonPaint { bg, ink, border: th.focus, opacity: 1.0 },
        ButtonState::Default => ButtonPaint { bg, ink, border, opacity: 1.0 },
    }
}

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    name: SharedString,
    kind: ButtonKind,
    glyph: Option<Icon>,
    label: Option<SharedString>,
    a11y: SharedString,
    disabled: bool,
    loading: bool,
    feedback: Feedback,
    focus: Option<FocusHandle>,
    on_click: Option<Handler>,
}

impl Button {
    pub fn new(name: impl Into<SharedString>, label: impl Into<SharedString>) -> Button {
        let label = label.into();
        Button { name: name.into(), kind: ButtonKind::Secondary, glyph: None, a11y: label.clone(), label: Some(label), disabled: false, loading: false, feedback: Feedback::IDLE, focus: None, on_click: None }
    }

    pub fn icon_only(name: impl Into<SharedString>, glyph: Icon, a11y_label: impl Into<SharedString>) -> Button {
        Button { name: name.into(), kind: ButtonKind::Ghost, glyph: Some(glyph), label: None, a11y: a11y_label.into(), disabled: false, loading: false, feedback: Feedback::IDLE, focus: None, on_click: None }
    }

    pub fn kind(mut self, kind: ButtonKind) -> Button {
        self.kind = kind;
        self
    }

    pub fn icon(mut self, glyph: Icon) -> Button {
        self.glyph = Some(glyph);
        self
    }

    pub fn disabled(mut self, on: bool) -> Button {
        self.disabled = on;
        self
    }

    pub fn loading(mut self, on: bool) -> Button {
        self.loading = on;
        self
    }

    pub fn feedback(mut self, fb: Feedback) -> Button {
        self.feedback = fb;
        self
    }

    pub fn focus(mut self, handle: FocusHandle) -> Button {
        self.focus = Some(handle);
        self
    }

    pub fn on_click(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Button {
        self.on_click = Some(Rc::new(f));
        self
    }

    pub fn a11y_label(&self) -> &SharedString {
        &self.a11y
    }

    pub fn state(&self) -> ButtonState {
        if self.disabled {
            ButtonState::Disabled
        } else if self.loading || self.feedback.blocks_input() {
            ButtonState::Loading
        } else {
            ButtonState::Default
        }
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let base = self.state();
        let focused = self.focus.as_ref().is_some_and(|f| f.is_focused(window));
        let shown = if base == ButtonState::Default && focused { ButtonState::FocusVisible } else { base };
        let p = paint(self.kind, shown, &th);
        let (hover, pressed) = (paint(self.kind, ButtonState::Hover, &th), paint(self.kind, ButtonState::Pressed, &th));
        let live = activatable(base);
        let icon_only = self.label.is_none();
        let fb = self.feedback;
        let held = (fb.holds_width() && !icon_only).then(|| idle_width(self.label.as_ref().map_or(Size::NONE, |l| text_width(window, l, Type::SM)), self.glyph.is_some()));
        let spin = self.loading || fb.spinner();
        let label_hidden = fb.spinner() && !self.loading && self.glyph.is_none() && !icon_only;
        let mut d = div()
            .id(e2e_id("button", &self.name))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(Space::SM)
            .h(Size::CONTROL)
            .when(icon_only, |d| d.w(Size::CONTROL))
            .when(!icon_only, |d| d.px(Space::XL))
            .when_some(held, |d, w| d.w(w).overflow_hidden())
            .rounded(shape::radius(Corner::Control, cx))
            .border_1()
            .border_color(p.border)
            .bg(p.bg)
            .opacity(p.opacity)
            .text_color(p.ink)
            .text_size(Type::SM)
            .when(matches!(self.kind, ButtonKind::Primary | ButtonKind::Danger), |d| d.font_weight(FontWeight::SEMIBOLD));
        if let Some(f) = &self.focus {
            d = d.track_focus(f);
        }
        if live {
            let (hb, ho) = (hover.bg, hover.opacity);
            let (pb, po) = (pressed.bg, pressed.opacity);
            d = d.cursor_pointer().hover(move |s| s.bg(hb).opacity(ho)).active(move |s| s.bg(pb).opacity(po));
            if let Some(h) = self.on_click.clone() {
                let on_key = h.clone();
                d = d
                    .on_click(move |_, window, cx| h(window, cx))
                    .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                        if is_activation_key(&ev.keystroke.key) {
                            cx.stop_propagation();
                            on_key(window, cx);
                        }
                    });
            }
        } else {
            d = d.cursor_not_allowed();
        }
        if spin {
            d = d.child(super::spinner::glyph(&self.name, p.ink, cx));
        } else if let Some(g) = self.glyph {
            d = d.child(icon(g, Tone::Tertiary, cx).text_color(p.ink));
        }
        let node = mark(e2e_id("button", &self.name), "button").label(self.label.clone().unwrap_or_else(|| self.a11y.clone())).enabled(live);
        d.children(self.label.filter(|_| !label_hidden)).children(node)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::ThemeId;

    #[test]
    fn disabled_and_loading_do_not_activate() {
        assert!(activatable(ButtonState::Default));
        assert!(activatable(ButtonState::FocusVisible));
        assert!(!activatable(ButtonState::Disabled));
        assert!(!activatable(ButtonState::Loading));
    }

    #[test]
    fn activation_keys() {
        assert!(is_activation_key("enter") && is_activation_key("space"));
        assert!(!is_activation_key("a") && !is_activation_key("escape"));
    }

    #[test]
    fn every_kind_and_state_paints_on_every_theme() {
        for id in ThemeId::ALL {
            let th = Theme::load(id);
            for kind in [ButtonKind::Primary, ButtonKind::Secondary, ButtonKind::Ghost, ButtonKind::Danger] {
                let d = paint(kind, ButtonState::Default, &th);
                let dis = paint(kind, ButtonState::Disabled, &th);
                assert_eq!(dis.bg, th.fill);
                assert_eq!(d.border.a == 0.0, kind != ButtonKind::Secondary);
                assert_eq!(dis.ink, th.ink_faint);
                assert_eq!(paint(kind, ButtonState::FocusVisible, &th).border, th.focus);
                assert!(paint(kind, ButtonState::Loading, &th).opacity < 1.0);
            }
        }
    }

    #[test]
    fn icon_only_keeps_a11y_label() {
        let b = Button::icon_only("close", Icon::Close, "Đóng");
        assert_eq!(b.a11y_label().as_ref(), "Đóng");
        assert_eq!(Button::new("x", "Lưu").disabled(true).state(), ButtonState::Disabled);
        assert_eq!(Button::new("x", "Lưu").loading(true).state(), ButtonState::Loading);
    }

    #[test]
    fn feedback_blocks_input_from_100ms_and_never_overrides_disabled() {
        assert_eq!(Button::new("x", "A").feedback(Feedback::at(50)).state(), ButtonState::Default);
        assert_eq!(Button::new("x", "A").feedback(Feedback::at(100)).state(), ButtonState::Loading);
        assert!(!activatable(Button::new("x", "A").feedback(Feedback::at(100)).state()));
        assert_eq!(Button::new("x", "A").disabled(true).feedback(Feedback::at(100)).state(), ButtonState::Disabled);
    }

    #[test]
    fn idle_width_adds_padding_border_and_icon_slot() {
        let label = gpui::px(40.0);
        let plain = idle_width(label, false);
        assert_eq!(plain, Space::XL * 2.0 + Size::HAIRLINE * 2.0 + label);
        assert_eq!(idle_width(label, true), plain + Size::ICON + Space::SM);
    }
}
