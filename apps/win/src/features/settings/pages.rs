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
    Appearance,
    Workspace,
    Notify,
    Remote,
    Devices,
    Accounts,
    Integrations,
    Data,
    About,
    Shortcuts,
}

impl SettingsPage {
    pub const ALL: [SettingsPage; 11] = [
        SettingsPage::General,
        SettingsPage::Appearance,
        SettingsPage::Workspace,
        SettingsPage::Notify,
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
        let mut col = kit::sidebar(cx).w(Size::SETTINGS_NAV).flex_none().h_full().flex().flex_col().gap(Space::XXS).p(Space::SM).child(self.search_box(cx));
        for p in SettingsPage::ALL {
            let locked = self.nav_locked(p);
            col = col.child(
                kit::list_row(SharedString::from(format!("settings-page-{}", p.id())), p == self.page, cx)
                    .when(locked, |d| d.opacity(0.5))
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

    pub(super) fn about_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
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
            .child(self.update_card(cx))
            .child(kit::field_group(t(cx, "settings.help.title"), help, cx))
            .children(self.force_web_card(cx))
            .into_any_element()
    }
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
        assert_eq!(SettingsPage::parse("telegram"), Some(SettingsPage::Notify));
        assert_eq!(SettingsPage::parse("github"), Some(SettingsPage::Integrations));
    }
}
