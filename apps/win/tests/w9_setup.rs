use gpui::{AppContext, EntityInputHandler, TestAppContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::settings::{AboutInfo, Confirm, Section, SettingsPage, SettingsView};
use orrery_win::ui::kit::InputEvent;
use orrery_win::vm::channels::{ChannelHub, FakeChannels, publish};
use orrery_win::vm::setup_accounts::{Phase, in_use, record_in_use};
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

const TG_TOKEN: &str = "123456789:AAFakeTokenForTestsOnly_abcdefghijklmn";
const GH_TOKEN: &str = "ghp_faketokenfortestsonly0123456789abcd";
const DS_KEY: &str = "sk-fake-test-key-0000";

fn open(cx: &mut TestAppContext, page: SettingsPage, fake: Arc<FakeChannels>) -> (gpui::Entity<SettingsView>, &mut gpui::VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
    let (v, vcx) = cx.add_window_view(move |_, cx| SettingsView::new(page, Vec::new(), AboutInfo::default(), cx));
    vcx.run_until_parked();
    (v, vcx)
}

fn accounts() -> Value {
    json!({
        "claude": {"pick": "system", "list": [
            {"id": "system", "email": "me@x.io", "loggedIn": true, "homeKey": "system"},
            {"id": "b1", "email": "b@x.io", "plan": "max", "loggedIn": false, "homeKey": "hb"}
        ]},
        "codex": {"pick": "system", "list": [{"id": "system", "loggedIn": true, "homeKey": "system"}]}
    })
}

fn tele_state(extra: Value) -> Value {
    let mut s = json!({"configured": false, "keychain": true, "enabled": false, "receiving": false, "owner": null});
    if let (Some(o), Some(e)) = (s.as_object_mut(), extra.as_object()) {
        for (k, v) in e {
            o.insert(k.clone(), v.clone());
        }
    }
    s
}

fn typed(v: &gpui::Entity<SettingsView>, cx: &mut gpui::VisualTestContext, section: Section, text: &str) {
    let input = v.read_with(cx, |s, _| s.secret_input(section).unwrap());
    assert!(input.read_with(cx, |i, _| i.is_secret()));
    input.update(cx, |i, cx| i.set_text(text, cx));
}

fn input_text(v: &gpui::Entity<SettingsView>, cx: &mut gpui::VisualTestContext, section: Section) -> String {
    let input = v.read_with(cx, |s, _| s.secret_input(section).unwrap());
    input.read_with(cx, |i, _| i.text().to_owned())
}

fn note(v: &gpui::Entity<SettingsView>, cx: &mut gpui::VisualTestContext, section: Section) -> Option<(&'static str, bool)> {
    v.read_with(cx, |s, _| s.setup_note(section).map(|n| (n.key, n.ok)))
}

#[gpui::test]
fn accounts_pick_add_and_login_events(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:accounts-list", accounts()).with("ccm:accounts-pick", json!({"ok": true})).with("ccm:accounts-add", json!({"id": "n1"})));
    let (v, cx) = open(cx, SettingsPage::Accounts, fake.clone());
    assert_eq!(fake.called("ccm:accounts-list"), 1);
    let groups = v.read_with(cx, |s, _| s.account_groups());
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].rows.len(), 2);
    v.update(cx, |s, cx| s.pick_account("claude", "b1", cx));
    cx.run_until_parked();
    let pick = fake.calls().into_iter().find(|(c, _)| c == "ccm:accounts-pick").unwrap();
    assert_eq!(pick.1, vec![json!("claude"), json!("b1")]);
    assert_eq!(fake.called("ccm:accounts-list"), 2);
    v.update(cx, |s, cx| s.add_account("codex", cx));
    cx.run_until_parked();
    let logins = v.read_with(cx, |s, _| s.setup_logins().to_vec());
    assert_eq!((logins[0].provider.as_str(), logins[0].id.as_str(), logins[0].phase), ("codex", "n1", Phase::Waiting));
    cx.update(|_, cx| publish("ccm:accounts-login", json!({"provider": "codex", "id": "n1", "state": "done"}), cx));
    cx.run_until_parked();
    assert_eq!(v.read_with(cx, |s, _| s.setup_logins()[0].phase), Phase::Done);
    assert_eq!(fake.called("ccm:accounts-list"), 3);
    cx.update(|_, cx| publish("ccm:accounts-changed", json!({}), cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:accounts-list"), 4);
}

#[gpui::test]
fn accounts_add_failure_and_remove_needs_a_confirm(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:accounts-list", accounts()).with("ccm:accounts-add", Value::Null).with("ccm:accounts-remove", json!({"ok": false, "error": "busy"})));
    let (v, cx) = open(cx, SettingsPage::Accounts, fake.clone());
    v.update(cx, |s, cx| s.add_account("claude", cx));
    cx.run_until_parked();
    assert_eq!(note(&v, cx, Section::Accounts), Some(("w9.acc.err.start", false)));
    v.update(cx, |s, cx| s.confirm_remove_account(cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:accounts-remove"), 0);
    v.update(cx, |s, cx| s.ask_confirm(Confirm::RemoveAccount("claude".into(), "b1".into()), cx));
    cx.run_until_parked();
    v.update(cx, |s, cx| s.confirm_remove_account(cx));
    cx.run_until_parked();
    let call = fake.calls().into_iter().find(|(c, _)| c == "ccm:accounts-remove").unwrap();
    assert_eq!(call.1, vec![json!("claude"), json!("b1"), json!([])]);
    assert_eq!(note(&v, cx, Section::Accounts), Some(("w9.acc.err.busy", false)));
    assert!(v.read_with(cx, |s, _| s.setup_confirm().is_none()));
}

#[gpui::test]
fn telegram_token_goes_to_core_once_and_the_input_is_cleared(cx: &mut TestAppContext) {
    let saved = json!({"ok": true, "state": tele_state(json!({"configured": true, "bot": "OrreryBot"}))});
    let fake = Arc::new(FakeChannels::default().with("ccm:telegram-state", tele_state(json!({}))).with("ccm:phone-state", json!({})).with("ccm:telegram-set", saved));
    let (v, cx) = open(cx, SettingsPage::Notify, fake.clone());
    v.update(cx, |s, cx| s.save_tele_token(cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:telegram-set"), 0);
    assert_eq!(note(&v, cx, Section::Telegram), Some(("w9.err.empty", false)));
    typed(&v, cx, Section::Telegram, &format!("  {TG_TOKEN} "));
    v.update(cx, |s, cx| s.save_tele_token(cx));
    assert_eq!(input_text(&v, cx, Section::Telegram), "");
    cx.run_until_parked();
    let call = fake.calls().into_iter().find(|(c, _)| c == "ccm:telegram-set").unwrap();
    assert_eq!(call.1, vec![json!({"token": TG_TOKEN})]);
    assert_eq!(note(&v, cx, Section::Telegram), Some(("w9.tele.saved", true)));
    let tv = v.read_with(cx, |s, _| s.tele());
    assert!(tv.configured);
    assert_eq!(tv.bot_label().as_deref(), Some("@OrreryBot"));
    let shown = format!("{:?}", v.read_with(cx, |s, _| s.value("ccm:telegram-state").cloned()));
    assert!(!shown.contains("AAFakeToken"), "{shown}");
}

#[gpui::test]
fn telegram_bad_token_maps_to_a_key_and_never_shows_the_token(cx: &mut TestAppContext) {
    let fake = Arc::new(
        FakeChannels::default()
            .with("ccm:telegram-state", tele_state(json!({})))
            .with("ccm:phone-state", json!({}))
            .with("ccm:telegram-set", json!({"ok": false, "error": "invalid-token", "detail": format!("rejected {TG_TOKEN}")})),
    );
    let (v, cx) = open(cx, SettingsPage::Notify, fake);
    typed(&v, cx, Section::Telegram, TG_TOKEN);
    v.update(cx, |s, cx| s.save_tele_token(cx));
    cx.run_until_parked();
    let n = v.read_with(cx, |s, _| s.setup_note(Section::Telegram).cloned()).unwrap();
    assert_eq!((n.key, n.ok), ("w9.tele.err.token", false));
    assert!(!n.detail.unwrap_or_default().contains("AAFakeToken"));
    assert_eq!(input_text(&v, cx, Section::Telegram), "");
}

#[gpui::test]
fn telegram_pairing_unpair_toggle_and_test(cx: &mut TestAppContext) {
    let configured = tele_state(json!({"configured": true, "bot": "OrreryBot"}));
    let pairing = json!({"ok": true, "state": tele_state(json!({"configured": true, "bot": "OrreryBot", "pairCode": "123456", "pairUntil": 9.0e15}))});
    let fake = Arc::new(
        FakeChannels::default()
            .with("ccm:telegram-state", configured)
            .with("ccm:phone-state", json!({}))
            .with("ccm:telegram-pair", pairing)
            .with("ccm:telegram-unpair", json!({"ok": true, "state": tele_state(json!({"configured": true}))}))
            .with("ccm:telegram-set", json!({"ok": true, "state": tele_state(json!({"configured": true, "enabled": true, "owner": {"id": 1, "name": "Jin"}}))}))
            .with("ccm:telegram-test", json!({"ok": true, "bot": "OrreryBot"})),
    );
    let (v, cx) = open(cx, SettingsPage::Notify, fake.clone());
    v.update(cx, |s, cx| s.start_pairing(true, cx));
    cx.run_until_parked();
    let tv = v.read_with(cx, |s, _| s.tele());
    assert!(tv.pairing(0.0));
    assert_eq!(tv.link().as_deref(), Some("https://t.me/OrreryBot?start=123456"));
    assert_eq!(fake.calls().into_iter().find(|(c, _)| c == "ccm:telegram-pair").unwrap().1, vec![json!(true)]);
    cx.update(|_, cx| publish("ccm:telegram-event", json!({"state": tele_state(json!({"configured": true, "owner": {"id": 1, "name": "Jin"}}))}), cx));
    cx.run_until_parked();
    assert_eq!(v.read_with(cx, |s, _| s.tele().owner), Some("Jin".into()));
    v.update(cx, |s, cx| s.set_tele_flag("enabled", true, cx));
    cx.run_until_parked();
    assert_eq!(fake.calls().into_iter().find(|(c, _)| c == "ccm:telegram-set").unwrap().1, vec![json!({"enabled": true})]);
    assert!(v.read_with(cx, |s, _| s.tele().enabled));
    v.update(cx, |s, cx| s.send_tele_test(cx));
    cx.run_until_parked();
    assert_eq!(note(&v, cx, Section::Telegram), Some(("w9.tele.sent", true)));
    v.update(cx, |s, cx| s.ask_confirm(Confirm::Unpair, cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:telegram-unpair"), 0);
    v.update(cx, |s, cx| s.confirm_unpair(cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:telegram-unpair"), 1);
    assert_eq!(v.read_with(cx, |s, _| s.tele().owner), None);
}

#[gpui::test]
fn github_add_default_remove_and_cancel_is_silent(cx: &mut TestAppContext) {
    let list = json!({"ok": true, "accounts": [{"id": "a", "login": "jin", "isDefault": true}, {"id": "b", "login": "bot", "isDefault": false}]});
    let fake = Arc::new(
        FakeChannels::default()
            .with("ccm:gh-accounts", json!({"ok": true, "accounts": []}))
            .with("ccm:deepseek-status", json!({"installed": false, "sync": "never"}))
            .with("ccm:capture-get", json!({}))
            .with("ccm:gh-account-add", list.clone())
            .with("ccm:gh-account-default", list)
            .with("ccm:gh-account-remove", json!({"ok": false, "error": "cancelled"})),
    );
    let (v, cx) = open(cx, SettingsPage::Integrations, fake.clone());
    typed(&v, cx, Section::GitHub, GH_TOKEN);
    v.update(cx, |s, cx| s.add_github(cx));
    assert_eq!(input_text(&v, cx, Section::GitHub), "");
    cx.run_until_parked();
    assert_eq!(fake.calls().into_iter().find(|(c, _)| c == "ccm:gh-account-add").unwrap().1, vec![json!(GH_TOKEN)]);
    let rows = v.read_with(cx, |s, _| s.github_rows());
    assert_eq!(rows.len(), 2);
    assert!(!format!("{rows:?}").contains("ghp_"));
    assert_eq!(note(&v, cx, Section::GitHub), Some(("w9.gh.added", true)));
    v.update(cx, |s, cx| s.default_github("b", cx));
    cx.run_until_parked();
    assert_eq!(fake.calls().into_iter().find(|(c, _)| c == "ccm:gh-account-default").unwrap().1, vec![json!("b")]);
    v.update(cx, |s, cx| s.remove_github("b", cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:gh-account-remove"), 0);
    assert_eq!(v.read_with(cx, |s, _| s.setup_confirm().cloned()), Some(Confirm::RemoveGitHub("b".into())));
    v.update(cx, |s, cx| s.confirm_remove_github(cx));
    cx.run_until_parked();
    assert_eq!(fake.calls().into_iter().find(|(c, _)| c == "ccm:gh-account-remove").unwrap().1, vec![json!("b")]);
    assert_eq!(note(&v, cx, Section::GitHub), None);
    assert_eq!(v.read_with(cx, |s, _| s.github_rows().len()), 2);
}

#[gpui::test]
fn github_invalid_token_shows_a_key(cx: &mut TestAppContext) {
    let fake = Arc::new(
        FakeChannels::default()
            .with("ccm:gh-accounts", json!({"ok": true, "accounts": []}))
            .with("ccm:deepseek-status", json!({}))
            .with("ccm:capture-get", json!({}))
            .with("ccm:gh-account-add", json!({"ok": false, "error": "invalid"})),
    );
    let (v, cx) = open(cx, SettingsPage::Integrations, fake);
    typed(&v, cx, Section::GitHub, GH_TOKEN);
    v.update(cx, |s, cx| s.add_github(cx));
    cx.run_until_parked();
    assert_eq!(note(&v, cx, Section::GitHub), Some(("w9.gh.err.invalid", false)));
}

#[gpui::test]
fn deepseek_key_login_refreshes_and_failures_hide_the_key(cx: &mut TestAppContext) {
    let fake = Arc::new(
        FakeChannels::default()
            .with("ccm:gh-accounts", json!({"ok": true, "accounts": []}))
            .with("ccm:deepseek-status", json!({"installed": true, "version": "1.0.0", "loggedIn": false, "telemetry": false, "sync": "never"}))
            .with("ccm:capture-get", json!({}))
            .with("ccm:deepseek-login", json!({"ok": false, "code": "failed", "detail": format!("auth error for {DS_KEY}")}))
            .with("ccm:deepseek-telemetry", json!({"ok": true})),
    );
    let (v, cx) = open(cx, SettingsPage::Integrations, fake.clone());
    assert!(v.read_with(cx, |s, _| s.deepseek()).is_some_and(|d| d.installed && d.logged_in == Some(false)));
    typed(&v, cx, Section::DeepSeek, DS_KEY);
    v.update(cx, |s, cx| s.login_deepseek(cx));
    assert_eq!(input_text(&v, cx, Section::DeepSeek), "");
    cx.run_until_parked();
    assert_eq!(fake.calls().into_iter().find(|(c, _)| c == "ccm:deepseek-login").unwrap().1, vec![json!(DS_KEY)]);
    let n = v.read_with(cx, |s, _| s.setup_note(Section::DeepSeek).cloned()).unwrap();
    assert_eq!(n.key, "w9.ds.err.failed");
    assert!(!n.detail.unwrap().contains(DS_KEY));
    fake.set("ccm:deepseek-login", json!({"ok": true}));
    typed(&v, cx, Section::DeepSeek, DS_KEY);
    let before = fake.called("ccm:deepseek-status");
    v.update(cx, |s, cx| s.login_deepseek(cx));
    cx.run_until_parked();
    assert_eq!(note(&v, cx, Section::DeepSeek), Some(("w9.ds.loggedIn", true)));
    let refresh = fake.calls().into_iter().rfind(|(c, _)| c == "ccm:deepseek-status").unwrap();
    assert_eq!(fake.called("ccm:deepseek-status"), before + 1);
    assert_eq!(refresh.1, vec![json!(true)]);
    v.update(cx, |s, cx| s.telemetry_deepseek(true, cx));
    cx.run_until_parked();
    assert_eq!(fake.calls().into_iter().find(|(c, _)| c == "ccm:deepseek-telemetry").unwrap().1, vec![json!(true)]);
}

#[gpui::test]
fn one_call_at_a_time(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:accounts-list", accounts()).with("ccm:accounts-pick", json!({"ok": true})));
    let (v, cx) = open(cx, SettingsPage::Accounts, fake.clone());
    v.update(cx, |s, cx| {
        s.pick_account("claude", "b1", cx);
        s.pick_account("claude", "system", cx);
        assert_eq!(s.setup_busy(Section::Accounts), Some("ccm:accounts-pick"));
        assert_eq!(s.setup_busy(Section::Telegram), None);
    });
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:accounts-pick"), 1);
    assert_eq!(v.read_with(cx, |s, _| s.setup_busy(Section::Accounts)), None);
}

#[gpui::test]
fn busy_is_per_section_and_cancel_login_always_goes_through(cx: &mut TestAppContext) {
    let fake = Arc::new(
        FakeChannels::default()
            .with("ccm:accounts-list", accounts())
            .with("ccm:accounts-relogin", json!({"ok": true}))
            .with("ccm:accounts-cancel", json!({"ok": true}))
            .with("ccm:telegram-test", json!({"ok": true, "bot": "B"})),
    );
    let (v, cx) = open(cx, SettingsPage::Accounts, fake.clone());
    v.update(cx, |s, cx| {
        s.relogin_account("claude", "b1", cx);
        s.cancel_login("claude", "b1", cx);
        s.send_tele_test(cx);
    });
    cx.run_until_parked();
    assert_eq!((fake.called("ccm:accounts-relogin"), fake.called("ccm:accounts-cancel"), fake.called("ccm:telegram-test")), (1, 1, 1));
    assert_eq!(v.read_with(cx, |s, _| (s.setup_busy(Section::Accounts), s.setup_busy(Section::Telegram))), (None, None));
}

#[gpui::test]
fn remove_sends_accounts_of_open_panes_and_core_blocks_it(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:accounts-list", accounts()).with("ccm:accounts-remove", json!({"ok": false, "error": "busy"})));
    let (v, cx) = open(cx, SettingsPage::Accounts, fake.clone());
    let pane = cx.update(|_, cx| cx.new(|_| 0u8));
    let closed = cx.update(|_, cx| cx.new(|_| 1u8));
    cx.update(|_, cx| {
        record_in_use(cx, pane.downgrade().into(), "claude", "b1");
        record_in_use(cx, closed.downgrade().into(), "claude", "c9");
        record_in_use(cx, pane.downgrade().into(), "codex", "x1");
    });
    drop(closed);
    cx.run_until_parked();
    assert_eq!(cx.update(|_, cx| in_use(cx, "claude")), vec!["b1".to_owned()]);
    v.update(cx, |s, cx| {
        s.ask_confirm(Confirm::RemoveAccount("claude".into(), "b1".into()), cx);
        s.confirm_remove_account(cx);
    });
    cx.run_until_parked();
    let call = fake.calls().into_iter().find(|(c, _)| c == "ccm:accounts-remove").unwrap();
    assert_eq!(call.1, vec![json!("claude"), json!("b1"), json!(["b1"])]);
    assert_eq!(note(&v, cx, Section::Accounts), Some(("w9.acc.err.busy", false)));
}

#[gpui::test]
fn remove_is_dropped_when_the_account_became_the_picked_one(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:accounts-list", accounts()).with("ccm:accounts-remove", json!({"ok": true})));
    let (v, cx) = open(cx, SettingsPage::Accounts, fake.clone());
    v.update(cx, |s, cx| s.ask_confirm(Confirm::RemoveAccount("claude".into(), "b1".into()), cx));
    let mut picked = accounts();
    picked["claude"]["pick"] = json!("b1");
    fake.set("ccm:accounts-list", picked);
    cx.update(|_, cx| publish("ccm:accounts-changed", json!({}), cx));
    cx.run_until_parked();
    v.update(cx, |s, cx| s.confirm_remove_account(cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:accounts-remove"), 0);
    assert!(v.read_with(cx, |s, _| s.setup_confirm().is_none()));
    assert_eq!(note(&v, cx, Section::Accounts), Some(("w9.acc.err.changed", false)));
}

#[gpui::test]
fn leaving_the_page_clears_secrets_and_confirms(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:accounts-list", accounts()));
    let (v, cx) = open(cx, SettingsPage::Accounts, fake);
    for s in [Section::Telegram, Section::GitHub, Section::DeepSeek] {
        typed(&v, cx, s, "secret-value-1234");
    }
    v.update(cx, |s, cx| {
        s.ask_confirm(Confirm::Unpair, cx);
        s.edit_tele_token(true, cx);
        s.set_page(SettingsPage::Data, cx);
    });
    cx.run_until_parked();
    for s in [Section::Telegram, Section::GitHub, Section::DeepSeek] {
        assert_eq!(input_text(&v, cx, s), "");
    }
    assert!(v.read_with(cx, |s, _| s.setup_confirm().is_none()));
}

#[gpui::test]
fn secret_input_hides_text_from_events_and_ime(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:accounts-list", accounts()));
    let (v, cx) = open(cx, SettingsPage::Accounts, fake);
    let input = v.read_with(cx, |s, _| s.secret_input(Section::GitHub).unwrap());
    let seen: Rc<RefCell<Vec<String>>> = Rc::default();
    let sink = seen.clone();
    let _sub = cx.update(|_, cx| cx.subscribe(&input, move |_, ev: &InputEvent, _| match ev {
        InputEvent::Changed(t) => sink.borrow_mut().push(t.clone()),
    }));
    input.update(cx, |i, cx| i.set_text(GH_TOKEN, cx));
    cx.run_until_parked();
    assert!(!seen.borrow().is_empty());
    assert!(seen.borrow().iter().all(String::is_empty));
    let (range, marked) = cx.update(|window, cx| input.update(cx, |i, cx| (i.text_for_range(0..5, &mut None, window, cx), i.marked_text_range(window, cx))));
    assert_eq!((range, marked), (None, None));
    cx.update(|window, cx| input.update(cx, |i, cx| i.replace_and_mark_text_in_range(None, "x", None, window, cx)));
    assert_eq!(input.read_with(cx, |i, _| i.text().to_owned()), GH_TOKEN);
}
