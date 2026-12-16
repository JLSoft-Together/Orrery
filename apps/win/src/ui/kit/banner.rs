use super::button::Button;
use super::controls::ButtonKind;
use super::e2e::{e2e_id, e2e_part};
use super::list_row::ATTENTION_TINT;
use super::text::{Tone, icon};
use crate::ui::icons::Icon;
use crate::ui::theme::{Theme, hsla_of, mix, theme};
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Size, Space, Type};
use gpui::{App, Hsla, IntoElement, RenderOnce, SharedString, Window, div, prelude::*};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BannerKind {
    Info,
    Warning,
    Error,
}

impl BannerKind {
    pub const ALL: [BannerKind; 3] = [BannerKind::Info, BannerKind::Warning, BannerKind::Error];

    pub fn role(self) -> &'static str {
        match self {
            BannerKind::Error => "alert",
            _ => "status",
        }
    }

    pub fn glyph(self) -> Icon {
        match self {
            BannerKind::Info => Icon::Info,
            BannerKind::Warning => Icon::Waiting,
            BannerKind::Error => Icon::Error,
        }
    }

    pub fn color(self, th: &Theme) -> Hsla {
        match self {
            BannerKind::Info => th.accent,
            BannerKind::Warning => hsla_of(th.tokens.warning),
            BannerKind::Error => th.error,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BannerModel {
    pub kind: BannerKind,
    pub dismissible: bool,
    pub dismissed: bool,
}

impl BannerModel {
    pub fn new(kind: BannerKind, dismissible: bool) -> BannerModel {
        BannerModel { kind, dismissible, dismissed: false }
    }

    pub fn dismiss(&mut self) -> bool {
        let ok = self.dismissible && !self.dismissed;
        if ok {
            self.dismissed = true;
        }
        ok
    }

    pub fn visible(&self) -> bool {
        !self.dismissed
    }
}

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Banner {
    name: SharedString,
    model: BannerModel,
    text: SharedString,
    action: Option<(SharedString, Handler)>,
    on_dismiss: Option<Handler>,
}

impl Banner {
    pub fn new(name: impl Into<SharedString>, model: BannerModel, text: impl Into<SharedString>) -> Banner {
        Banner { name: name.into(), model, text: text.into(), action: None, on_dismiss: None }
    }

    pub fn action(mut self, label: impl Into<SharedString>, f: impl Fn(&mut Window, &mut App) + 'static) -> Banner {
        self.action = Some((label.into(), Rc::new(f)));
        self
    }

    pub fn on_dismiss(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Banner {
        self.on_dismiss = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Banner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let c = self.model.kind.color(&th);
        let mut d = div()
            .id(e2e_id("banner", &self.name))
            .min_h(Size::BANNER)
            .flex_none()
            .flex()
            .items_center()
            .gap(Space::MD)
            .px(Space::XL)
            .py(Space::XS)
            .rounded(shape::radius(Corner::Control, cx))
            .border_1()
            .border_color(mix(th.line, c, 0.5))
            .bg(mix(th.surface, c, ATTENTION_TINT))
            .text_size(Type::SM)
            .text_color(th.ink)
            .child(icon(self.model.kind.glyph(), Tone::Primary, cx).text_color(c))
            .child(div().flex_1().min_w_0().child(self.text));
        if let Some((label, h)) = self.action {
            d = d.child(Button::new(format!("banner.{}.action", self.name), label).kind(ButtonKind::Ghost).on_click(move |window, cx| h(window, cx)));
        }
        if let (true, Some(h)) = (self.model.dismissible, self.on_dismiss) {
            d = d.child(div().id(e2e_part("banner", &self.name, "close")).size(Size::KBD).flex().items_center().justify_center().cursor_pointer().on_click(move |_, window, cx| h(window, cx)).child(icon(
                Icon::Close,
                Tone::Tertiary,
                cx,
            )));
        }
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::ThemeId;

    #[test]
    fn error_is_alert_others_status() {
        assert_eq!(BannerKind::Error.role(), "alert");
        assert_eq!(BannerKind::Info.role(), "status");
        assert_eq!(BannerKind::Warning.role(), "status");
    }

    #[test]
    fn dismiss_only_when_allowed_once() {
        let mut m = BannerModel::new(BannerKind::Info, true);
        assert!(m.visible() && m.dismiss() && !m.visible() && !m.dismiss());
        let mut p = BannerModel::new(BannerKind::Error, false);
        assert!(!p.dismiss() && p.visible());
    }

    #[test]
    fn three_kinds_have_distinct_icons_and_colors() {
        let th = Theme::load(ThemeId::Galaxy);
        let g: Vec<_> = BannerKind::ALL.iter().map(|k| k.glyph()).collect();
        assert!(g[0] != g[1] && g[1] != g[2] && g[0] != g[2]);
        let c: Vec<_> = BannerKind::ALL.iter().map(|k| k.color(&th)).collect();
        assert!(c[0] != c[1] && c[1] != c[2]);
    }
}
