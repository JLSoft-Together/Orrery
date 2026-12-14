use serde_json::{json, Value};

use super::access_log::{mask_ip, AccessLog, Entry, ACCESS_FILE, ACCESS_MAX, MERGE_SECS, MINE_MAX};
use super::config::now_secs;
use super::devices::Device;
use super::phone_ws::SUMMARY_GET;
use super::role::Role;
use super::test_util::*;
use crate::state::lock;

fn ok_row(at: u64, dev: &str, ip: &str, result: &str) -> Entry {
    let mut e = Entry::row(at, ip.to_owned(), "relay", result, "session");
    e.dev = Some(dev.to_owned());
    e.device = Some("Phone".to_owned());
    e.country = Some("VN".to_owned());
    e
}

#[test]
fn a_phone_that_reconnects_in_a_loop_folds_into_one_row_per_kind() {
    let log = AccessLog::load(&temp_dir("access-merge"));
    log.push(ok_row(10, "keep", "203.0.113.1", "ok"));
    for i in 0..1000u64 {
        log.push(ok_row(100 + i, "loop", "198.51.100.7", "ok"));
        log.push(ok_row(100 + i, "loop", "198.51.100.7", "closed"));
    }
    let rows = log.rows();
    assert_eq!(rows.len(), 3, "{rows:?}");
    assert_eq!((rows[0].result.as_str(), rows[0].n), ("closed", 1000));
    assert_eq!((rows[1].result.as_str(), rows[1].n), ("ok", 1000));
    assert_eq!(rows[2].dev.as_deref(), Some("keep"));
    log.push(ok_row(1099 + MERGE_SECS + 1, "loop", "198.51.100.7", "ok"));
    assert_eq!(log.rows().len(), 4);
}

#[test]
fn failures_never_push_device_rows_out_and_the_ring_stops_at_500() {
    let log = AccessLog::load(&temp_dir("access-noise"));
    for i in 0..250u64 {
        log.push(ok_row(i, &format!("d{i}"), "203.0.113.1", "ok"));
    }
    for i in 0..2000u64 {
        log.push(Entry::row(1000 + i, format!("10.{}.{}.{}", i / 65_536, (i / 256) % 256, i % 256), "lan", "fail", "device"));
    }
    let rows = log.rows();
    assert_eq!(rows.iter().filter(|r| r.dev.is_some()).count(), 250);
    assert_eq!(rows.iter().filter(|r| r.dev.is_none()).count(), ACCESS_MAX - 250);
    for i in 0..400u64 {
        log.push(ok_row(5000 + i, &format!("e{i}"), "203.0.113.1", "ok"));
    }
    assert_eq!(log.rows().len(), ACCESS_MAX);
}

#[test]
fn the_log_survives_a_restart_and_a_newer_file_version_is_ignored() {
    let dir = temp_dir("access-persist");
    let log = AccessLog::load(&dir);
    log.push(ok_row(now_secs(), "a", "203.0.113.9", "ok"));
    let again = AccessLog::load(&dir);
    assert_eq!(again.rows().len(), 1);
    assert_eq!(again.rows()[0].ip, "203.0.113.9");
    std::fs::write(dir.join(ACCESS_FILE), json!({ "v": 99, "rows": [] }).to_string()).unwrap();
    assert!(AccessLog::load(&dir).rows().is_empty());
}

#[test]
fn a_phone_sees_only_its_own_rows_with_the_ip_cut() {
    assert_eq!(mask_ip("203.0.113.77"), "203.0.x.x");
    assert_eq!(mask_ip("2001:db8:1:2::9"), "2001:db8::x");
    assert_eq!(mask_ip("?"), "?");
    let log = AccessLog::load(&temp_dir("access-mine"));
    for i in 0..40u64 {
        log.push(ok_row(i * (MERGE_SECS + 1), "me", "203.0.113.77", "ok"));
    }
    log.push(ok_row(99_999, "other", "198.51.100.1", "ok"));
    let mine = log.mine("me", MINE_MAX);
    assert_eq!(mine.len(), MINE_MAX);
    assert!(mine.iter().all(|r| r["ip"] == "203.0.x.x" && r.get("device").is_none()));
    assert!(!serde_json::to_string(&mine).unwrap().contains("113.77"));
}

#[test]
fn a_session_logs_open_and_close_and_the_phone_reads_its_own_rows() {
    let rig = rig("access-session", "", false);
    rig.remote.enable(true);
    *lock(&rig.host.answer_with) = Some(Box::new(|action, _| match action {
        SUMMARY_GET => Some(json!({ "rev": 1, "tabs": [] })),
        _ => Some(json!({ "ok": true })),
    }));
    let phone = Phone::new("acc");
    {
        let ctx = rig.remote.ctx().unwrap();
        let mut devices = lock(&ctx.devices);
        assert!(devices.add(Device::new(&phone.id, "Phone", phone.key.public(), now_secs())));
        devices.set_role(&phone.id, Role::View);
    }
    let desktop = rig.desktop_key();
    runtime().block_on(async {
        let (mut ws, mut t) = session(rig.addr(), &desktop, &phone).await.unwrap();
        hello(&mut ws, &mut t).await;
        send_json(&mut ws, &mut t, json!({ "id": "a", "t": "access.mine" })).await;
        let reply = until_json(&mut ws, &mut t, |v| v["re"] == "a").await;
        assert_eq!(reply["ok"], true, "{reply}");
        let rows = reply["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!((rows[0]["result"].as_str(), rows[0]["ip"].as_str()), (Some("ok"), Some("127.0.x.x")));
    });
    let log = rig.remote.guard_call(&json!({}))["state"]["log"].clone();
    let mine: Vec<&Value> = log.as_array().unwrap().iter().filter(|r| r["dev"] == phone.id.as_str()).collect();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    let mut results: Vec<String> = mine.iter().map(|r| r["result"].as_str().unwrap_or("").to_owned()).collect();
    while !results.contains(&"closed".to_owned()) && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(20));
        let log = rig.remote.guard_call(&json!({}))["state"]["log"].clone();
        results = log.as_array().unwrap().iter().filter(|r| r["dev"] == phone.id.as_str()).map(|r| r["result"].as_str().unwrap_or("").to_owned()).collect();
    }
    assert!(results.contains(&"ok".to_owned()) && results.contains(&"closed".to_owned()), "{results:?}");
    rig.remote.enable(false);
}

#[test]
fn not_me_revokes_the_device_and_blocks_the_ip_even_while_it_is_live() {
    let rig = rig("access-not-me", "", false);
    let phone = Phone::new("nm");
    let ctx = rig.remote.ctx().unwrap();
    assert!(lock(&ctx.devices).add(Device::new(&phone.id, "Phone", phone.key.public(), now_secs())));
    ctx.guard.good_open("198.51.100.4".parse().unwrap(), now_secs());
    assert_eq!(rig.remote.guard_call(&json!({ "op": "block", "cidr": "198.51.100.4", "ttl": null }))["error"], "live");
    let reply = rig.remote.guard_call(&json!({ "op": "not-me", "device": phone.id, "ip": "198.51.100.4" }));
    assert_eq!(reply["ok"], true, "{reply}");
    assert!(lock(&ctx.devices).find(&phone.id).is_none());
    assert!(ctx.guard.manual_blocked("198.51.100.4".parse().unwrap(), now_secs()));
    assert_eq!(rig.remote.guard_call(&json!({ "op": "not-me", "ip": "127.0.0.1" }))["error"], "invalid");
    assert_eq!(rig.remote.guard_call(&json!({ "op": "not-me" }))["error"], "invalid");
}
