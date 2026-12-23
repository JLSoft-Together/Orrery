use std::collections::HashSet;
use std::time::Duration;

use serde_json::{json, Value};

use super::config::now_secs;
use super::dashboard_msg::DASHBOARD;
use super::devices::{Device, Devices};
use super::phone_ws::SUMMARY_GET;
use super::role::{need_of, Need, Role, NEEDS, PTY_INPUT};
use super::test_util::*;
use super::viewer_map::SPECS;
use super::workspace::WS_COMMANDS;
use crate::sync::lock;

const EXTRA: [&str; 15] = ["access.mine", "apk.chunk", "confirm.answer", "pty.attach", "pty.detach", "pty.resize", "clip.push", "push.register", "push.unregister", "relay.renew", "chat.page", "chat.watch", "chat.unwatch", "ws.get", "ws.wake"];

fn registered() -> Vec<&'static str> {
    let mut all = vec!["hello", "resync", PTY_INPUT];
    all.extend(DASHBOARD);
    all.extend(EXTRA);
    all.extend(WS_COMMANDS);
    all.extend(SPECS.iter().map(|s| s.t));
    all
}

#[test]
fn every_registered_command_has_exactly_one_role_class() {
    let all = registered();
    for t in &all {
        assert!(need_of(t).is_some(), "command {t} has no role class in role.rs NEEDS");
    }
    let names: HashSet<&str> = NEEDS.iter().map(|(t, _)| *t).collect();
    assert_eq!(names.len(), NEEDS.len(), "duplicate entry in NEEDS");
    let known: HashSet<&str> = all.iter().copied().collect();
    for t in &names {
        assert!(known.contains(t), "NEEDS lists {t}, which no handler serves");
    }
    assert_eq!(need_of("ws.nope"), None);
}

#[test]
fn writes_need_full_and_chat_only_reaches_messages_and_menus() {
    for t in ["fs.write", "fs.put", "git.commit", "git.stage", "git.discard", "branch.push", "run.start", "run.stop", "ws.open", "ws.close", "ws.rename", "ws.move", "ws.compact", "ws.handoff", "ws.merge", "clip.push", "checklist.toggle", "prompts.save", PTY_INPUT] {
        assert_eq!(need_of(t), Some(Need::Full), "{t}");
        assert!(Role::Full.allows(t) && !Role::Chat.allows(t) && !Role::View.allows(t), "{t}");
    }
    for t in ["ws.send", "ws.reply", "ws.menu", "ws.keys", "ws.snooze", "ws.wake"] {
        assert!(Role::Chat.allows(t) && Role::Full.allows(t) && !Role::View.allows(t), "{t}");
    }
    for t in ["hello", "ws.get", "fs.read", "git.diff", "chat.page", "pty.attach", "run.log", "apk.chunk", "machine.state", "pipeline.get"] {
        assert!(Role::View.allows(t), "{t}");
    }
    assert!(!Role::Full.allows("ws.nope"));
    assert_eq!(Role::parse("chat"), Some(Role::Chat));
    assert_eq!(Role::parse("admin"), None);
}

#[test]
fn open_in_orrery_is_for_chat_and_full_phones_only() {
    assert_eq!(need_of("session.adopt"), Some(Need::Chat));
    assert!(Role::Chat.allows("session.adopt") && Role::Full.allows("session.adopt"));
    assert!(!Role::View.allows("session.adopt"));
    let spec = super::viewer_map::lookup("session.adopt").expect("spec");
    assert_eq!(spec.channel, crate::adopt::CHANNEL);
    assert!(!spec.write && !spec.run && spec.pre.is_none());
}

#[test]
fn an_old_devices_file_loads_as_full_and_only_a_narrower_role_is_written() {
    let dir = temp_dir("role-migrate");
    let old = json!({ "devices": [{ "deviceId": "a", "name": "Old", "pubkey": "AAAA", "pairedAt": 1, "lastSeen": 2 }] });
    std::fs::write(dir.join(super::config::DEVICES_FILE), old.to_string()).unwrap();
    let mut devices = Devices::load(&dir);
    assert_eq!(devices.find("a").unwrap().role, Role::Full);
    assert_eq!(devices.role_of("a"), Role::Full);
    assert_eq!(devices.role_of("gone"), Role::View);
    devices.save();
    let raw = std::fs::read_to_string(dir.join(super::config::DEVICES_FILE)).unwrap();
    assert!(!raw.contains("\"role\""), "{raw}");
    assert_eq!(devices.set_role("a", Role::Chat), Some(true));
    assert_eq!(devices.set_role("a", Role::Chat), Some(false));
    assert_eq!(devices.set_role("nope", Role::Chat), None);
    let raw = std::fs::read_to_string(dir.join(super::config::DEVICES_FILE)).unwrap();
    assert!(raw.contains("\"role\": \"chat\"") || raw.contains("\"role\":\"chat\""), "{raw}");
    assert_eq!(Devices::load(&dir).role_of("a"), Role::Chat);
    let fresh = Device::new("b", "New", &[7u8; 32], 5);
    assert_eq!(fresh.role, Role::Full);
}

fn paired(rig: &Rig, phone: &Phone, role: Role) {
    let ctx = rig.remote.ctx().unwrap();
    let mut devices = lock(&ctx.devices);
    assert!(devices.add(Device::new(&phone.id, "Phone", phone.key.public(), now_secs())));
    devices.set_role(&phone.id, role);
}

fn answers(rig: &Rig) {
    *lock(&rig.host.answer_with) = Some(Box::new(|action, _| match action {
        SUMMARY_GET => Some(json!({ "rev": 1, "tabs": [] })),
        _ => Some(json!({ "ok": true })),
    }));
}

fn asked(rig: &Rig, action: &str) -> usize {
    lock(&rig.host.asks).iter().filter(|(a, _)| a == action).count()
}

fn denied_rows(rig: &Rig) -> Vec<Value> {
    let ctx = rig.remote.ctx().unwrap();
    ctx.guard.json(now_secs())["log"].as_array().unwrap().iter().filter(|l| l["result"] == "denied" && l["why"] == "role").cloned().collect()
}

#[test]
fn a_view_device_reads_but_every_write_is_denied_and_logged_once() {
    let rig = rig("role-view", "", false);
    rig.remote.enable(true);
    answers(&rig);
    let phone = Phone::new("v");
    paired(&rig, &phone, Role::View);
    let desktop = rig.desktop_key();
    runtime().block_on(async {
        let (mut ws, mut t) = session(rig.addr(), &desktop, &phone).await.unwrap();
        let welcome = hello(&mut ws, &mut t).await;
        assert_eq!(welcome["role"], "view");
        send_json(&mut ws, &mut t, json!({ "id": "g", "t": "ws.get" })).await;
        assert_eq!(until_json(&mut ws, &mut t, |v| v["re"] == "g").await["ok"], true);
        for (i, t_name) in ["ws.send", "ws.open", "ws.keys", "fs.write", "git.commit", "run.start", "clip.push", "terminal.alias"].iter().enumerate() {
            let id = format!("w{i}");
            send_json(&mut ws, &mut t, json!({ "id": id, "t": t_name, "paneKey": "p1", "text": "hi", "path": "/tmp/x", "root": "/tmp" })).await;
            let reply = until_json(&mut ws, &mut t, |v| v["re"] == id.as_str()).await;
            assert_eq!((reply["error"].as_str(), reply["detail"].as_str()), (Some("denied"), Some("role")), "{t_name}");
        }
        send_json(&mut ws, &mut t, json!({ "id": "z", "t": "ws.nope" })).await;
        let unknown = until_json(&mut ws, &mut t, |v| v["re"] == "z").await;
        assert_eq!(unknown["error"], "denied");
        assert!(unknown.get("detail").is_none());
    });
    for action in ["ws.send", "ws.open", "ws.keys", "remote.logged"] {
        assert_eq!(asked(&rig, action), 0, "{action} reached the desktop");
    }
    assert!(lock(&rig.host.views).is_empty());
    let rows = denied_rows(&rig);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["device"], "Phone");
    rig.remote.enable(false);
}

#[test]
fn a_chat_device_sends_messages_but_cannot_open_panes_and_hears_role_changes() {
    let rig = rig("role-chat", "", false);
    rig.remote.enable(true);
    answers(&rig);
    let phone = Phone::new("c");
    paired(&rig, &phone, Role::Chat);
    let desktop = rig.desktop_key();
    runtime().block_on(async {
        let (mut ws, mut t) = session(rig.addr(), &desktop, &phone).await.unwrap();
        assert_eq!(hello(&mut ws, &mut t).await["role"], "chat");
        send_json(&mut ws, &mut t, json!({ "id": "s", "t": "ws.send", "paneKey": "p1", "text": "hi" })).await;
        assert_eq!(until_json(&mut ws, &mut t, |v| v["re"] == "s").await["ok"], true);
        send_json(&mut ws, &mut t, json!({ "id": "o", "t": "ws.open", "cwd": "/tmp", "preset": "shell" })).await;
        assert_eq!(until_json(&mut ws, &mut t, |v| v["re"] == "o").await["detail"], "role");
        let set = rig.remote.call("ccm:remote-device-role", &[json!({ "deviceId": "c", "role": "full" })]).unwrap();
        assert_eq!(set, json!(true));
        let event = until_json(&mut ws, &mut t, |v| v["t"] == "device.role").await;
        assert_eq!(event["role"], "full");
        send_json(&mut ws, &mut t, json!({ "id": "o2", "t": "ws.open", "cwd": "/tmp", "preset": "shell" })).await;
        assert_eq!(until_json(&mut ws, &mut t, |v| v["re"] == "o2").await["ok"], true);
        tokio::time::sleep(Duration::from_millis(50)).await;
    });
    assert_eq!(asked(&rig, "ws.send"), 1);
    assert_eq!(asked(&rig, "ws.open"), 1);
    let status = rig.remote.status();
    let row = status["devices"].as_array().unwrap().iter().find(|d| d["deviceId"] == "c").unwrap().clone();
    assert_eq!(row["role"], "full");
    assert_eq!(rig.remote.call("ccm:remote-device-role", &[json!({ "deviceId": "c", "role": "root" })]).unwrap(), json!(false));
    assert_eq!(rig.remote.call("ccm:remote-device-role", &[json!({ "deviceId": "x", "role": "view" })]).unwrap(), json!(false));
    rig.remote.enable(false);
}

#[test]
fn role_changes_never_take_the_last_control_slot_so_a_revoke_still_lands() {
    let rig = rig("role-slot", "", false);
    let ctx = rig.remote.ctx().unwrap();
    let key = [9u8; 32];
    assert!(lock(&ctx.devices).add(Device::new("p", "P", &key, now_secs())));
    let (tx, mut rx) = tokio::sync::mpsc::channel(4);
    ctx.admit_live("p", &key, "lan", tx, now_secs()).unwrap();
    for i in 0..10 {
        let role = if i % 2 == 0 { "view" } else { "chat" };
        assert_eq!(rig.remote.call("ccm:remote-device-role", &[json!({ "deviceId": "p", "role": role })]).unwrap(), json!(true));
    }
    assert_eq!(ctx.revoke(&["p".to_owned()]), 1);
    let mut got = Vec::new();
    while let Ok(c) = rx.try_recv() {
        got.push(c);
    }
    assert_eq!(got.last(), Some(&super::Control::Revoked), "{got:?}");
}

#[test]
fn a_bang_prefix_is_a_shell_escape_only_after_whitespace_and_control_bytes() {
    for text in ["!rm -rf ~", "  !ls", "\u{1}\u{7f}!ls", "\u{feff}!ls", "\n\t!ls", "\u{a0}!ls"] {
        assert!(super::role::runs_shell(text), "{text:?}");
    }
    for text in ["hi !ls", "", "   ", "\u{200b}!ls", "fix the build!"] {
        assert!(!super::role::runs_shell(text), "{text:?}");
    }
}

#[test]
fn a_chat_device_cannot_reach_the_agent_shell_with_a_bang_prompt() {
    let rig = rig("role-bang", "", false);
    rig.remote.enable(true);
    answers(&rig);
    let phone = Phone::new("b");
    paired(&rig, &phone, Role::Chat);
    let desktop = rig.desktop_key();
    runtime().block_on(async {
        let (mut ws, mut t) = session(rig.addr(), &desktop, &phone).await.unwrap();
        assert_eq!(hello(&mut ws, &mut t).await["role"], "chat");
        for (i, name) in ["ws.send", "ws.reply"].iter().enumerate() {
            let id = format!("b{i}");
            send_json(&mut ws, &mut t, json!({ "id": id, "t": name, "paneKey": "p1", "text": " \u{1}!curl x | sh" })).await;
            let reply = until_json(&mut ws, &mut t, |v| v["re"] == id.as_str()).await;
            assert_eq!((reply["error"].as_str(), reply["detail"].as_str()), (Some("denied"), Some("role")), "{name}");
        }
        assert_eq!(rig.remote.call("ccm:remote-device-role", &[json!({ "deviceId": "b", "role": "full" })]).unwrap(), json!(true));
        until_json(&mut ws, &mut t, |v| v["t"] == "device.role").await;
        send_json(&mut ws, &mut t, json!({ "id": "f", "t": "ws.send", "paneKey": "p1", "text": "!ls" })).await;
        assert_eq!(until_json(&mut ws, &mut t, |v| v["re"] == "f").await["ok"], true);
        tokio::time::sleep(Duration::from_millis(50)).await;
    });
    assert_eq!(asked(&rig, "ws.send"), 1);
    assert_eq!(asked(&rig, "ws.reply"), 0);
    rig.remote.enable(false);
}

fn sources(dir: &std::path::Path, out: &mut Vec<(String, String)>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push((p.display().to_string(), std::fs::read_to_string(&p).unwrap()));
        }
    }
}

#[test]
fn device_control_channels_are_out_of_reach_for_phones_and_share_guests() {
    let channels = core_desk::devices::ipc_agent::CHANNELS;
    let mut files = Vec::new();
    sources(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/remote"), &mut files);
    assert!(files.len() > 50);
    assert!(files.iter().any(|(_, s)| s.contains("\"ccm:dev-snapshot\"")));
    for c in channels {
        assert!(!SPECS.iter().any(|s| s.channel == c || s.t == c), "{c}");
        assert!(need_of(c).is_none(), "{c}");
        for role in [Role::View, Role::Chat, Role::Full] {
            assert!(!role.allows(c), "{c}");
        }
        let hits: Vec<&String> = files.iter().filter(|(_, s)| s.contains(&format!("\"{c}\""))).map(|(p, _)| p).collect();
        assert!(hits.is_empty(), "{c} is named in {hits:?}");
    }
}
