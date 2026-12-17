use gpui::{KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::settings::{AboutInfo, SettingsPage, SettingsView, apply_locale};
use orrery_win::vm::channels::{ChannelError, ChannelHub, FakeChannels};
use orrery_win::vm::file_access::{FORGET_GRANTS, FULL_ACCESS, Switch};
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use ui_base::i18n::Locale;

const SWITCH: &str = "settings-full-access";
const FORGET: &str = "settings-forget-grants";

fn open(cx: &mut TestAppContext, fake: Arc<FakeChannels>) -> (gpui::Entity<SettingsView>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
    let (view, vcx) = cx.add_window_view(|_, cx| SettingsView::new(SettingsPage::Data, Vec::new(), AboutInfo::default(), cx));
    vcx.run_until_parked();
    (view, vcx)
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).unwrap_or_else(|| panic!("{selector} is not on screen"));
    cx.simulate_click(bounds.center(), Modifiers::none());
}

fn press(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    cx.simulate_event(KeyUpEvent { keystroke: Keystroke::parse(key).expect("key") });
}

fn access_calls(fake: &FakeChannels) -> Vec<Vec<Value>> {
    fake.calls().into_iter().filter(|(c, _)| c == FULL_ACCESS).map(|(_, a)| a).collect()
}

#[gpui::test]
fn a_real_click_asks_the_core_and_the_switch_follows_only_its_answer(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with(FULL_ACCESS, json!(true)));
    let (view, cx) = open(cx, fake.clone());
    assert_eq!(view.read_with(cx, |v, _| v.full_access()), Switch::On);
    assert_eq!(access_calls(&fake), vec![vec![Value::Null]]);
    fake.set(FULL_ACCESS, json!(false));
    click(cx, SWITCH);
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| (v.full_access(), v.access_busy())), (Switch::Off, false));
    assert_eq!(access_calls(&fake), vec![vec![Value::Null], vec![json!(false)]]);
}

#[gpui::test]
fn the_keyboard_flips_the_focused_switch_and_a_cancelled_enable_stays_off(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with(FULL_ACCESS, json!(true)));
    let (view, cx) = open(cx, fake.clone());
    fake.set(FULL_ACCESS, json!(false));
    click(cx, SWITCH);
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.full_access()), Switch::Off);
    press(cx, "enter");
    cx.run_until_parked();
    assert_eq!(access_calls(&fake).last(), Some(&vec![json!(true)]));
    assert_eq!(view.read_with(cx, |v, _| (v.full_access(), v.access_busy())), (Switch::Off, false));
    fake.set(FULL_ACCESS, json!(true));
    press(cx, "space");
    cx.run_until_parked();
    assert_eq!(access_calls(&fake).last(), Some(&vec![json!(true)]));
    assert_eq!(access_calls(&fake).len(), 4);
    assert_eq!(view.read_with(cx, |v, _| v.full_access()), Switch::On);
}

#[gpui::test]
fn an_unreachable_core_locks_the_switch_and_shows_no_guess(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().failing(FULL_ACCESS, ChannelError::Offline));
    let (view, cx) = open(cx, fake.clone());
    assert_eq!(view.read_with(cx, |v, _| v.full_access()), Switch::Locked(ChannelError::Offline));
    assert!(cx.debug_bounds(SWITCH).is_none());
    view.update(cx, |v, cx| v.set_full_access(true, cx));
    cx.run_until_parked();
    assert_eq!(access_calls(&fake).len(), 1);
    fake.set(FULL_ACCESS, json!("first"));
    view.update(cx, |v, cx| v.set_page(SettingsPage::Data, cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.full_access()), Switch::Locked(ChannelError::Failed("unexpected reply".into())));
}

#[gpui::test]
fn forgetting_grants_confirms_for_four_seconds_and_a_failure_does_not(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with(FULL_ACCESS, json!(false)).with(FORGET_GRANTS, json!(true)));
    let (view, cx) = open(cx, fake.clone());
    assert!(!view.read_with(cx, |v, _| v.grants_forgotten()));
    click(cx, FORGET);
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| v.grants_forgotten()));
    assert_eq!(fake.called(FORGET_GRANTS), 1);
    click(cx, FORGET);
    cx.run_until_parked();
    assert_eq!(fake.called(FORGET_GRANTS), 1);
    cx.executor().advance_clock(Duration::from_millis(3900));
    cx.run_until_parked();
    assert!(view.read_with(cx, |v, _| v.grants_forgotten()));
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    assert!(!view.read_with(cx, |v, _| v.grants_forgotten()));
    fake.set(FORGET_GRANTS, json!(false));
    click(cx, FORGET);
    cx.run_until_parked();
    assert!(!view.read_with(cx, |v, _| v.grants_forgotten()));
    assert_eq!(fake.called(FORGET_GRANTS), 2);
}

#[gpui::test]
fn search_finds_both_rows_in_english_and_vietnamese_and_jumps_to_them(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with(FULL_ACCESS, json!(false)));
    let (view, cx) = open(cx, fake);
    view.update(cx, |v, cx| v.set_page(SettingsPage::General, cx));
    view.update(cx, |v, cx| v.set_query("forget allowed", cx));
    let hits = view.read_with(cx, |v, cx| v.search_hits(cx).into_iter().map(|h| (h.id, h.page)).collect::<Vec<_>>());
    assert_eq!(hits.first(), Some(&("forgetGrants".to_owned(), "data".to_owned())));
    assert!(view.update(cx, |v, cx| v.jump_first(cx)));
    assert_eq!(view.read_with(cx, |v, _| (v.page(), v.flashing().map(str::to_owned))), (SettingsPage::Data, Some("forgetGrants".to_owned())));
    view.update(cx, |v, cx| v.set_query("open files in every", cx));
    let ids = view.read_with(cx, |v, cx| v.search_hits(cx).into_iter().map(|h| h.id).collect::<Vec<_>>());
    assert_eq!(ids.first().map(String::as_str), Some("fullAccess"));
    cx.update(|_, cx| apply_locale(Locale::Vi, cx));
    view.update(cx, |v, cx| v.set_query("quen cac thu muc", cx));
    let vi = view.read_with(cx, |v, cx| v.search_hits(cx).into_iter().map(|h| h.id).collect::<Vec<_>>());
    assert_eq!(vi.first().map(String::as_str), Some("forgetGrants"));
    view.update(cx, |v, cx| v.set_query("mo tep o moi thu muc", cx));
    let vi = view.read_with(cx, |v, cx| v.search_hits(cx).into_iter().map(|h| h.id).collect::<Vec<_>>());
    assert_eq!(vi.first().map(String::as_str), Some("fullAccess"));
}
