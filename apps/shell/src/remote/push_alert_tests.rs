use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::super::config::now_secs;
use super::super::devices::Device;
use super::super::fcm_tests::Fake;
use super::super::push_content::TEXT_MAX;
use super::super::push_seal::sealed_plain;
use super::super::push_tests::{ready, TOKEN_A, TOKEN_B};
use super::super::push_web::web_payload;
use super::super::test_util::*;
use super::alert::{alert_text, looks_serial, parse_clash, parse_crash, Alert, AlertGate, ALERT_GAP, CLASH_SAME};
use super::{kind_of, message, now_ms, title_body, Job};
use crate::state::lock;

fn add(rig: &Rig, id: &str, token: &str) {
    let ctx = rig.remote.ctx().unwrap();
    let phone = Phone::new(id);
    let mut devices = lock(&ctx.devices);
    assert!(devices.add(Device::new(id, id, phone.key.public(), now_secs())));
    assert!(devices.set_push(id, token, "en"));
}

fn summary() -> Value {
    json!({ "tabs": [{ "name": "Work", "project": "/Users/me/work/web", "panes": [{ "key": "p2", "terminalId": "t2", "agent": "claude", "title": "Fix api" }] }] })
}

fn clash_arg() -> Value {
    json!({ "file": "/Users/me/work/web/src/main.rs", "projects": ["/Users/me/work/api", "web"], "terminalId": "t2" })
}

fn crash_arg() -> Value {
    json!({ "app": "com.demo.app", "count": 3, "devices": ["Pixel 7", "R58M123ABCD", "emulator-5554", "192.168.1.9:5555"], "lines": ["java.lang.IllegalStateException: token=sk-abcdefghijklmnopqrstuvwxyz0123456789", "at com.demo.Main.run(Main.kt:42)", "at third.Frame(F.kt:1)"] })
}

#[test]
fn both_kinds_are_known_and_have_fixed_text_without_any_detail() {
    for kind in ["clash", "crash"] {
        assert_eq!(kind_of(kind), kind);
        for locale in ["en", "vi"] {
            let (title, body) = title_body(kind, locale);
            assert!(!title.is_empty() && !body.is_empty() && body.chars().count() <= TEXT_MAX);
            assert!(!title.contains('·') && !body.contains('—'));
        }
    }
}

#[test]
fn a_clash_keeps_only_base_names_masks_them_and_needs_two_projects() {
    let (alert, key, terminal) = parse_clash(&clash_arg()).unwrap();
    assert_eq!(alert, Alert::Clash { file: "main.rs".into(), from: "api".into(), to: "web".into(), more: 0 });
    assert_eq!(terminal, "t2");
    let (_, again, _) = parse_clash(&json!({ "file": "MAIN.rs", "projects": ["Web", "api"] })).unwrap();
    assert_eq!(key, again);
    assert_eq!(parse_clash(&json!({ "file": "a.rs", "projects": ["api", "API"] })), Err("invalid"));
    assert_eq!(parse_clash(&json!({ "file": "a.rs", "projects": ["api"] })), Err("invalid"));
    assert_eq!(parse_clash(&json!({ "file": "", "projects": ["a", "b"] })), Err("invalid"));
    let (title, body) = alert_text(&alert, false);
    assert_eq!(title, "File touched across projects");
    assert_eq!(body, "main.rs: api and web edited it within 10 min");
    let (_, vi) = alert_text(&Alert::Clash { file: "main.rs".into(), from: "api".into(), to: "web".into(), more: 2 }, true);
    assert_eq!(vi, "main.rs: api và web cùng sửa trong 10 phút (+2 file khác)");
    let long = Alert::Clash { file: "x".repeat(80), from: "y".repeat(40), to: "z".repeat(40), more: 9 };
    assert!(alert_text(&long, false).1.chars().count() <= TEXT_MAX);
}

#[test]
fn a_crash_is_three_masked_lines_with_device_names_but_never_a_serial() {
    let alert = parse_crash(&crash_arg()).unwrap();
    let Alert::Crash { devices, lines, .. } = &alert else { panic!() };
    assert_eq!(devices, &vec!["Pixel 7".to_owned()]);
    assert_eq!(lines.len(), 2);
    assert!(!lines[0].contains("sk-abcdefghijklmnopqrstuvwxyz0123456789"));
    let (title, body) = alert_text(&alert, false);
    assert_eq!(title, "com.demo.app crashed");
    assert_eq!(body.lines().count(), 3);
    assert!(body.starts_with("3x on Pixel 7\n"));
    assert!(body.chars().count() <= TEXT_MAX);
    let (vi_title, vi_body) = alert_text(&parse_crash(&json!({ "count": 1, "lines": ["boom"], "more": 2 })).unwrap(), true);
    assert_eq!(vi_title, "App bị crash (+2 lỗi khác)");
    assert_eq!(vi_body, "1 lần\nboom");
    assert_eq!(parse_crash(&json!({ "app": "x", "lines": [] })), Err("invalid"));
    for serial in ["R58M123ABCD", "emulator-5554", "10.0.0.2:5555", "0123456789ABCDEF"] {
        assert!(looks_serial(serial), "{serial}");
    }
    for name in ["Pixel 7", "SM-G991B", "Nexus", "Galaxy S24"] {
        assert!(!looks_serial(name), "{name}");
    }
}

#[test]
fn the_gate_merges_alerts_inside_a_minute_and_drops_the_same_file_for_ten() {
    let mut gate = AlertGate::default();
    let t0 = Instant::now();
    assert_eq!(gate.admit("clash", "a", t0), Some(0));
    assert_eq!(gate.admit("clash", "a", t0 + ALERT_GAP + Duration::from_secs(1)), None);
    assert_eq!(gate.admit("clash", "b", t0 + Duration::from_secs(5)), None);
    assert_eq!(gate.admit("clash", "c", t0 + Duration::from_secs(10)), None);
    assert_eq!(gate.admit("crash", "", t0 + Duration::from_secs(10)), Some(0), "each kind has its own minute");
    assert_eq!(gate.admit("clash", "d", t0 + ALERT_GAP), Some(2));
    assert_eq!(gate.admit("clash", "a", t0 + CLASH_SAME + Duration::from_secs(1)), Some(0));
}

#[test]
fn a_clash_push_goes_to_every_phone_on_the_alerts_channel_and_detail_rides_only_in_the_seal() {
    let rig = rig("g10-clash", "", false);
    assert_eq!(rig.remote.push_clash(&clash_arg()), json!({ "ok": false, "error": "off" }));
    let ctx = ready(&rig, Fake::ok());
    assert_eq!(ctx.push_clash(&clash_arg(), Instant::now()), Err("none"));
    add(&rig, "a", TOKEN_A);
    add(&rig, "b", TOKEN_B);
    ctx.board.publish(summary());
    assert_eq!(rig.remote.push_clash(&json!({ "file": "a.rs", "projects": ["x", "x"] })), json!({ "ok": false, "error": "invalid" }));
    assert_eq!(rig.remote.push_clash(&clash_arg()), json!({ "ok": true, "sent": 2 }));
    assert_eq!(ctx.push_clash(&clash_arg(), Instant::now()), Err("limit"));
    let jobs = ctx.take_push_jobs();
    assert_eq!(jobs.len(), 2);
    let job = &jobs[0];
    assert_eq!((job.kind, job.pane.as_str()), ("clash", "p2"));
    let m = message(job);
    let note = &m["message"]["android"]["notification"];
    assert_eq!(note["channel_id"], "alerts");
    assert_eq!(note["tag"], format!("{}:clash", ctx.machine_id()));
    assert_eq!(m["message"]["notification"]["title"], title_body("clash", "en").0);
    assert!(!m.to_string().contains("main.rs"));
    let sealed = Job { content: true, ..job.clone() };
    let (title, body) = ctx.notice(&sealed);
    assert_eq!(title, "File touched across projects");
    assert!(body.starts_with("main.rs: api and web"));
    let plain: Value = serde_json::from_slice(&sealed_plain(&sealed, &title, &body)).unwrap();
    assert_eq!(plain["p"], "p2");
    assert!(!plain.to_string().contains("/Users/"));
    assert_eq!(ctx.notice(&Job { content: false, ..job.clone() }).0, title_body("clash", "en").0);
    let web = web_payload(&sealed, &title, &body);
    assert_eq!(web["tag"], format!("{}:clash", ctx.machine_id()));
}

#[test]
fn a_crash_push_reaches_a_connected_phone_but_not_a_paused_one() {
    let rig = rig("g19-crash", "", false);
    let ctx = ready(&rig, Fake::ok());
    add(&rig, "a", TOKEN_A);
    add(&rig, "b", TOKEN_B);
    lock(&ctx.push).set_pause("b", Some(now_ms() + 60_000), now_ms());
    assert_eq!(rig.remote.push_crash(&json!({ "app": "x" })), json!({ "ok": false, "error": "invalid" }));
    assert_eq!(rig.remote.push_crash(&crash_arg()), json!({ "ok": true, "sent": 1 }));
    let jobs = ctx.take_push_jobs();
    assert_eq!(jobs.len(), 1);
    assert_eq!((jobs[0].device.as_str(), jobs[0].kind, jobs[0].pane.as_str()), ("a", "crash", ""));
    let m = message(&jobs[0]);
    assert_eq!(m["message"]["data"], json!({ "m": ctx.machine_id(), "k": "crash" }));
    assert_eq!(m["message"]["android"]["notification"]["channel_id"], "alerts");
    assert!(!m.to_string().contains("Pixel"));
    let (title, body) = ctx.notice(&Job { content: true, ..jobs[0].clone() });
    assert_eq!(title, "com.demo.app crashed");
    assert!(!body.contains("R58M123ABCD") && !body.contains("emulator-5554"));
}
