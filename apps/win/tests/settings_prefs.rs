use gpui::{TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::settings::{AboutInfo, SettingsPage, SettingsView};
use orrery_win::vm::channels::ChannelHub;
use orrery_win::vm::fixture_channels::sample;
use orrery_win::vm::pref_defs::{DEFS, Kind};
use orrery_win::vm::prefs::{self, Prefs};
use orrery_win::vm::prefs_store::{self, PrefsStore};
use orrery_win::window::main_win::install_globals;
use std::sync::Arc;
use std::time::Duration;

fn open<'a>(cx: &'a mut TestAppContext, dir: &std::path::Path, page: SettingsPage) -> (gpui::Entity<SettingsView>, &'a mut VisualTestContext) {
    let d = dir.to_path_buf();
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(Arc::new(sample())));
        cx.set_global(PrefsStore::load(Some(d)));
    });
    let (view, vcx) = cx.add_window_view(|_, cx| SettingsView::new(page, Vec::new(), AboutInfo::default(), cx));
    vcx.run_until_parked();
    (view, vcx)
}

fn flip(p: &mut Prefs) {
    for d in DEFS {
        match d.kind {
            Kind::Flag(default) => p.set_flag(d.id, !default),
            Kind::Choice(list, default) => p.set_choice(d.id, list.iter().find(|c| **c != default).copied().unwrap_or(default)),
            Kind::Count(list, default) => p.set_count(d.id, list.iter().find(|c| **c != default).copied().unwrap_or(default)),
            Kind::Time(_) => p.set_time(d.id, "05:30"),
        }
    }
}

#[gpui::test]
fn settings_prefs_roundtrip(cx: &mut TestAppContext) {
    let dir = std::env::temp_dir().join(format!("orrery-win-settings-prefs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (set, cx) = open(cx, &dir, SettingsPage::General);
    for page in [SettingsPage::General, SettingsPage::Workspace, SettingsPage::Notify, SettingsPage::About] {
        set.update(cx, |s, cx| s.set_page(page, cx));
        cx.run_until_parked();
        for tab in page.tabs() {
            set.update(cx, |s, cx| s.set_tab(tab.id, cx));
            cx.run_until_parked();
        }
    }
    cx.update(|_, cx| prefs_store::update(cx, flip));
    for page in [SettingsPage::General, SettingsPage::Workspace, SettingsPage::Notify, SettingsPage::About] {
        set.update(cx, |s, cx| s.set_page(page, cx));
        cx.run_until_parked();
        for tab in page.tabs() {
            set.update(cx, |s, cx| s.set_tab(tab.id, cx));
            cx.run_until_parked();
        }
    }
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    let saved = prefs::load_from(&dir);
    let mut want = Prefs::default();
    flip(&mut want);
    for d in DEFS {
        match d.kind {
            Kind::Flag(_) => assert_eq!(saved.flag(d.id), want.flag(d.id), "{}", d.id),
            Kind::Choice(..) => assert_eq!(saved.choice(d.id), want.choice(d.id), "{}", d.id),
            Kind::Count(..) => assert_eq!(saved.count(d.id), want.count(d.id), "{}", d.id),
            Kind::Time(_) => assert_eq!(saved.time(d.id), want.time(d.id), "{}", d.id),
        }
    }
    assert!(!saved.secret_guard && !saved.clash_toast && !saved.notifications);
    let _ = std::fs::remove_dir_all(&dir);
}

#[gpui::test]
fn pages_render_with_every_dependent_row_open(cx: &mut TestAppContext) {
    let dir = std::env::temp_dir().join(format!("orrery-win-settings-open-{}", std::process::id()));
    let (set, cx) = open(cx, &dir, SettingsPage::Workspace);
    cx.update(|_, cx| {
        prefs_store::update(cx, |p| {
            p.set_choice("autoSave", "afterDelay");
            p.set_flag("shell", true);
            p.set_flag("shellDone", true);
            p.set_flag("toast", true);
            p.set_flag("notifyEnable", false);
            p.set_flag("quiet", true);
        })
    });
    for page in [SettingsPage::Workspace, SettingsPage::Notify, SettingsPage::General, SettingsPage::About] {
        set.update(cx, |s, cx| s.set_page(page, cx));
        cx.run_until_parked();
        for tab in page.tabs() {
            set.update(cx, |s, cx| s.set_tab(tab.id, cx));
            cx.run_until_parked();
        }
    }
    let p = cx.update(|_, cx| prefs_store::get(cx).clone());
    assert_eq!(p.choice("autoSave"), "afterDelay");
    assert!(p.flag("quiet") && !p.flag("notifyEnable"));
    let _ = std::fs::remove_dir_all(&dir);
}
