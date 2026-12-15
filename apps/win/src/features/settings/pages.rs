use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::{Size, Space};
use gpui::{AnyElement, App, Context, SharedString, div, prelude::*, uniform_list};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsPage {
    General,
    Shortcuts,
    Accounts,
    About,
}

impl SettingsPage {
    pub const ALL: [SettingsPage; 4] = [SettingsPage::General, SettingsPage::Shortcuts, SettingsPage::Accounts, SettingsPage::About];

    pub fn parse(s: &str) -> Option<SettingsPage> {
        match s {
            "general" => Some(SettingsPage::General),
            "shortcuts" => Some(SettingsPage::Shortcuts),
            "accounts" => Some(SettingsPage::Accounts),
            "about" => Some(SettingsPage::About),
            _ => None,
        }
    }

    fn key(self) -> &'static str {
        match self {
            SettingsPage::General => "settings.page.general",
            SettingsPage::Shortcuts => "settings.page.shortcuts",
            SettingsPage::Accounts => "settings.page.accounts",
            SettingsPage::About => "settings.page.about",
        }
    }

    fn icon(self) -> Icon {
        match self {
            SettingsPage::General => Icon::Gear,
            SettingsPage::Shortcuts => Icon::Keyboard,
            SettingsPage::Accounts => Icon::Account,
            SettingsPage::About => Icon::Info,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutItem {
    pub key: String,
    pub keys: String,
    pub scope: &'static str,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AboutInfo {
    pub version: String,
    pub build: String,
    pub prefs_dir: Option<String>,
    pub gpui: String,
}

impl SettingsView {
    pub(super) fn nav(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut col = kit::sidebar(cx).w(Size::SETTINGS_NAV).flex_none().h_full().flex().flex_col().gap(Space::XXS).p(Space::SM);
        for p in SettingsPage::ALL {
            col = col.child(
                kit::list_row(SharedString::from(format!("set-page-{}", p.key())), p == self.page, cx)
                    .child(kit::icon(p.icon(), Tone::Tertiary, cx))
                    .child(kit::truncate(t(cx, p.key())))
                    .on_click(cx.listener(move |this, _, _, cx| this.set_page(p, cx))),
            );
        }
        col.into_any_element()
    }

    fn shortcut_rows(&self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        range
            .filter_map(|ix| self.shortcuts.get(ix).map(|r| (ix, r.clone())))
            .map(|(ix, r)| {
                let prev = ix.checked_sub(1).and_then(|i| self.shortcuts.get(i)).map(|p| p.scope);
                let head = (prev != Some(r.scope)).then(|| kit::menu_section(t(cx, r.scope), cx));
                div()
                    .id(("set-key", ix))
                    .flex()
                    .flex_col()
                    .children(head)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(Space::MD)
                            .h(Size::OPTION_COMPACT)
                            .px(Space::MD)
                            .child(kit::body(t(cx, &r.key), cx).flex_1().min_w_0())
                            .child(div().w(Size::KEYS_W).flex().justify_end().child(kit::kbd(SharedString::from(r.keys.clone()), cx))),
                    )
                    .into_any_element()
            })
            .collect()
    }

    pub(super) fn shortcuts_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let list = uniform_list("set-keys", self.shortcuts.len(), cx.processor(|this, r: Range<usize>, _, cx| this.shortcut_rows(r, cx))).flex_1().min_h_0();
        div().size_full().flex().flex_col().gap(Space::SM).child(kit::caption(t(cx, "settings.shortcuts.hint"), cx)).child(list).into_any_element()
    }

    pub(super) fn accounts_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut col = div().flex().flex_col().gap(Space::XXL).child(kit::caption(t(cx, "settings.accounts.note"), cx));
        for (agent, key) in [("claude", "settings.accounts.claude"), ("codex", "settings.accounts.codex")] {
            let add = kit::button(SharedString::from(format!("set-acc-add-{agent}")), Some(Icon::Plus), t(cx, "settings.accounts.add"), kit::ButtonKind::Secondary, false, cx)
                .tooltip(kit::tip(t(cx, "settings.accounts.later")));
            let card = kit::card(None, cx)
                .gap(Space::XS)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(Space::MD)
                        .min_h(Size::OPTION_COMPACT)
                        .child(kit::icon(Icon::Account, Tone::Secondary, cx))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(kit::body(t(cx, "settings.accounts.thisMachine"), cx))
                                .child(kit::caption(t(cx, "settings.accounts.thisMachine.detail"), cx)),
                        )
                        .child(kit::tag(t(cx, "settings.accounts.active"), cx)),
                )
                .child(div().flex().justify_end().child(add));
            col = col.child(kit::field_group(t(cx, key), card, cx));
        }
        col.into_any_element()
    }

    pub(super) fn about_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let a = &self.about;
        let row = |label: SharedString, value: String, cx: &App| {
            div().flex().items_center().justify_between().gap(Space::XL).min_h(Size::OPTION_COMPACT).child(kit::body(label, cx)).child(kit::mono(
                SharedString::from(value),
                Tone::Secondary,
                cx,
            ))
        };
        let info = kit::card(None, cx)
            .gap(Space::XS)
            .child(row(t(cx, "settings.about.version"), a.version.clone(), cx))
            .child(row(t(cx, "settings.about.build"), a.build.clone(), cx))
            .child(row(t(cx, "settings.about.gpui"), a.gpui.clone(), cx))
            .child(row(t(cx, "settings.about.prefs"), a.prefs_dir.clone().unwrap_or_else(|| t(cx, "settings.about.memory").to_string()), cx));
        let help = kit::card(None, cx)
            .gap(Space::SM)
            .child(kit::body(t(cx, "settings.help.palette"), cx))
            .child(kit::body(t(cx, "settings.help.jump"), cx))
            .child(kit::body(t(cx, "settings.help.inbox"), cx))
            .child(kit::caption(t(cx, "settings.help.license"), cx));
        div()
            .flex()
            .flex_col()
            .gap(Space::XXL)
            .child(kit::heading(t_args(cx, "settings.about.title", &[("version", a.version.clone())]), cx))
            .child(kit::field_group(t(cx, "settings.about.app"), info, cx))
            .child(kit::field_group(t(cx, "settings.help.title"), help, cx))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_parse() {
        for p in SettingsPage::ALL {
            let id = p.key().rsplit('.').next().unwrap_or_default();
            assert_eq!(SettingsPage::parse(id), Some(p));
        }
        assert_eq!(SettingsPage::parse("x"), None);
    }
}
