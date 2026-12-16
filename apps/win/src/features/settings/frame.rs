use super::pages::SettingsPage;
use super::registry::{lock_of, load_page};
use super::view::SettingsView;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, e2e_id, mark};
use crate::ui::tokens::Space;
use crate::vm::prefs_store;
use crate::vm::route_gate::{NATIVE_ROUTES, gate_open, set_force_web};
use core_vm::settings::PageLock;
use gpui::{AnyElement, App, Context, Div, IntoElement, SharedString, div, prelude::*};

impl SettingsView {
    pub fn remembered_page(cx: &App) -> SettingsPage {
        load_page(prefs_store::get(cx).settings_page.as_deref(), &super::registry::win_env())
    }

    pub(super) fn remember_page(&self, cx: &mut Context<Self>) {
        let id = self.page.id().to_owned();
        prefs_store::update(cx, |p| p.settings_page = Some(id));
    }

    pub fn lock(&self) -> Option<PageLock> {
        lock_of(self.page, &self.env)
    }

    pub(super) fn nav_locked(&self, p: SettingsPage) -> bool {
        lock_of(p, &self.env).is_some()
    }

    pub(super) fn header_bar(&self, cx: &mut Context<Self>) -> Div {
        let on = prefs_store::get(cx).notifications;
        let node = mark(e2e_id("switch", "settings-notifications"), "switch").value(if on { "on" } else { "off" });
        let sw = kit::switch("settings-notifications", on, true, cx).children(node).on_click(cx.listener(move |_, _, _, cx| {
            prefs_store::update(cx, |p| p.notifications = !on);
            cx.refresh_windows();
        }));
        div()
            .flex()
            .items_center()
            .justify_end()
            .gap(Space::MD)
            .px(Space::XXL)
            .py(Space::XS)
            .child(kit::caption(t(cx, "settings.notifications"), cx))
            .child(sw)
    }

    pub(super) fn locked_view(&self, lock: PageLock, cx: &mut Context<Self>) -> AnyElement {
        let target = SettingsPage::parse(lock.target).unwrap_or(SettingsPage::General);
        let node = mark(e2e_id("empty", "settings-locked"), "status").label(t(cx, lock.reason_key));
        kit::empty_state(Icon::Info, t(cx, "v117set.lock.title"), t(cx, lock.reason_key), cx)
            .children(node)
            .child(kit::button("settings-locked-open", None, t(cx, lock.action_key), ButtonKind::Secondary, true, cx).on_click(cx.listener(move |this, _, _, cx| this.set_page(target, cx))))
            .into_any_element()
    }

    pub(super) fn force_web_card(&self, cx: &mut Context<Self>) -> Option<Div> {
        if !gate_open() {
            return None;
        }
        let forced = prefs_store::get(cx).force_web.clone();
        let mut rows = Vec::new();
        for route in NATIVE_ROUTES {
            let on = forced.iter().any(|r| r == route);
            let node = mark(e2e_id("switch", &format!("settings-force-web-{route}")), "switch").value(if on { "on" } else { "off" });
            let sw = kit::switch(SharedString::from(format!("settings-force-web-{route}")), on, true, cx).children(node).on_click(cx.listener(move |_, _, _, cx| {
                prefs_store::update(cx, |p| p.force_web = set_force_web(&p.force_web, route, !on));
                cx.refresh_windows();
            }));
            rows.push(kit::setting_row(SharedString::from(route), None, sw, cx));
        }
        Some(kit::field_group(t(cx, "set.preview.title"), super::data::card_of(rows, cx), cx).child(kit::caption(t(cx, "set.preview.hint"), cx)))
    }
}
