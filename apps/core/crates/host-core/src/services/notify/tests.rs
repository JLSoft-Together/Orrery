use serde_json::json;

use super::*;
use crate::testing::{temp_core, FakeUi};
use crate::toast::tag_of;
use crate::ui::ToastAction;

fn item(id: &str, terminal: &str) -> InboxItem {
    serde_json::from_value(json!({ "id": id, "reason": "question", "terminalId": terminal, "paneKey": format!("pane-{terminal}"), "stamp": "s1" })).unwrap()
}

fn rig(tag: &str, native: bool) -> (std::sync::Arc<HostCore>, std::sync::Arc<FakeUi>, std::path::PathBuf) {
    let (core, dir) = temp_core(tag);
    let ui = std::sync::Arc::new(FakeUi::new());
    if native {
        core.attach(ui.clone(), crate::ShellKind::Native(std::sync::Arc::new(crate::testing::FakeEffects::new())));
    } else {
        core.attach(ui.clone(), crate::ShellKind::Page(std::sync::Arc::new(crate::workspace::NullWorkspace)));
    }
    (core, ui, dir)
}

fn show(tag: &str) -> Value {
    json!({ "type": "toast.show", "tag": tag, "persistent": true, "title": "Claude waits", "body": "Deploy?", "url": "orrery://t/1", "open": "Open", "dismiss": "Dismiss" })
}

#[test]
fn the_gate_throttles_30_seconds_per_tag_and_prunes() {
    let mut g = Gate::default();
    assert!(g.admit("a|waiting", 1_000_000));
    assert!(!g.admit("a|waiting", 1_029_999));
    assert!(g.admit("a|waiting", 1_030_000));
    assert!(g.admit("b|waiting", 1_030_001));
    for n in 0..300 {
        g.admit(&format!("k{n}"), 2_000_000);
    }
    assert_eq!(g.last.len(), 300);
    g.admit("late", 2_100_000);
    assert_eq!(g.last.len(), 1);
}

#[test]
fn a_waiting_text_question_gets_a_reply_box_and_others_do_not() {
    let t = text("en");
    let items = vec![item("i1", "t1"), item("i2", "t2")];
    let plan = |id: &str| match id {
        "i1" => Some(InboxAnswerPlan::Text { stamp: "s1".into() }),
        _ => None,
    };
    let r = reply_in(&items, &plan, &tag_of("waiting:t1"), t).expect("reply");
    assert_eq!((r.pane_key.as_str(), r.item_id.as_str(), r.stamp.as_str(), r.send_label.as_str()), ("pane-t1", "i1", "s1", "Send"));
    assert!(reply_in(&items, &plan, &tag_of("waiting:t2"), t).is_none());
    assert!(reply_in(&items, &plan, &tag_of("waiting:zz"), t).is_none());
    assert_eq!(reply_in(&items, &plan, &tag_of("waiting:t1"), text("vi")).unwrap().send_label, "Gửi");
}

#[test]
fn share_mode_hides_title_body_actions_and_the_reply_box() {
    let t = text("en");
    let mut n = Notice::plain("Secret project", "token=abc");
    n.actions = vec![ToastAction { id: "u".into(), label: "Yes".into() }];
    n.reply = Some(NoticeReply { pane_key: "p".into(), item_id: "i".into(), stamp: "s".into(), placeholder: "x".into(), send_label: "y".into() });
    mask_for_share(t, &mut n);
    assert_eq!(n.title, t.hidden_toast);
    assert!(n.body.is_empty() && n.actions.is_empty() && n.reply.is_none());
}

#[test]
fn a_native_shell_shows_the_toast_as_a_notice_on_every_platform_and_withdraws_it() {
    let (core, ui, dir) = rig("notify-native", true);
    deliver(&core, &show("abc123"));
    assert_eq!(ui.notice_count(), 1);
    let n = crate::sync::lock(&ui.notices)[0].clone();
    assert_eq!((n.title.as_str(), n.tag.as_deref(), n.persistent), ("Claude waits", Some("abc123"), true));
    assert!(n.reply.is_none());
    deliver(&core, &json!({ "type": "toast.hide", "tag": "abc123" }));
    assert_eq!(*crate::sync::lock(&ui.withdrawn), vec!["abc123".to_owned()]);
    deliver(&core, &json!({ "type": "toast.show", "tag": "" }));
    assert_eq!(ui.notice_count(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn share_mode_on_masks_the_delivered_notice() {
    let (core, ui, dir) = rig("notify-share", true);
    core.services().set_share(true);
    deliver(&core, &show("abc124"));
    let n = crate::sync::lock(&ui.notices)[0].clone();
    assert_eq!(n.title, text(&core.locale()).hidden_toast);
    assert!(n.body.is_empty() && n.actions.is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn raise_applies_quiet_level_throttle_focus_and_share_mode() {
    let (core, ui, dir) = rig("notify-raise", true);
    let mut f = Facts { has_data: true, ..Facts::default() };
    let r = Raise { kind: "clash", key: "k1", cwd: Some("/w/app"), title: "Clash", body: "two agents" };
    assert!(raise(&core, &f, 5_000_000, 0, &r));
    assert!(!raise(&core, &f, 5_001_000, 0, &r));
    assert_eq!(ui.notice_count(), 1);
    f.levels = core_vm::notify::level::parse_levels(Some(r#"{"/w/app":"waiting"}"#));
    assert!(!raise(&core, &f, 9_000_000, 0, &r));
    f.levels = Default::default();
    ui.focused.store(true, std::sync::atomic::Ordering::SeqCst);
    assert!(!raise(&core, &f, 9_100_000, 0, &r));
    ui.focused.store(false, std::sync::atomic::Ordering::SeqCst);
    f.quiet = Some(core_store::extra::QuietHours { enabled: true, from: "00:00".into(), to: "23:59".into() });
    assert!(!raise(&core, &f, 9_200_000, 0, &r));
    f.quiet = None;
    core.services().set_share(true);
    assert!(raise(&core, &f, 9_300_000, 0, &r));
    assert_eq!(crate::sync::lock(&ui.notices)[1].title, text(&core.locale()).hidden_toast);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_finished_agent_gets_a_reply_box_unless_its_screen_shows_something_else() {
    let t = text("en");
    let turn = IdleTurn { terminal_id: "t1".into(), since: "2026-12-17T00:00:00.000Z".into() };
    let pane = |running, screen| Some(BoardPane { id: "pty-1".into(), pid: 7, running, screen, menu: None });
    for screen in [ScreenAsk::Unread, ScreenAsk::Clear] {
        let r = idle_reply(&turn, pane(true, screen), t).expect("reply");
        assert_eq!((r.pane_key.as_str(), r.item_id.as_str(), r.stamp.as_str()), ("pty-1", "idle:t1", "idle|2026-12-17T00:00:00.000Z"));
        assert_eq!(r.placeholder, t.reply_next);
    }
    for screen in [ScreenAsk::Menu, ScreenAsk::Draft, ScreenAsk::Unsure] {
        assert!(idle_reply(&turn, pane(true, screen), t).is_none());
    }
    assert!(idle_reply(&turn, pane(false, ScreenAsk::Clear), t).is_none() && idle_reply(&turn, None, t).is_none());
}

#[test]
fn the_idle_turn_is_read_from_the_toast_and_needs_both_fields() {
    let mut v = show("abc");
    assert!(parse_full(&v).unwrap().idle.is_none());
    v["idle"] = json!({ "terminalId": "t1" });
    assert!(parse_full(&v).unwrap().idle.is_none());
    v["idle"] = json!({ "terminalId": "t1", "since": "s" });
    assert_eq!(parse_full(&v).unwrap().idle, Some(IdleTurn { terminal_id: "t1".into(), since: "s".into() }));
}
