use super::data::{Then, card_of, state_line};
use super::view::SettingsView;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, OptionSpec};
use crate::ui::theme::{ThemeId, theme};
use crate::ui::tokens::Space;
use crate::vm::prefs::RailMode;
use crate::vm::prefs_store;
use gpui::{AnyElement, App, Context, Div, IntoElement, SharedString, div, prelude::*};
use serde_json::{Value, json};

pub const AWAKE_MODES: [&str; 3] = ["off", "running", "plugged"];

impl SettingsView {
    fn group(title: SharedString, rows: Vec<Div>, cx: &App) -> Div {
        crate::features::settings::look::field(title, card_of(rows, cx), cx)
    }

    fn login_row(&self, cx: &mut Context<Self>) -> Div {
        let load = self.data("ccm:login-item");
        let on = load.ready().and_then(Value::as_bool);
        let ctl: AnyElement = match on {
            Some(on) => kit::switch("set-login", on, self.busy.is_none(), cx)
                .on_click(cx.listener(move |this, _, _, cx| this.act("ccm:login-item", vec![json!(!on)], Then::Store("ccm:login-item"), cx)))
                .into_any_element(),
            None => match state_line(load, cx) {
                Some(s) => s.into_any_element(),
                None => kit::caption(t(cx, "set.general.loginNa"), cx).into_any_element(),
            },
        };
        self.flash_row("loginItem", kit::setting_row(t(cx, "set.general.login"), Some(t(cx, "set.general.loginHint")), ctl, cx), cx)
    }

    fn awake_row(&self, cx: &mut Context<Self>) -> Div {
        let cur = self.value("ccm:awake-state").and_then(|v| v.get("mode")).and_then(Value::as_str).unwrap_or("").to_owned();
        let mut seg = kit::segmented(cx);
        for m in AWAKE_MODES {
            seg = seg.child(
                kit::segment(SharedString::from(format!("set-awake-{m}")), t(cx, &format!("set.general.awake.{m}")), cur == m, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.act("ccm:awake-mode", vec![json!(m)], Then::Store("ccm:awake-state"), cx))),
            );
        }
        let holding = self.value("ccm:awake-state").is_some_and(|v| v.get("holding") == Some(&Value::Bool(true)));
        let hint = t(cx, if holding { "set.general.awakeHolding" } else { "set.general.awakeHint" });
        self.flash_row("awake", kit::setting_row(t(cx, "set.general.awake"), Some(hint), seg, cx), cx)
    }

    pub(super) fn general_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let lang = self.flash_row("language", self.locale_row(cx), cx);
        let agent = self.flash_row("defaultAgent", self.agent_row(cx), cx);
        let (login, awake) = (self.login_row(cx), self.awake_row(cx));
        let app = self.general_app_rows(lang, cx);
        let sys = self.general_system_rows(login, awake, cx);
        div()
            .flex()
            .flex_col()
            .gap(crate::ui::tokens::parts::SettingsPage::GROUP_GAP)
            .child(Self::group(t(cx, "set.general.app"), app, cx))
            .child(Self::group(t(cx, "settings.sessions"), vec![agent], cx))
            .child(Self::group(t(cx, "set.general.system"), sys, cx))
            .into_any_element()
    }

    fn theme_cards(&self, cx: &mut Context<Self>) -> Div {
        let cur = theme(cx).id;
        let mut grid = div().flex().flex_wrap().gap(Space::MD);
        for id in ThemeId::ALL {
            let spec = OptionSpec {
                title: crate::ui::theme::theme_label(id, cx),
                subtitle: id.is_core().then(|| t(cx, &format!("set.theme.{}", id.as_str()))),
                selected: id == cur,
                disabled: false,
                compact: false,
            };
            let mark = kit::mark(kit::e2e_id("button", &format!("settings-theme-{}", id.as_str())), "button").label(spec.title.clone());
            grid = grid.child(
                kit::option_card(SharedString::from(format!("settings-theme-{}", id.as_str())), spec, Some(Icon::Theme), None, cx)
                    .children(mark)
                    .w(crate::ui::tokens::Size::COL_LG)
                    .on_click(cx.listener(move |_, _, _, cx| super::apply_theme(id, cx))),
            );
        }
        grid
    }

    fn rail_row(&self, cx: &mut Context<Self>) -> Div {
        let cur = prefs_store::get(cx).rail_mode;
        let mut seg = kit::segmented(cx);
        for m in [RailMode::Full, RailMode::Compact, RailMode::Icons] {
            seg = seg.child(kit::segment(SharedString::from(format!("set-rail-{}", m.key())), t(cx, m.key()), m == cur, cx).on_click(cx.listener(move |_, _, _, cx| {
                prefs_store::update(cx, |p| p.rail_mode = m);
                cx.refresh_windows();
            })));
        }
        self.flash_row("density", kit::setting_row(t(cx, "set.appearance.rail"), None, seg, cx), cx)
    }

    pub(super) fn appearance_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.flash_row("theme", crate::features::settings::look::group(t(cx, "settings.theme"), cx).child(self.theme_cards(cx)), cx);
        let font = self.flash_row("termFont", self.font_row(cx), cx);
        let rail = self.rail_row(cx);
        div()
            .flex()
            .flex_col()
            .gap(crate::ui::tokens::parts::SettingsPage::GROUP_GAP)
            .child(theme)
            .child(self.custom_theme_group(cx))
            .child(Self::group(t(cx, "settings.terminal"), vec![font], cx))
            .child(Self::group(t(cx, "set.appearance.layout"), vec![rail], cx))
            .child(kit::caption(t(cx, "set.appearance.more"), cx))
            .into_any_element()
    }
}
