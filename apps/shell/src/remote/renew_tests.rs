use serde_json::{json, Value};

use super::config::now_secs;
use super::devices::{Device, EXPIRE_SECS};
use super::renew::{renew_refusal, RENEW_GAP};
use super::test_util::*;
use crate::state::lock;

async fn renew_twice(rig: &Rig, id: &str, token_exp: u64) -> (Value, Value) {
    let phone = Phone::new(id);
    let ctx = rig.remote.ctx().unwrap();
    {
        let mut devices = lock(&ctx.devices);
        assert!(devices.add(Device::new(&phone.id, "Phone", phone.key.public(), now_secs())));
        devices.set_token_exp(&phone.id, token_exp);
    }
    let (mut ws, mut t) = session(rig.addr(), &rig.desktop_key(), &phone).await.unwrap();
    send_json(&mut ws, &mut t, json!({ "id": "h1", "t": "hello", "proto": 1, "app": "pwa", "platform": "web", "caps": [] })).await;
    assert_eq!(recv_json(&mut ws, &mut t).await.unwrap()["ok"], true);
    let mut replies = Vec::new();
    for rid in ["r1", "r2"] {
        send_json(&mut ws, &mut t, json!({ "id": rid, "t": "relay.renew" })).await;
        loop {
            let msg = recv_json(&mut ws, &mut t).await.unwrap();
            assert_ne!(msg["t"], "relay.token", "{msg}");
            if msg["re"] == rid {
                replies.push(msg);
                break;
            }
        }
    }
    let second = replies.pop().unwrap();
    (replies.pop().unwrap(), second)
}

#[test]
fn relay_renew_issues_a_fresh_token_once_then_refuses_with_rate() {
    let rig = rig("renew-ok", "http://127.0.0.1:9", true);
    rig.remote.enable(true);
    let (reply, again) = runtime().block_on(renew_twice(&rig, "p-renew", now_secs() + 8 * 86_400));
    assert_eq!(reply["ok"], true);
    assert_eq!(reply["relay"], "http://127.0.0.1:9");
    assert!(reply["relayToken"].as_str().is_some_and(|t| t.len() > 40));
    let exp = reply["relayExp"].as_u64().unwrap();
    assert!(exp > now_secs() + 29 * 86_400);
    let ctx = rig.remote.ctx().unwrap();
    assert_eq!(lock(&ctx.devices).find("p-renew").unwrap().token_exp, exp);
    assert_eq!(again["ok"], false);
    assert_eq!(again["error"], "rate");
    assert!(again.get("relayToken").is_none());
    rig.remote.enable(false);
}

#[test]
fn relay_renew_without_a_registered_relay_is_refused() {
    let rig = rig("renew-none", "", false);
    rig.remote.enable(true);
    let (reply, _) = runtime().block_on(renew_twice(&rig, "p-none", now_secs() + 8 * 86_400));
    assert_eq!(reply["ok"], false);
    assert_eq!(reply["error"], "no_relay");
    rig.remote.enable(false);
}

#[test]
fn renew_refuses_unknown_devices_and_tokens_issued_within_the_gap() {
    let now = 1_000_000;
    assert_eq!(renew_refusal(None, now), Some("denied"));
    assert_eq!(renew_refusal(Some(now + EXPIRE_SECS), now), Some("rate"));
    assert_eq!(renew_refusal(Some(now + EXPIRE_SECS - RENEW_GAP + 1), now), Some("rate"));
    assert_eq!(renew_refusal(Some(now + EXPIRE_SECS - RENEW_GAP), now), None);
    assert_eq!(renew_refusal(Some(0), now), None);
}

#[test]
fn no_relay_token_is_issued_for_a_device_that_is_gone() {
    let rig = rig("renew-gone", "http://127.0.0.1:9", true);
    rig.remote.enable(true);
    let ctx = rig.remote.ctx().unwrap();
    assert!(ctx.relay_token("p-gone", now_secs()).is_none());
    rig.remote.enable(false);
}
