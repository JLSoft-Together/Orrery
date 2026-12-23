mod about;
mod general;
mod notify;
mod reminders;
pub(super) mod rows;
mod workspace;

use super::view::SettingsView;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::parts::SettingsPage as S;
use crate::ui::tokens::{Size, Space};
use gpui::{AnyElement, Context, div, prelude::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsPage {
    General,
    Appearance,
    Workspace,
    Notify,
    Telegram,
    Remote,
    Devices,
    Accounts,
    Integrations,
    Data,
    About,
    Shortcuts,
}

impl SettingsPage {
    pub const ALL: [SettingsPage; 12] = [
        SettingsPage::General,
        SettingsPage::Appearance,
        SettingsPage::Workspace,
        SettingsPage::Notify,
        SettingsPage::Telegram,
        SettingsPage::Remote,
        SettingsPage::Devices,
        SettingsPage::Accounts,
        SettingsPage::Integrations,
        SettingsPage::Data,
        SettingsPage::About,
        SettingsPage::Shortcuts,
    ];

    pub fn id(self) -> &'static str {
        crate::vm::settings_reg::PAGES[SettingsPage::ALL.iter().position(|p| *p == self).unwrap_or(0)]
    }

    pub fn parse(s: &str) -> Option<SettingsPage> {
        let id = crate::vm::settings_reg::resolve(s)?;
        SettingsPage::ALL.into_iter().find(|p| p.id() == id)
    }

    pub(super) fn key(self) -> &'static str {
        match self {
            SettingsPage::General => "settings.page.general",
            SettingsPage::Appearance => "set.page.appearance",
            SettingsPage::Workspace => "set.page.workspace",
            SettingsPage::Notify => "set.page.notify",
            SettingsPage::Telegram => "k1.card.tele.title",
            SettingsPage::Remote => "set.page.remote",
            SettingsPage::Devices => "set.page.devices",
            SettingsPage::Accounts => "settings.page.accounts",
            SettingsPage::Integrations => "set.page.integrations",
            SettingsPage::Data => "set.page.data",
            SettingsPage::About => "settings.page.about",
            SettingsPage::Shortcuts => "settings.page.shortcuts",
        }
    }

    fn icon(self) -> Icon {
        match self {
            SettingsPage::General => Icon::Gear,
            SettingsPage::Appearance => Icon::Theme,
            SettingsPage::Workspace => Icon::Layout,
            SettingsPage::Notify => Icon::Bell,
            SettingsPage::Telegram => Icon::Telegram,
            SettingsPage::Remote => Icon::Phone,
            SettingsPage::Devices => Icon::Device,
            SettingsPage::Accounts => Icon::Account,
            SettingsPage::Integrations => Icon::Plug,
            SettingsPage::Data => Icon::Disk,
            SettingsPage::About => Icon::Info,
            SettingsPage::Shortcuts => Icon::Keyboard,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutItem {
    pub key: String,
    pub keys: String,
    pub scope: &'static str,
    pub id: Option<String>,
    pub changed: bool,
    pub missing: bool,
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
        let mut col = kit::sidebar(cx).w(Size::SETTINGS_NAV).flex_none().h_full().flex().flex_col().gap(Space::XXS).p(Space::MD).child(self.search_box(cx));
        for (heading, pages) in super::page_tabs::NAV {
            let ink = crate::ui::theme::theme(cx).ink_muted;
            col = col.child(div().pt(Space::LG).pb(Space::XS).px(S::NAV_PAD_X).text_size(S::NAV_GROUP_TEXT).text_color(ink).child(t(cx, heading)));
            for p in pages.iter().copied() {
                let locked = self.nav_locked(p);
                col = col.child(
                    kit::row(&format!("settings-page-{}", p.id()), t(cx, p.key()), p == self.page, cx)
                        .min_h(S::NAV_MIN_H)
                        .rounded(S::NAV_RADIUS)
                        .px(S::NAV_PAD_X)
                        .py(S::NAV_PAD_Y)
                        .text_size(S::NAV_TEXT)
                        .line_height(S::NAV_LINE)
                        .when(p == self.page, |d| d.font_weight(gpui::FontWeight::MEDIUM).debug_selector(|| "set-nav-active".into()))
                        .when(locked, |d| d.opacity(0.5))
                        .child(kit::icon(p.icon(), Tone::Tertiary, cx).size(S::NAV_ICON))
                        .child(kit::truncate(t(cx, p.key())))
                        .on_click(cx.listener(move |this, _, _, cx| this.set_page(p, cx))),
                );
            }
        }
        col.id("settings-nav").overflow_y_scroll().into_any_element()
    }

    pub(super) fn shortcut_flat(&self) -> Vec<Flat> {
        let mut out = Vec::with_capacity(self.shortcuts.len() + 8);
        let mut prev = None;
        for (ix, r) in self.shortcuts.iter().enumerate() {
            if prev != Some(r.scope) {
                out.push(Flat::Head(r.scope));
                prev = Some(r.scope);
            }
            out.push(Flat::Item(ix));
        }
        out
    }

}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Flat {
    Head(&'static str),
    Item(usize),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_parse() {
        for p in SettingsPage::ALL {
            assert_eq!(SettingsPage::parse(p.id()), Some(p));
        }
        assert_eq!(SettingsPage::parse("x"), None);
        assert_eq!(SettingsPage::parse("telegram"), Some(SettingsPage::Telegram));
        assert_eq!(SettingsPage::parse("github"), Some(SettingsPage::Integrations));
    }
}
