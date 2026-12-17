use super::controls::ButtonKind;
use super::e2e::{e2e_id, mark};
use super::feedback::Feedback;
use super::surface::{control_shadow, field_fill, focus_ring, native_look};
use super::text::{Tone, icon, text_width};
use crate::ui::icons::Icon;
use crate::ui::theme::{Theme, contrast_ratio, mix, readable, theme};
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::parts::Button as Spec;
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, BoxShadow, Div, FocusHandle, FontWeight, Hsla, IntoElement, KeyDownEvent, Pixels, RenderOnce, SharedString, Window, div, prelude::*};
use std::rc::Rc;

pub(super) const TEXT_CONTRAST: f32 = 4.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonState {
    Default,
    Hover,
    Pressed,
    FocusVisible,
    Disabled,
    Loading,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ButtonPaint {
    pub bg: Hsla,
    pub ink: Hsla,
    pub border: Hsla,
    pub opacity: f32,
    pub shadow: Vec<BoxShadow>,
}

pub fn activatable(state: ButtonState) -> bool {
    !matches!(state, ButtonState::Disabled | ButtonState::Loading)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Lg,
    #[default]
    Md,
    Sm,
    Xs,
}

impl ButtonSize {
    pub const ALL: [ButtonSize; 4] = [ButtonSize::Lg, ButtonSize::Md, ButtonSize::Sm, ButtonSize::Xs];

    pub fn height(self) -> Pixels {
        match self {
            ButtonSize::Lg => Spec::LG,
            ButtonSize::Md => Spec::MD,
            ButtonSize::Sm => Spec::SM,
            ButtonSize::Xs => Spec::XS,
        }
    }

    pub fn pad_x(self, glyph: bool) -> Pixels {
        match (self, glyph) {
            (ButtonSize::Lg, false) => Spec::LG_PAD_X,
            (ButtonSize::Lg, true) => Space::XL,
            (ButtonSize::Md, false) => Spec::MD_PAD_X,
            (ButtonSize::Md, true) => Space::LG,
            (ButtonSize::Sm, false) => Spec::SM_PAD_X,
            (ButtonSize::Sm, true) => Space::MD,
            (ButtonSize::Xs, false) => Spec::XS_PAD_X,
            (ButtonSize::Xs, true) => Space::SM,
        }
    }

    pub fn gap(self) -> Pixels {
        match self {
            ButtonSize::Lg => Spec::GAP,
            ButtonSize::Md | ButtonSize::Sm => Space::SM,
            ButtonSize::Xs => Space::XS,
        }
    }

    pub fn text(self) -> Pixels {
        match self {
            ButtonSize::Lg | ButtonSize::Md => Spec::TEXT,
            ButtonSize::Sm | ButtonSize::Xs => Spec::TEXT_SM,
        }
    }

    pub fn line(self) -> Pixels {
        match self {
            ButtonSize::Lg | ButtonSize::Md => Type::MD_LINE,
            ButtonSize::Sm | ButtonSize::Xs => Type::SM_LINE,
        }
    }

    pub fn icon(self) -> Pixels {
        if self == ButtonSize::Xs { Space::XL } else { Spec::ICON }
    }
}

pub fn idle_width(size: ButtonSize, label: Pixels, glyph: bool) -> Pixels {
    let icon = if glyph { size.icon() + size.gap() } else { Size::NONE };
    size.pad_x(glyph) * 2.0 + Size::HAIRLINE * 2.0 + icon + label
}

pub(super) fn frame(size: ButtonSize, p: &ButtonPaint, square: bool, glyph: bool, cx: &App) -> Div {
    let d = div().flex().flex_none().items_center().justify_center().gap(size.gap()).h(size.height());
    let d = if square { d.w(size.height()) } else { d.px(size.pad_x(glyph)) };
    d.rounded(shape::radius(Corner::Control, cx))
        .border_1()
        .border_color(p.border)
        .bg(p.bg)
        .shadow(p.shadow.clone())
        .opacity(p.opacity)
        .text_color(p.ink)
        .text_size(size.text())
        .line_height(size.line())
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
}

pub fn is_activation_key(key: &str) -> bool {
    matches!(key, "enter" | "space")
}

fn danger_colors(th: &Theme) -> (Hsla, Hsla) {
    let fill = if th.is_dark() { mix(th.surface, th.error, Spec::DANGER_DARK) } else { th.error };
    if contrast_ratio(gpui::white(), fill) >= TEXT_CONTRAST { (fill, gpui::white()) } else { (th.error, readable(th.canvas, th.error, TEXT_CONTRAST)) }
}

pub fn paint(kind: ButtonKind, state: ButtonState, th: &Theme) -> ButtonPaint {
    let clear = gpui::transparent_black();
    let (bg, ink, border) = match kind {
        ButtonKind::Primary if native_look(th) => (th.accent, th.on_accent, clear),
        ButtonKind::Primary => (th.ink, th.canvas, clear),
        ButtonKind::Secondary => (field_fill(th), th.ink, th.line_strong),
        ButtonKind::Ghost => (clear, th.ink_muted, clear),
        ButtonKind::Danger => {
            let (fill, ink) = danger_colors(th);
            (fill, ink, clear)
        }
    };
    let solid = matches!(kind, ButtonKind::Primary | ButtonKind::Danger);
    let shadow = if kind == ButtonKind::Secondary { control_shadow(th) } else { Vec::new() };
    let base = ButtonPaint { bg, ink, border, opacity: 1.0, shadow };
    match state {
        ButtonState::Default => base,
        ButtonState::Disabled => ButtonPaint { opacity: Spec::DISABLED, ..base },
        ButtonState::Loading => ButtonPaint { opacity: 0.7, ..base },
        ButtonState::Hover if solid => ButtonPaint { bg: bg.opacity(Spec::PRIMARY_HOVER), ..base },
        ButtonState::Hover => ButtonPaint { bg: th.hover, ink: th.ink, ..base },
        ButtonState::Pressed if solid => ButtonPaint { bg: bg.opacity(0.8), ..base },
        ButtonState::Pressed => ButtonPaint { bg: th.fill_strong, ink: th.ink, ..base },
        ButtonState::FocusVisible => ButtonPaint { border: th.focus, shadow: focus_ring(th), ..base },
    }
}

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    name: SharedString,
    kind: ButtonKind,
    size: ButtonSize,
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
        Button { name: name.into(), kind: ButtonKind::Secondary, size: ButtonSize::Md, glyph: None, a11y: label.clone(), label: Some(label), disabled: false, loading: false, feedback: Feedback::IDLE, focus: None, on_click: None }
    }

    pub fn icon_only(name: impl Into<SharedString>, glyph: Icon, a11y_label: impl Into<SharedString>) -> Button {
        Button { name: name.into(), kind: ButtonKind::Ghost, size: ButtonSize::Xs, glyph: Some(glyph), label: None, a11y: a11y_label.into(), disabled: false, loading: false, feedback: Feedback::IDLE, focus: None, on_click: None }
    }

    pub fn kind(mut self, kind: ButtonKind) -> Button {
        self.kind = kind;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Button {
        self.size = size;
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
        let (icon_only, size) = (self.label.is_none(), self.size);
        let fb = self.feedback;
        let held = (fb.holds_width() && !icon_only).then(|| idle_width(size, self.label.as_ref().map_or(Size::NONE, |l| text_width(window, l, size.text())), self.glyph.is_some()));
        let spin = self.loading || fb.spinner();
        let label_hidden = fb.spinner() && !self.loading && self.glyph.is_none() && !icon_only;
        let name = e2e_id("button", &self.name);
        let mut d = frame(size, &p, icon_only, self.glyph.is_some(), cx).id(name.clone()).debug_selector(|| name.to_string()).when_some(held, |d, w| d.w(w).overflow_hidden());
        if let Some(f) = &self.focus {
            d = d.track_focus(f);
        }
        if live {
            d = d.cursor_pointer().hover(move |s| s.bg(hover.bg).text_color(hover.ink)).active(move |s| s.bg(pressed.bg).text_color(pressed.ink));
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
            d = d.child(icon(g, Tone::Tertiary, cx).size(size.icon()).text_color(p.ink));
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
                assert_eq!((dis.bg, dis.ink), (d.bg, d.ink));
                assert_eq!(d.border.a == 0.0, kind != ButtonKind::Secondary);
                assert_eq!(dis.opacity, 0.5);
                assert_eq!(paint(kind, ButtonState::FocusVisible, &th).border, th.focus);
                assert!(paint(kind, ButtonState::Loading, &th).opacity < 1.0);
            }
        }
    }

    #[test]
    fn solid_buttons_stay_readable_on_every_theme() {
        for id in ThemeId::ALL {
            let th = Theme::load(id);
            for kind in [ButtonKind::Primary, ButtonKind::Danger] {
                let p = paint(kind, ButtonState::Default, &th);
                let got = contrast_ratio(p.ink, p.bg);
                assert!(got >= TEXT_CONTRAST, "{} {kind:?} {got}", id.as_str());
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
        let plain = idle_width(ButtonSize::Md, label, false);
        assert_eq!(plain, Space::XL * 2.0 + Size::HAIRLINE * 2.0 + label);
        assert_eq!(idle_width(ButtonSize::Md, label, true), Space::LG * 2.0 + Size::HAIRLINE * 2.0 + gpui::px(16.0) + Space::SM + label);
    }
}
