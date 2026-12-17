#![cfg(feature = "host")]

use host_core::facade::{self, HostCore, HostUi, Notice, NoticeReply, NoticeReplyEvent};
use orrery_win::host::bridge::bridge;
use orrery_win::os::reply::{Outcome, Refusal, RefusalText, ReplyAsk, accept, log_line, reply_args, run};
use orrery_win::os::toast_xml;
use orrery_win::vm::core_source::{CoreSlot, host_config_with};
use orrery_win::vm::notify::RecordingNotifier;
use orrery_win::window::core_boot::send_reply;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

const TYPED: &str = "hunter2 do not leak";

fn core(tag: &str) -> (Arc<HostCore>, PathBuf) {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("toast-reply-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dir");
    let vars: HashMap<&str, String> = HashMap::from([
        ("CCM_DATA_DIR", dir.to_string_lossy().into_owned()),
        ("CCM_PORT", "4497".to_owned()),
        ("CCM_KEYRING_SERVICE", "Orrery Win Test".to_owned()),
        ("CCM_CORE_BIN", dir.join("orrery-core").to_string_lossy().into_owned()),
    ]);
    let cfg = host_config_with(&|k| vars.get(k).cloned()).expect("config");
    (facade::prepare(cfg).expect("prepare"), dir)
}

fn labels() -> RefusalText {
    let s = |v: &str| v.to_owned();
    RefusalText { title: s("Not sent"), changed: s("changed"), gone: s("gone"), busy: s("busy"), too_long: s("long"), draft: s("draft"), text_only: s("typed"), unreadable: s("unreadable"), unavailable: s("unavailable"), open: s("Open") }
}

fn ask(pane: &str, item: &str) -> ReplyAsk {
    accept(&reply_args(pane, item, "s1"), TYPED.to_owned()).expect("ask")
}

fn notice(reply: Option<NoticeReply>) -> Notice {
    let mut n = Notice::plain("Claude waits", "Deploy?");
    n.tag = Some("w1".into());
    n.link = Some("orrery://session/local/t1".into());
    n.reply = reply;
    n
}

#[test]
fn a_core_notice_with_a_reply_gets_the_input_and_one_without_does_not() {
    let rec = Arc::new(RecordingNotifier::default());
    let (ui, _fx, _rx, _) = bridge(rec.clone(), "Open".into());
    ui.notify(&notice(Some(NoticeReply { pane_key: "p1".into(), item_id: "i1".into(), stamp: "s1".into(), placeholder: "Type a reply".into(), send_label: "Send".into() })));
    ui.notify(&notice(None));
    let posted = rec.posted();
    let with = toast_xml(&posted[0]);
    assert!(with.contains("placeHolderContent=\"Type a reply\""));
    assert!(with.contains("arguments=\"reply?pane=p1&amp;item=i1&amp;stamp=s1\""));
    assert_eq!(with.matches("activationType=\"foreground\"").count(), 1);
    assert!(posted[1].reply.is_none() && !toast_xml(&posted[1]).contains("<input"));
}

#[test]
fn an_item_that_left_the_inbox_is_refused_without_touching_any_pane() {
    let (core, dir) = core("gone");
    let (ui, fx, _rx, _) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
    facade::attach(&core, ui, fx);
    let typed = Arc::new(AtomicUsize::new(0));
    let hits = typed.clone();
    core.services().set_key_route(Some(Arc::new(move |_, _, _, _| {
        hits.fetch_add(1, Ordering::SeqCst);
        Ok(())
    })));
    let rec = RecordingNotifier::default();
    let send = |a: &ReplyAsk| facade::notice_reply(&core, &NoticeReplyEvent { pane_key: a.pane.clone(), item_id: a.item.clone(), stamp: a.stamp.clone(), text: a.text.clone() });
    let out = run(&ask("p1", "i1"), &send, &rec, &labels());
    assert_eq!(out, Outcome::Refused(Refusal::Changed));
    assert_eq!(typed.load(Ordering::SeqCst), 0);
    let shown = format!("{:?}{}", rec.posted(), log_line(out));
    assert!(shown.contains("Not sent") && !shown.contains("hunter2"), "{shown}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_stopped_core_reports_unavailable() {
    let slot = CoreSlot::new();
    slot.shutdown();
    let rec = RecordingNotifier::default();
    let out = run(&ask("p1", "i1"), &|a| send_reply(&slot, a), &rec, &labels());
    assert_eq!(out, Outcome::Refused(Refusal::Unavailable));
    assert_eq!(rec.posted()[0].body, "unavailable");
}
