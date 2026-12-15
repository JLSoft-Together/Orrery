use super::*;

const KEY: &str = "0123456789abcdef0123456789abcdef";

fn entry(pane: &str, sig: &str, options: Option<Value>) -> Value {
    let mut e = json!({ "paneKey": pane, "sig": sig, "title": "Do you want to proceed?", "place": "repo - Bash" });
    if let Some(o) = options {
        e["options"] = o;
    }
    e
}

fn two() -> Value {
    json!([{ "index": 0, "label": "1. Yes" }, { "index": 1, "label": "2. No" }])
}

fn sync_of(entries: Vec<Value>) -> Value {
    json!({ "enabled": true, "open": "Open", "dismiss": "Dismiss", "entries": entries })
}

fn shows(ops: &[Op]) -> Vec<&Content> {
    ops.iter().filter_map(|o| if let Op::Show(c) = o { Some(c) } else { None }).collect()
}

#[test]
fn the_sync_payload_is_checked_like_menu_toast_ts() {
    let ok = parse_sync(&sync_of(vec![entry("p1", "aabbccdd", Some(two())), entry("p2", "s", Some(json!([{ "index": 0, "label": "a" }, { "index": 0, "label": "b" }])))])).unwrap();
    assert_eq!(ok.entries[0].options.as_ref().map(Vec::len), Some(2));
    assert_eq!(ok.entries[1].options, None);
    assert_eq!(parse_sync(&json!({ "enabled": true, "open": "o".repeat(41), "dismiss": "d", "entries": [] })), None);
    assert_eq!(parse_sync(&sync_of(vec![json!({ "paneKey": "", "sig": "s", "title": "", "place": "" })])), None);
    assert_eq!(parse_sync(&sync_of((0..51).map(|i| entry(&format!("p{i}"), "s", None)).collect())), None);
    let long = parse_sync(&sync_of(vec![entry("p", "s", Some(json!([{ "index": 3, "label": "x".repeat(60) }])))])).unwrap();
    assert_eq!(long.entries[0].options.as_ref().unwrap()[0].label.len(), MAX_LABEL);
    assert_eq!(parse_sync(&sync_of(vec![entry("p", "s", Some(json!([{ "index": 100, "label": "x" }])))])).unwrap().entries[0].options, None);
}

#[test]
fn an_away_app_toasts_each_menu_once_with_answer_links() {
    let mut c = Core::new(KEY.into());
    let (ops, timers) = c.sync(&sync_of(vec![entry("p1", "aabbccdd", Some(two()))]), false);
    assert!(timers.is_empty());
    let s = shows(&ops);
    assert_eq!(s.len(), 1);
    assert_eq!(s[0].tag, tag_of("menu:p1"));
    assert_eq!(s[0].answers.len(), 2);
    assert_eq!(s[0].answers[1].url, format!("agent-monitor://menu?k={KEY}&p=p1&s=aabbccdd&i=1"));
    assert_eq!(s[0].open.url, format!("agent-monitor://menu?k={KEY}&p=p1&s=aabbccdd"));
    let (again, _) = c.sync(&sync_of(vec![entry("p1", "aabbccdd", Some(two()))]), false);
    assert!(again.is_empty());
    let (focused, _) = c.sync(&sync_of(vec![entry("p1", "aabbccdd", Some(two())), entry("p2", "s2", None)]), true);
    assert!(focused.is_empty());
}

#[test]
fn a_terminal_menu_shares_the_waiting_toast_tag() {
    let mut c = Core::new(KEY.into());
    let mut e = entry("p1", "s", None);
    e["terminalId"] = json!("t9");
    let (ops, _) = c.sync(&sync_of(vec![e]), false);
    assert_eq!(shows(&ops)[0].tag, tag_of("waiting:t9"));
    assert!(shows(&ops)[0].answers.is_empty());
}

#[test]
fn answers_need_the_key_the_live_sig_and_a_known_option() {
    let mut c = Core::new(KEY.into());
    let (ops, _) = c.sync(&sync_of(vec![entry("p1", "aabbccdd", Some(two()))]), false);
    let s = shows(&ops)[0].clone();
    let bad_key = s.answers[1].url.replace(KEY, &"0".repeat(32));
    assert_eq!(c.activate(&bad_key), None);
    assert_eq!(c.activate(&s.answers[1].url.replace("s=aabbccdd", "s=other")), None);
    assert_eq!(c.activate(&s.answers[1].url.replace("i=1", "i=7")), None);
    assert_eq!(c.activate(&s.answers[1].url.replace("i=1", "i=x")), None);
    assert_eq!(c.activate("other://menu?k=a"), None);
    let (action, hide) = c.activate(&s.answers[1].url).unwrap();
    assert_eq!(action, Action::Answer { pane_key: "p1".into(), sig: "aabbccdd".into(), index: 1 });
    assert_eq!(hide, vec![Op::Hide(s.tag.clone())]);
    assert_eq!(action_json(&action), json!({ "type": "answer", "paneKey": "p1", "sig": "aabbccdd", "index": 1 }));
    let (open, none) = c.activate(&s.open.url).unwrap();
    assert_eq!(open, Action::Open { pane_key: "p1".into(), sig: "aabbccdd".into() });
    assert!(none.is_empty());
}

#[test]
fn a_gone_menu_waits_the_grace_then_hides() {
    let mut c = Core::new(KEY.into());
    let (ops, _) = c.sync(&sync_of(vec![entry("p1", "s1", Some(two()))]), false);
    let tag = shows(&ops)[0].tag.clone();
    let (none, timers) = c.sync(&sync_of(vec![]), false);
    assert!(none.is_empty());
    assert_eq!(timers.len(), 1);
    let (_, twice) = c.sync(&sync_of(vec![]), false);
    assert!(twice.is_empty());
    assert_eq!(c.activate(&c.link("p1", "s1", Some(0))), None);
    assert_eq!(c.expire("p1", timers[0].1 + 1), vec![]);
    assert_eq!(c.expire("p1", timers[0].1), vec![Op::Hide(tag)]);
    let (back, _) = c.sync(&sync_of(vec![entry("p2", "s", None)]), true);
    let (_, t) = c.sync(&sync_of(vec![]), false);
    assert!(back.is_empty() && t.len() == 1);
    c.sync(&sync_of(vec![entry("p2", "s", None)]), false);
    assert!(c.expire("p2", t[0].1).is_empty());
}

#[test]
fn a_new_sig_replaces_the_toast_and_settle_or_off_hides_all() {
    let mut c = Core::new(KEY.into());
    let (first, _) = c.sync(&sync_of(vec![entry("p1", "s1", None)]), false);
    let tag = shows(&first)[0].tag.clone();
    let (next, _) = c.sync(&sync_of(vec![entry("p1", "s2", None)]), false);
    assert_eq!(next.first(), Some(&Op::Hide(tag.clone())));
    assert_eq!(shows(&next).len(), 1);
    assert_eq!(c.settle(), vec![Op::Hide(tag.clone())]);
    assert!(c.settle().is_empty());
    let (shown, _) = c.sync(&sync_of(vec![entry("p3", "s", None)]), false);
    assert_eq!(shows(&shown).len(), 1);
    let (off, _) = c.sync(&json!({ "enabled": false, "open": "", "dismiss": "", "entries": [] }), false);
    assert_eq!(off, vec![Op::Hide(tag_of("menu:p3"))]);
}

#[test]
fn the_drawer_follows_ccm_toast_and_the_e2e_log() {
    let env = |pairs: &'static [(&'static str, &'static str)]| move |k: &str| pairs.iter().find(|(n, _)| *n == k).map(|(_, v)| (*v).to_owned());
    assert_eq!(drawer_from(&env(&[]), false, true), Some(Drawer { log: None, real: true, grace: GRACE }));
    assert_eq!(drawer_from(&env(&[]), false, false), Some(Drawer { log: None, real: false, grace: GRACE }));
    assert_eq!(drawer_from(&env(&[("CCM_TOAST", "0")]), true, true), None);
    assert_eq!(drawer_from(&env(&[("CCM_TOAST", "0"), ("CCM_E2E_MENU_TOAST_LOG", "/l")]), false, true), None);
    assert_eq!(
        drawer_from(&env(&[("CCM_TOAST", "0"), ("CCM_E2E_MENU_TOAST_LOG", "/l"), ("CCM_E2E_MENU_TOAST_GRACE_MS", "60000")]), true, true),
        Some(Drawer { log: Some("/l".into()), real: false, grace: Duration::from_secs(60) })
    );
    assert_eq!(drawer_from(&env(&[("CCM_TOAST", "0"), ("CCM_E2E_MENU_TOAST_LOG", "/l"), ("CCM_E2E_MENU_TOAST_REAL", "1")]), true, true).map(|d| d.real), Some(true));
    assert_eq!(drawer_from(&env(&[("CCM_E2E_MENU_TOAST_GRACE_MS", "5")]), true, true).map(|d| d.grace), Some(GRACE));
}

#[test]
fn the_windows_toast_carries_open_and_up_to_three_answers() {
    let mut c = Core::new(KEY.into());
    let (ops, _) = c.sync(&sync_of(vec![entry("p1", "s", Some(two()))]), false);
    let t = toast_of(shows(&ops)[0]);
    assert_eq!((t.open.as_str(), t.dismiss.as_str(), t.persistent, t.answers.len()), ("Open", "Dismiss", true, 2));
    assert!(t.url.starts_with("agent-monitor://menu?k="));
    assert_eq!(content_json(shows(&ops)[0])["open"]["label"], "Open");
}

#[test]
fn a_real_drawer_shows_and_withdraws_through_the_ui_and_answers_reach_the_page() {
    use crate::core::ShellKind;
    use crate::testing::{lock as tlock, temp_core, FakeUi, FakeWorkspace};
    use std::sync::Arc;
    let (core, dir) = temp_core("menu-toast");
    let ui = Arc::new(FakeUi::new().with_main(false));
    core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
    let _ = core.menu_toasts.set(MenuToasts { core: Mutex::new(Core::new(KEY.into())), drawer: Drawer { log: None, real: true, grace: GRACE } });
    assert!(real(&core));
    sync(&core, &sync_of(vec![entry("p1", "aabbccdd", Some(two()))]));
    let notice = tlock(&ui.notices)[0].clone();
    assert_eq!(notice.tag.as_deref(), Some(tag_of("menu:p1").as_str()));
    assert_eq!(notice.actions.len(), 3);
    assert_eq!(notice.link.as_deref(), Some(notice.actions[2].id.as_str()));
    activate(&core, &notice.actions[1].id);
    assert_eq!(*tlock(&ui.withdrawn), vec![tag_of("menu:p1")]);
    let emitted = ui.emitted();
    assert_eq!(emitted.len(), 1);
    assert_eq!(emitted[0].0, Target::Main);
    assert_eq!(emitted[0].1, CHANNEL);
    assert_eq!(emitted[0].2, json!({ "type": "answer", "paneKey": "p1", "sig": "aabbccdd", "index": 1 }));
    assert_eq!(ui.shown.load(std::sync::atomic::Ordering::SeqCst), 0);
    let _ = std::fs::remove_dir_all(dir);
}
