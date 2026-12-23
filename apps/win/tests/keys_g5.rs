use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Entity, TestAppContext, VisualTestContext};
use orrery_win::app::keymap::{is_mac, shortcut_rows_for, stored};
use orrery_win::ui::keymap::{command_keystroke, reaches_terminal};
use orrery_win::app::keymap_cmd::NO_OP;
use orrery_win::features::workspace::layout::MAX_GROUPS;
use orrery_win::app::root::{Page, Root};
use orrery_win::app::settings_win::{open_settings, shortcut_items};
use orrery_win::ui::kit::KeyInput;
use orrery_win::features::settings::{SettingsPage, SettingsView};
use orrery_win::ui::theme::ThemeId;
use orrery_win::vm::prefs_store;
use rail_orca4_support::stage;

fn staged(cx: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    root.update_in(cx, |r, window, cx| r.workspace().clone().update(cx, |w, cx| w.new_shell_in("/work/x", window, cx)));
    cx.run_until_parked();
    (root, cx)
}

fn key(id: &str) -> String {
    command_keystroke(&core_vm::shortcuts::Bindings::default(), id, is_mac()).expect("default chord")
}

fn press(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) {
    if reaches_terminal(&core_vm::shortcuts::Bindings::default(), id, is_mac()) {
        root.update_in(cx, |r, window, cx| r.run_cmd(id, window, cx));
    } else {
        cx.simulate_keystrokes(&key(id));
    }
    cx.run_until_parked();
}

fn groups(root: &Entity<Root>, cx: &mut VisualTestContext) -> usize {
    root.read_with(cx, |r, cx| r.workspace().read(cx).layout().groups.len())
}

fn toasts(root: &Entity<Root>, cx: &VisualTestContext) -> Vec<String> {
    root.read_with(cx, |r, _| r.toasts().iter().map(|t| t.input.text.clone()).collect())
}

fn settings(root: &Entity<Root>, cx: &mut VisualTestContext) -> Entity<SettingsView> {
    cx.update(|_, cx| open_settings(cx, SettingsPage::Shortcuts));
    cx.run_until_parked();
    root.read_with(cx, |r, _| r.settings().cloned()).expect("settings view")
}

#[gpui::test]
fn ctrl_alt_g_adds_a_group_until_the_max(cx: &mut TestAppContext) {
    let (root, cx) = staged(cx);
    let start = groups(&root, cx);
    cx.simulate_keystrokes("ctrl-alt-g");
    cx.run_until_parked();
    assert_eq!(groups(&root, cx), start + 1);
    for _ in 0..=MAX_GROUPS {
        cx.simulate_keystrokes("ctrl-alt-g");
        cx.run_until_parked();
    }
    assert_eq!(groups(&root, cx), MAX_GROUPS);
    assert!(!toasts(&root, cx).is_empty(), "max reached tells the owner");
}

#[gpui::test]
fn ctrl_alt_n_toggles_the_notes_dialog(cx: &mut TestAppContext) {
    let (root, cx) = staged(cx);
    cx.simulate_keystrokes("ctrl-alt-n");
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), Some("notes"));
    cx.simulate_keystrokes("ctrl-alt-n");
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), None);
}

#[gpui::test]
fn alt_shift_e_opens_recent_files(cx: &mut TestAppContext) {
    let (root, cx) = staged(cx);
    cx.simulate_keystrokes(&key("wsRecent"));
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |r, _| r.dialog_id()), Some(orrery_win::features::quickopen::ID));
}

#[gpui::test]
fn nav_keys_walk_the_visited_files(cx: &mut TestAppContext) {
    let (root, cx) = staged(cx);
    let ws = root.read_with(cx, |r, _| r.workspace().clone());
    for (p, l) in [("/r/a.rs", 3u32), ("/r/b.rs", 40), ("/r/c.rs", 90)] {
        ws.update_in(cx, |w, window, cx| w.open_file("/r", p, Some(l), window, cx));
        cx.run_until_parked();
    }
    let path = |cx: &mut VisualTestContext| ws.read_with(cx, |w, cx| w.active_location(cx).map(|x| x.0.replace('\\', "/")));
    assert_eq!(path(cx).as_deref(), Some("/r/c.rs"));
    cx.simulate_keystrokes(&key("wsNavBack"));
    cx.run_until_parked();
    assert_eq!(path(cx).as_deref(), Some("/r/b.rs"));
    cx.simulate_keystrokes(&key("wsNavForward"));
    cx.run_until_parked();
    assert_eq!(path(cx).as_deref(), Some("/r/c.rs"));
}

#[gpui::test]
fn nav_without_history_and_unbuilt_commands_toast_instead_of_staying_silent(cx: &mut TestAppContext) {
    let (root, cx) = staged(cx);
    press(&root, cx, "wsNavBack");
    let first = toasts(&root, cx);
    assert_eq!(first.len(), 1);
    root.update_in(cx, |r, window, cx| r.run_cmd("wsBookmark", window, cx));
    cx.run_until_parked();
    assert_eq!(toasts(&root, cx).len(), 1);
    assert_ne!(toasts(&root, cx), first);
}

#[gpui::test]
fn jump_source_and_show_diff_explain_what_is_missing(cx: &mut TestAppContext) {
    let (root, cx) = staged(cx);
    cx.simulate_keystrokes("f4");
    cx.run_until_parked();
    let first = toasts(&root, cx);
    assert_eq!(first.len(), 1);
    root.update_in(cx, |r, window, cx| r.run_cmd("wsShowDiff", window, cx));
    cx.run_until_parked();
    assert_eq!(toasts(&root, cx).len(), 1);
    assert_ne!(toasts(&root, cx), first);
}

#[gpui::test]
fn shortcut_rows_mark_unbuilt_commands_and_only_rebindable_ones_carry_an_id(cx: &mut TestAppContext) {
    let _ = cx;
    let rows = shortcut_rows_for(&core_vm::shortcuts::Bindings::default());
    for id in NO_OP {
        let r = rows.iter().find(|r| r.key == format!("keys.cmd.{id}"));
        if let Some(r) = r {
            assert!(r.missing, "{id}");
        }
    }
    assert!(rows.iter().any(|r| r.id.as_deref() == Some("wsGroupAdd") && !r.missing));
}

fn feed(view: &Entity<SettingsView>, cx: &mut VisualTestContext, key: &str) {
    view.update_in(cx, |v, window, cx| v.feed_key(&KeyInput { key, ctrl: true, alt: true, shift: false, platform: false }, window, cx));
    cx.run_until_parked();
}

fn edit(view: &Entity<SettingsView>, cx: &mut VisualTestContext, id: &str) {
    view.update_in(cx, |v, window, cx| v.start_key_edit(id, window, cx));
    cx.run_until_parked();
}

fn overridden(cx: &mut VisualTestContext, id: &str) -> bool {
    cx.update(|_, cx| stored(cx).is_overridden(id))
}

#[gpui::test]
fn recording_a_key_rebinds_at_once_and_reset_restores_it(cx: &mut TestAppContext) {
    let (root, cx) = staged(cx);
    let view = settings(&root, cx);
    edit(&view, cx, "wsGroupAdd");
    feed(&view, cx, "u");
    assert!(view.read_with(cx, |v, _| v.key_editing().is_none()));
    assert!(overridden(cx, "wsGroupAdd"));
    assert!(cx.update(|_, cx| prefs_store::try_get(cx).and_then(|p| p.shortcuts.clone())).is_some());
    root.update_in(cx, |r, window, cx| r.show_page(Page::Workspace, window, cx));
    cx.run_until_parked();
    let before = groups(&root, cx);
    cx.simulate_keystrokes("ctrl-alt-g");
    cx.run_until_parked();
    assert_eq!(groups(&root, cx), before, "old key is gone");
    cx.simulate_keystrokes("ctrl-alt-u");
    cx.run_until_parked();
    assert_eq!(groups(&root, cx), before + 1, "new key works");
    view.update(cx, |v, cx| v.reset_key("wsGroupAdd", cx));
    assert!(!overridden(cx, "wsGroupAdd"));
    cx.simulate_keystrokes("ctrl-alt-g");
    cx.run_until_parked();
    assert_eq!(groups(&root, cx), before + 2, "default key is back");
}

#[gpui::test]
fn a_taken_key_is_reported_and_not_saved(cx: &mut TestAppContext) {
    let (root, cx) = staged(cx);
    let view = settings(&root, cx);
    edit(&view, cx, "wsGroupAdd");
    feed(&view, cx, "n");
    assert_eq!(view.read_with(cx, |v, _| v.key_editing().map(str::to_owned)).as_deref(), Some("wsGroupAdd"));
    assert!(!overridden(cx, "wsGroupAdd"));
}

#[gpui::test]
fn escape_cancels_recording_first_then_leaves_settings(cx: &mut TestAppContext) {
    let (root, cx) = staged(cx);
    let view = settings(&root, cx);
    let id = shortcut_items().into_iter().find_map(|i| i.id).expect("rebindable row");
    edit(&view, cx, &id);
    assert!(view.read_with(cx, |v, _| v.key_editing().is_some()));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| v.key_editing().is_none()));
    assert_eq!(root.read_with(cx, |r, _| r.page()), Page::Settings);
    cx.simulate_keystrokes("escape");
    assert_eq!(root.read_with(cx, |r, _| r.page()), Page::Workspace);
}

#[gpui::test]
fn reset_all_clears_every_override(cx: &mut TestAppContext) {
    let (root, cx) = staged(cx);
    let view = settings(&root, cx);
    for (id, key) in [("wsGroupAdd", "u"), ("wsNotes", "k")] {
        edit(&view, cx, id);
        feed(&view, cx, key);
    }
    assert!(view.read_with(cx, |v, _| v.any_key_changed()));
    view.update(cx, |v, cx| v.reset_all_keys(cx));
    assert!(!view.read_with(cx, |v, _| v.any_key_changed()));
    assert!(cx.update(|_, cx| prefs_store::try_get(cx).and_then(|p| p.shortcuts.clone())).is_none());
}

#[gpui::test]
fn recording_a_row_below_the_fold_scrolls_it_into_view(cx: &mut TestAppContext) {
    let (root, cx) = staged(cx);
    cx.simulate_resize(gpui::size(gpui::px(1100.0), gpui::px(420.0)));
    let view = settings(&root, cx);
    cx.run_until_parked();
    let last = shortcut_items().into_iter().rev().find_map(|i| i.id).expect("rebindable row");
    let ix = view.read_with(cx, |v, _| v.key_row_ix(&last)).expect("row index");
    let sel: &'static str = Box::leak(format!("set-key-{ix}").into_boxed_str());
    assert!(cx.debug_bounds(sel).is_none(), "row starts below the fold");
    edit(&view, cx, &last);
    cx.run_until_parked();
    assert!(cx.debug_bounds(sel).is_some(), "list followed the row");
}

#[gpui::test]
fn every_unbuilt_command_toasts_its_own_name(cx: &mut TestAppContext) {
    let (root, cx) = staged(cx);
    for id in NO_OP {
        let before = toasts(&root, cx);
        root.update_in(cx, |r, window, cx| r.run_cmd(id, window, cx));
        cx.run_until_parked();
        let now = toasts(&root, cx);
        assert_eq!(now.len(), 1, "{id}");
        assert_ne!(now, before, "{id}");
    }
}
