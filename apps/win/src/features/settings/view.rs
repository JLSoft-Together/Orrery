use super::pages::{AboutInfo, SettingsPage, ShortcutItem};
use crate::ui::i18n::{set_locale, t};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::{ThemeId, set_theme, theme};
use crate::ui::tokens::{Size, Space};
use crate::vm::launch::LaunchAgent;
use crate::vm::prefs::{FONT_MAX, FONT_MIN};
use crate::vm::prefs_store;
use gpui::{App, Context, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*};
use ui_base::i18n::Locale;

pub struct SettingsView {
    focus: FocusHandle,
    pub(super) page: SettingsPage,
    pub(super) shortcuts: Vec<ShortcutItem>,
    pub(super) about: AboutInfo,
}

impl Focusable for SettingsView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

pub fn locale_id(l: Locale) -> &'static str {
    match l {
        Locale::Vi => "vi",
        _ => "en",
    }
}

pub fn apply_theme(id: ThemeId, cx: &mut App) {
    set_theme(id, cx);
    prefs_store::update(cx, |p| p.theme = Some(id.as_str().to_owned()));
}

pub fn apply_locale(l: Locale, cx: &mut App) {
    set_locale(l, cx);
    prefs_store::update(cx, |p| p.locale = Some(locale_id(l).to_owned()));
}

pub fn step_term_size(delta: i8, cx: &mut App) {
    prefs_store::update(cx, |p| p.term_font = p.term_font.saturating_add_signed(delta).clamp(FONT_MIN, FONT_MAX));
    cx.refresh_windows();
}

impl SettingsView {
    pub fn new(page: SettingsPage, shortcuts: Vec<ShortcutItem>, about: AboutInfo, cx: &mut Context<Self>) -> SettingsView {
        SettingsView { focus: cx.focus_handle(), page, shortcuts, about }
    }

    pub fn page(&self) -> SettingsPage {
        self.page
    }

    pub fn set_page(&mut self, page: SettingsPage, cx: &mut Context<Self>) {
        self.page = page;
        cx.notify();
    }

    fn row(label: SharedString, control: impl IntoElement, cx: &App) -> gpui::Div {
        div().flex().items_center().justify_between().gap(Space::XL).min_h(Size::OPTION_COMPACT).child(kit::body(label, cx)).child(control)
    }

    fn theme_row(&self, cx: &mut Context<Self>) -> gpui::Div {
        let cur = theme(cx).id;
        let mut seg = kit::segmented(cx);
        for id in ThemeId::ALL {
            seg = seg.child(
                kit::segment(SharedString::from(format!("set-theme-{}", id.as_str())), t(cx, &format!("theme.{}", id.as_str())), id == cur, cx)
                    .on_click(cx.listener(move |_, _, _, cx| apply_theme(id, cx))),
            );
        }
        Self::row(t(cx, "settings.theme"), seg, cx)
    }

    fn locale_row(&self, cx: &mut Context<Self>) -> gpui::Div {
        let cur = cx.global::<crate::ui::i18n::I18n>().locale();
        let mut seg = kit::segmented(cx);
        for (l, key) in [(Locale::En, "locale.en"), (Locale::Vi, "locale.vi")] {
            seg = seg.child(
                kit::segment(SharedString::from(format!("set-lang-{}", locale_id(l))), t(cx, key), l == cur, cx).on_click(cx.listener(move |_, _, _, cx| apply_locale(l, cx))),
            );
        }
        Self::row(t(cx, "settings.language"), seg, cx)
    }

    fn font_row(&self, cx: &mut Context<Self>) -> gpui::Div {
        let size = prefs_store::get(cx).term_font;
        let ctl = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .child(kit::icon_button("set-font-down", Icon::Minus, cx).on_click(cx.listener(|_, _, _, cx| step_term_size(-1, cx))))
            .child(kit::mono(SharedString::from(size.to_string()), Tone::Primary, cx).w(Size::STEP).text_center())
            .child(kit::icon_button("set-font-up", Icon::Plus, cx).on_click(cx.listener(|_, _, _, cx| step_term_size(1, cx))));
        Self::row(t(cx, "settings.termFont"), ctl, cx)
    }

    fn agent_row(&self, cx: &mut Context<Self>) -> gpui::Div {
        let cur = prefs_store::get(cx).default_agent;
        let mut seg = kit::segmented(cx);
        for a in LaunchAgent::ALL {
            seg = seg.child(kit::segment(SharedString::from(format!("set-agent-{}", a.id())), t(cx, a.key()), a == cur, cx).on_click(cx.listener(move |_, _, _, cx| {
                prefs_store::update(cx, |p| {
                    p.default_agent = a;
                    p.last_agent = None;
                });
                cx.refresh_windows();
            })));
        }
        Self::row(t(cx, "settings.defaultAgent"), seg, cx)
    }

    fn notify_row(&self, cx: &mut Context<Self>) -> gpui::Div {
        let on = prefs_store::get(cx).notifications;
        let seg = kit::segmented(cx)
            .child(kit::segment("set-notify-on", t(cx, "settings.on"), on, cx).on_click(cx.listener(|_, _, _, cx| {
                prefs_store::update(cx, |p| p.notifications = true);
                cx.refresh_windows();
            })))
            .child(kit::segment("set-notify-off", t(cx, "settings.off"), !on, cx).on_click(cx.listener(|_, _, _, cx| {
                prefs_store::update(cx, |p| p.notifications = false);
                cx.refresh_windows();
            })));
        Self::row(t(cx, "settings.notifications"), seg, cx)
    }
}

impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let group = |title: SharedString, rows: Vec<gpui::Div>, cx: &App| {
            let mut card = kit::card(None, cx).gap(Space::XS);
            for r in rows {
                card = card.child(r);
            }
            kit::field_group(title, card, cx)
        };
        let content: gpui::AnyElement = match self.page {
            SettingsPage::General => {
                let look = vec![self.theme_row(cx), self.locale_row(cx)];
                let term = vec![self.font_row(cx)];
                let sess = vec![self.agent_row(cx), self.notify_row(cx)];
                div()
                    .flex()
                    .flex_col()
                    .gap(Space::XXL)
                    .child(group(t(cx, "settings.appearance"), look, cx))
                    .child(group(t(cx, "settings.terminal"), term, cx))
                    .child(group(t(cx, "settings.sessions"), sess, cx))
                    .into_any_element()
            }
            SettingsPage::Shortcuts => self.shortcuts_page(cx),
            SettingsPage::Accounts => self.accounts_page(cx),
            SettingsPage::About => self.about_page(cx),
        };
        let nav = self.nav(cx);
        kit::canvas_fill(cx)
            .id("settings")
            .key_context("Settings")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|_, ev: &KeyDownEvent, window, _| {
                if ev.keystroke.key == "escape" {
                    window.remove_window();
                }
            }))
            .flex()
            .flex_col()
            .child(kit::page_header(Icon::Gear, t(cx, "settings.title"), cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(nav)
                    .child(div().id("settings-body").flex_1().min_w_0().h_full().overflow_y_scroll().p(Space::X3L).flex().flex_col().child(content)),
            )
    }
}
