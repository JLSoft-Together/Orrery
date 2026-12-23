use super::keymap::{ShortcutRow, conflict_label, is_mac, reinstall, shortcut_rows, shortcut_rows_for, stored};
use super::root::{Page, Root};
use crate::features::extensions::{ExtensionsView, Section};
use crate::features::settings::{AboutInfo, ExtHost, KeyHost, SettingsEvent, SettingsPage, SettingsView, ShortcutItem};
use core_vm::shortcuts::Bindings;
use gpui::{App, AppContext, Context, Entity, Global, Window, WindowHandle};
use std::rc::Rc;

struct SettingsRoute(WindowHandle<Root>);

impl Global for SettingsRoute {}

pub fn about_info() -> AboutInfo {
    AboutInfo {
        version: crate::boot::single::version().to_owned(),
        build: format!("{} {}", if cfg!(debug_assertions) { "debug" } else { "release" }, std::env::consts::ARCH),
        prefs_dir: crate::vm::prefs::dir().map(|d| d.to_string_lossy().into_owned()),
        gpui: "gpui-pre 0.3.16, gpui-kit 0.13.0".to_owned(),
    }
}

fn items_of(mut rows: Vec<ShortcutRow>) -> Vec<ShortcutItem> {
    rows.sort_by_key(|r| r.scope != "keys.scope.app");
    rows.into_iter().map(|r| ShortcutItem { key: r.key, keys: r.keys, scope: r.scope, id: r.id, changed: r.changed, missing: r.missing }).collect()
}

pub fn shortcut_items() -> Vec<ShortcutItem> {
    items_of(shortcut_rows())
}

pub fn shortcut_items_for(b: &Bindings) -> Vec<ShortcutItem> {
    items_of(shortcut_rows_for(b))
}

pub fn key_host() -> KeyHost {
    KeyHost {
        mac: is_mac(),
        items: Rc::new(|cx: &App| shortcut_items_for(&stored(cx))),
        conflict: Rc::new(|id: &str, keys: &[String], cx: &App| conflict_label(&stored(cx), id, keys, is_mac())),
        apply: Rc::new(reinstall),
    }
}

fn ext_host(ext: &Entity<ExtensionsView>) -> ExtHost {
    let (picked, counted) = (ext.clone(), ext.clone());
    ExtHost {
        view: ext.clone().into(),
        select: Rc::new(move |id, cx| picked.update(cx, |e, cx| e.set_section(Section::parse(id), cx))),
        count: Rc::new(move |id, cx| counted.read(cx).count(id)),
    }
}

pub(super) fn bind_route(window: &Window, cx: &mut App) {
    if let Some(h) = window.window_handle().downcast::<Root>() {
        cx.set_global(SettingsRoute(h));
    }
}

pub fn open_settings(cx: &mut App, page: SettingsPage) {
    let Some(h) = cx.try_global::<SettingsRoute>().map(|r| r.0) else { return };
    cx.defer(move |cx| {
        let _ = h.update(cx, |root, window, cx| root.open_settings_page(page, window, cx));
    });
}

impl Root {
    pub fn open_settings_page(&mut self, page: SettingsPage, window: &mut Window, cx: &mut Context<Self>) {
        if self.compact {
            self.set_compact(false, window, cx);
        }
        self.overlay = None;
        if self.page != Page::Settings {
            self.settings_back = self.page;
        }
        let project = self.workspace.read(cx).active_cwd(cx);
        match &self.settings {
            Some((v, _)) => {
                let ext = v.read(cx).integrations_extra().cloned().and_then(|e| e.downcast::<ExtensionsView>().ok());
                if let Some(ext) = ext {
                    ext.update(cx, |e, cx| e.set_project(project, cx));
                }
                v.update(cx, |v, cx| v.set_page(page, cx))
            }
            None => {
                let view = cx.new(|cx| {
                    let mut v = SettingsView::new(page, shortcut_items_for(&stored(cx)), about_info(), cx);
                    v.set_key_host(key_host(), cx);
                    let ext = cx.new(|cx| ExtensionsView::for_project(project, cx));
                    cx.observe(&ext, |_, _, cx| cx.notify()).detach();
                    v.set_integrations_extra(ext_host(&ext), cx);
                    v
                });
                let sub = cx.subscribe_in(&view, window, |this, _, ev: &SettingsEvent, window, cx| match ev {
                    SettingsEvent::Back => this.close_settings(window, cx),
                    SettingsEvent::ShowTour => this.show_tour(window, cx),
                    SettingsEvent::ShowWhatsNew => this.show_whats_new(window, cx),
                    SettingsEvent::PairPhone => this.run_sheet_tool(super::commands::ToolCmd::PairPhone, window, cx),
                    SettingsEvent::PairDevice => this.open_device_tool(crate::features::devices::DeviceTool::Qr, String::new(), String::new(), window, cx),
                });
                view.update(cx, |v, cx| v.watch_focus(window, cx));
                self.settings = Some((view, sub));
            }
        }
        self.show_page(Page::Settings, window, cx);
    }

    pub fn close_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.page == Page::Settings {
            let back = if self.settings_back == Page::Settings { Page::Workspace } else { self.settings_back };
            self.show_page(back, window, cx);
        }
    }
}
