use super::super::accounts_setup::Section;
use super::super::pages::{AboutInfo, SettingsPage};
use super::super::view::SettingsView;
use crate::boot::args::StartOpts;
use crate::vm::channels::{ChannelHub, FakeChannels};
use crate::vm::setup_tele_routes::{CREATE_TOPIC, DISCOVER, ROUTE_REMOVE, ROUTE_SET};
use crate::vm::setup_telegram::{SET, STATE};
use gpui::{Entity, TestAppContext, VisualTestContext};
use serde_json::{Value, json};
use std::sync::Arc;

fn state() -> Value {
    json!({ "configured": true, "keychain": true, "bot": "OrreryBot", "enabled": true, "owner": { "name": "Jin" },
        "routes": [{ "project": "/w/orrery", "label": "orrery", "chatId": "-1001234567", "threadId": 3 }],
        "templates": [{ "id": "t1", "label": "Go", "text": "go on" }] })
}

fn fake() -> Arc<FakeChannels> {
    let ok = json!({ "ok": true, "state": state() });
    Arc::new(
        FakeChannels::default()
            .with(STATE, state())
            .with("ccm:phone-state", json!({}))
            .with(ROUTE_SET, ok.clone())
            .with(ROUTE_REMOVE, ok.clone())
            .with(SET, ok.clone())
            .with(DISCOVER, json!({ "ok": true, "chats": [{ "chatId": "-1009", "title": "Team", "isForum": true, "botAdmin": true, "canManageTopics": true, "topics": [] }] }))
            .with(CREATE_TOPIC, json!({ "ok": true, "state": state(), "topic": { "threadId": 9, "name": "app" } })),
    )
}

fn open(cx: &mut TestAppContext, fake: Arc<FakeChannels>) -> (Entity<SettingsView>, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::window::main_win::install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
    });
    let (view, vcx) = cx.add_window_view(|_, cx| SettingsView::new(SettingsPage::Telegram, Vec::new(), AboutInfo::default(), cx));
    vcx.run_until_parked();
    (view, vcx)
}

fn args(fake: &FakeChannels, channel: &str) -> Vec<Vec<Value>> {
    fake.calls().into_iter().filter(|(c, _)| c == channel).map(|(_, a)| a).collect()
}

#[gpui::test]
fn route_needs_a_project_then_sends_project_and_link(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    let link = view.read_with(cx, |s, _| s.tele_routes().link.clone());
    link.update(cx, |i, cx| i.set_text("https://t.me/c/1234567/5", cx));
    view.update(cx, |s, cx| s.add_route(cx));
    cx.run_until_parked();
    assert_eq!(f.called(ROUTE_SET), 0);
    assert_eq!(view.read_with(cx, |s, _| s.setup_note(Section::Telegram).map(|n| n.key)), Some("w9.tele.err.project"));
    view.update(cx, |s, cx| s.set_route_project(Some("/w/app".into()), cx));
    view.update(cx, |s, cx| s.add_route(cx));
    cx.run_until_parked();
    assert_eq!(args(&f, ROUTE_SET), vec![vec![json!({ "project": "/w/app", "link": "https://t.me/c/1234567/5" })]]);
    assert_eq!(view.read_with(cx, |s, _| s.tele_routes().project.clone()), None);
    view.update(cx, |s, cx| s.remove_route("/w/orrery", cx));
    cx.run_until_parked();
    assert_eq!(args(&f, ROUTE_REMOVE), vec![vec![json!("/w/orrery")]]);
}

#[gpui::test]
fn find_groups_then_create_a_topic_for_the_picked_project(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    view.update(cx, |s, cx| s.find_groups(cx));
    cx.run_until_parked();
    assert_eq!(args(&f, DISCOVER), vec![vec![json!(false)]]);
    assert_eq!(view.read_with(cx, |s, _| s.tele_routes().chats.clone().map(|c| c.len())), Some(1));
    view.update(cx, |s, cx| s.set_route_project(Some("/w/app".into()), cx));
    view.update(cx, |s, cx| s.create_topic("-1009", cx));
    cx.run_until_parked();
    assert_eq!(args(&f, CREATE_TOPIC), vec![vec![json!({ "chatId": "-1009", "project": "/w/app", "name": "app" })]]);
}

#[gpui::test]
fn templates_are_saved_as_the_whole_list(cx: &mut TestAppContext) {
    let f = fake();
    let (view, cx) = open(cx, f.clone());
    let (label, text) = view.read_with(cx, |s, _| (s.tele_routes().tpl_label.clone(), s.tele_routes().tpl_text.clone()));
    label.update(cx, |i, cx| i.set_text("Stop", cx));
    text.update(cx, |i, cx| i.set_text("please stop", cx));
    view.update(cx, |s, cx| s.add_template(cx));
    cx.run_until_parked();
    assert_eq!(args(&f, SET), vec![vec![json!({ "templates": [{ "id": "t1", "label": "Go", "text": "go on" }, { "id": "t2", "label": "Stop", "text": "please stop" }] })]]);
    assert_eq!(label.read_with(cx, |i, _| i.text().to_owned()), "");
    view.update(cx, |s, cx| s.remove_template("t1", cx));
    cx.run_until_parked();
    assert_eq!(args(&f, SET).last().cloned(), Some(vec![json!({ "templates": [] })]));
}
