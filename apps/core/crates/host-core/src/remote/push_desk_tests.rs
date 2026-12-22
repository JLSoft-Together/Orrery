use std::collections::VecDeque;

use serde_json::json;

use super::devices::{Device, Devices};
use super::fcm::Outcome;
use super::push_web_tests::{add_web, open, sub, web_rig};
use crate::sync::lock;

const APPLE: &str = "https://web.push.apple.com/QGc1aBcDeF";

#[test]
fn the_desktop_can_only_block_and_the_block_outlives_everything_but_revoking() {
    let (rig, ctx, _http) = web_rig("wp-desk-content");
    add_web(&ctx, "w", APPLE, "en", false);
    let job = || ctx.push_targets(|_| true).remove(0);
    assert_eq!(rig.remote.push_device(&json!({ "deviceId": "w", "content": true })), json!({ "ok": true, "content": true }));
    assert!(!job().content);
    lock(&ctx.devices).set_web_push("w", sub(APPLE), "en", Vec::new(), true);
    assert!(job().content);
    assert_eq!(rig.remote.push_device(&json!({ "deviceId": "w", "content": false }))["ok"], true);
    assert!(!job().content);
    let shown = rig.remote.status()["devices"][0].clone();
    assert_eq!((&shown["pushContent"], &shown["pushContentPhone"], &shown["pushContentBlocked"]), (&json!(false), &json!(true), &json!(true)));
    let blocked = || Devices::load(&rig.dir).find("w").unwrap().push_content_block;
    lock(&ctx.devices).set_web_push("w", sub(APPLE), "en", Vec::new(), false);
    lock(&ctx.devices).set_web_push("w", sub(APPLE), "en", Vec::new(), true);
    lock(&ctx.devices).set_push_mute("w", "token-2", "en", Vec::new());
    lock(&ctx.devices).clear_push_token("token-2");
    lock(&ctx.devices).set_push_off("w", true);
    lock(&ctx.devices).set_push_off("w", false);
    lock(&ctx.devices).clear_push("w");
    let again = lock(&ctx.devices).find("w").unwrap().clone();
    lock(&ctx.devices).add(Device { push_content_block: false, ..again });
    assert!(blocked());
    ctx.revoke(&["w".to_owned()]);
    add_web(&ctx, "w", APPLE, "en", true);
    assert!(!blocked());
    assert_eq!(rig.remote.push_device(&json!({ "deviceId": "w", "content": "yes" })), json!({ "ok": false, "error": "invalid" }));
    assert_eq!(rig.remote.push_device(&json!({ "deviceId": "zz", "content": true })), json!({ "ok": false, "error": "no_device" }));
}

#[test]
fn blocking_after_a_job_is_queued_or_between_retries_sends_no_content() {
    let (rig, ctx, http) = web_rig("wp-desk-late");
    add_web(&ctx, "w", APPLE, "en", true);
    let queued = ctx.push_targets(|_| true).remove(0);
    let job = super::push::Job { kind: "attention", pane: "p1".into(), ..queued };
    rig.remote.push_device(&json!({ "deviceId": "w", "content": false }));
    assert_eq!(ctx.deliver(&job), Outcome::Sent);
    let plain = open(&lock(&http.calls)[0].2);
    rig.remote.push_device(&json!({ "deviceId": "w", "content": true }));
    lock(&http.calls).clear();
    *lock(&http.codes) = VecDeque::from([Some(503), Some(201)]);
    let c = ctx.clone();
    *lock(&http.after) = Some(Box::new(move || lock(&c.devices).set_content_block("w", true)));
    let apk = super::push::Job { kind: "apk", pane: String::new(), ..job.clone() };
    assert_eq!(ctx.deliver(&job), Outcome::Sent);
    {
        let calls = lock(&http.calls);
        assert_eq!(calls.len(), 2);
        assert_ne!(open(&calls[0].2), plain);
        assert_eq!(open(&calls[1].2), plain);
    }
    lock(&http.calls).clear();
    assert_eq!(ctx.deliver(&apk), Outcome::Fail("no_content"));
    assert!(lock(&http.calls).is_empty());
    assert!(ctx.offer_targets().is_empty());
    assert_eq!(ctx.queue_apk(vec![super::push::Job { content: false, ..apk }], &json!({ "url": "x" }), std::time::Instant::now()), 0);
}
