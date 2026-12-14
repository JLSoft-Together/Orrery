use std::io::Cursor;

use base64::Engine;
use image::{ImageFormat, Rgb, RgbImage};
use serde_json::{json, Value};

use super::rules::{self, Action, Target};
use super::{act, list, shot};
use crate::remote::test_util::TestHost;
use crate::state::lock;

fn snapshot() -> Value {
    json!({ "adb": "/sdk/adb", "devices": [
        { "id": "R58M123", "name": "Pixel 7", "state": "ready", "online": true, "transport": "usb" },
        { "id": "emulator-5554", "name": "Pixel 6 API 34", "state": "unauthorized", "online": true, "transport": "usb" },
        { "id": "old1", "name": "Old", "state": "offline", "online": false },
        { "id": "-bad", "name": "Bad", "state": "ready", "online": true },
    ] })
}

fn sessions() -> Value {
    json!([
        { "id": "s-old", "configName": "App", "startedAt": 10, "endedAt": 20, "apk": { "path": "/p/old.apk", "size": 5, "applicationId": "com.ex.app", "variant": "debug" } },
        { "id": "s-new", "configName": "App", "startedAt": 30, "endedAt": 40, "apk": { "path": "/p/new.apk", "size": 9, "applicationId": "com.ex.app", "variant": "debug" } },
        { "id": "s-flutter", "configName": "Game", "startedAt": 50, "endedAt": null, "appId": "com.ex.game" },
        { "id": "s-aab", "configName": "Rel", "startedAt": 5, "endedAt": 6, "apk": { "path": "/p/app.aab", "size": 1, "applicationId": "com.ex.rel", "variant": "release" } },
        { "id": "s-none", "configName": "Web", "startedAt": 60 },
    ])
}

fn host_with(screencap: Value, action: Value) -> TestHost {
    let host = TestHost::default();
    *lock(&host.viewer) = Some(Box::new(move |_, channel, _, accept| match channel {
        "ccm:dev-snapshot" => json!({ "raw": snapshot() }),
        "ccm:run-sessions" => json!({ "raw": sessions() }),
        "ccm:dev-screencap" => json!({ "raw": screencap.clone() }),
        "ccm:dev-clear-data" | "ccm:dev-reinstall" if !accept.iter().any(|k| k == "dk") => json!({ "needsConfirm": { "title": "t", "detail": "d", "ok": "o", "cancel": "c", "key": "dk" } }),
        _ => json!({ "raw": action.clone() }),
    }));
    host
}

fn channels(host: &TestHost) -> Vec<(String, Value)> {
    lock(&host.views).iter().map(|(_, c, a, _)| (c.clone(), a.clone())).collect()
}

fn png(w: u32, h: u32) -> Vec<u8> {
    let img = RgbImage::from_fn(w, h, |x, y| Rgb([(x / 5 % 256) as u8, (y / 10 % 256) as u8, 128]));
    let mut out = Vec::new();
    img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png).unwrap();
    out
}

#[test]
fn args_accept_only_clean_fields() {
    assert_eq!(rules::args("qa.devices", &json!({ "evil": 1 })), Some(json!([{}])));
    assert_eq!(rules::args("qa.shot", &json!({ "device": "R58M123", "path": "/x" })), Some(json!([{ "device": "R58M123" }])));
    assert_eq!(rules::args("qa.shot", &json!({ "device": "-s" })), None);
    assert_eq!(rules::args("qa.shot", &json!({ "device": "a b" })), None);
    assert_eq!(rules::args("qa.act", &json!({ "device": "R58M123", "action": "install", "session": "s-new", "apk": "/evil.apk" })), Some(json!([{ "device": "R58M123", "action": "install", "session": "s-new" }])));
    assert_eq!(rules::args("qa.act", &json!({ "device": "R58M123", "action": "rm", "session": "s" })), None);
    assert_eq!(rules::args("qa.act", &json!({ "device": "R58M123", "action": "launch", "session": "../x" })), None);
    assert_eq!(rules::args("qa.act", &json!({ "device": "R58M123", "action": "launch" })), None);
    assert_eq!(rules::args("qa.nope", &json!({})), None);
    assert_eq!(rules::with_full(json!([{}]), true), json!([{ "full": true }]));
}

#[test]
fn devices_list_only_online_rows_with_safe_ids() {
    let d = rules::devices_of(&snapshot());
    assert_eq!(d.len(), 2);
    assert_eq!(d[0]["id"], "R58M123");
    assert_eq!(d[0]["ready"], true);
    assert_eq!(d[1]["emulator"], true);
    assert_eq!(d[1]["ready"], false);
    assert_eq!(rules::ready_name(&snapshot(), "R58M123").as_deref(), Some("Pixel 7"));
    assert_eq!(rules::ready_name(&snapshot(), "emulator-5554"), None);
    assert_eq!(rules::ready_name(&snapshot(), "old1"), None);
}

#[test]
fn apps_keep_the_newest_build_per_package_and_never_send_paths() {
    let apps = rules::apps_of(&sessions());
    let pkgs: Vec<&str> = apps.iter().map(|a| a["pkg"].as_str().unwrap()).collect();
    assert_eq!(pkgs, ["com.ex.game", "com.ex.app", "com.ex.rel"]);
    assert_eq!(apps[1]["session"], "s-new");
    assert_eq!(apps[1]["install"], true);
    assert_eq!(apps[1]["size"], 9);
    assert_eq!(apps[0]["install"], false);
    assert_eq!(apps[2]["install"], false);
    assert!(!serde_json::to_string(&apps).unwrap().contains("/p/"));
    assert_eq!(rules::target_of(&sessions(), "s-new"), Some(Target { pkg: "com.ex.app".into(), apk: Some("/p/new.apk".into()), variant: "debug".into() }));
    assert_eq!(rules::target_of(&sessions(), "s-none"), None);
    assert_eq!(rules::target_of(&sessions(), "nope"), None);
}

#[test]
fn package_names_are_checked() {
    assert!(rules::valid_pkg("com.ex.app_2"));
    assert!(!rules::valid_pkg("com"));
    assert!(!rules::valid_pkg("com.1ex"));
    assert!(!rules::valid_pkg("com.ex;rm"));
    assert!(!rules::valid_pkg(""));
}

#[test]
fn list_reports_devices_apps_and_role() {
    let host = host_with(json!({}), json!({}));
    let env = list(&host, "remote:a:n", &[], &json!([{ "full": false }]));
    let raw = &env["raw"];
    assert_eq!(raw["adb"], true);
    assert_eq!(raw["full"], false);
    assert_eq!(raw["devices"].as_array().unwrap().len(), 2);
    assert_eq!(raw["apps"].as_array().unwrap().len(), 3);
}

#[test]
fn install_asks_on_the_phone_first_then_installs_the_desktop_path() {
    let host = host_with(json!({}), json!({ "ok": true }));
    let args = json!([{ "device": "R58M123", "action": "install", "session": "s-new" }]);
    let env = act(&host, "remote:a:n", &[], &args);
    let needs = &env["needsConfirm"];
    assert!(needs["detail"].as_str().unwrap().contains("com.ex.app (debug)"));
    assert!(needs["detail"].as_str().unwrap().contains("Pixel 7"));
    assert!(!channels(&host).iter().any(|(c, _)| c == "ccm:dev-install"));
    let key = needs["key"].as_str().unwrap().to_owned();
    let env = act(&host, "remote:a:n", &[key], &args);
    assert_eq!(env, json!({ "raw": { "ok": true } }));
    let call = channels(&host).into_iter().find(|(c, _)| c == "ccm:dev-install").unwrap();
    assert_eq!(call.1, json!(["R58M123", "/p/new.apk"]));
}

#[test]
fn clear_and_reinstall_go_through_the_desktop_confirm() {
    let host = host_with(json!({}), json!({ "ok": false, "error": "uninstall-failed", "detail": "error: device 'R58M123' failed" }));
    let clear = json!([{ "device": "R58M123", "action": "clear", "session": "s-flutter" }]);
    assert_eq!(act(&host, "o", &[], &clear)["needsConfirm"]["key"], "dk");
    let re = json!([{ "device": "R58M123", "action": "reinstall", "session": "s-new" }]);
    assert_eq!(act(&host, "o", &["dk".into()], &re), json!({ "raw": { "ok": false, "error": "uninstall-failed" } }));
    let call = channels(&host).into_iter().filter(|(c, _)| c == "ccm:dev-reinstall").last().unwrap();
    assert_eq!(call.1, json!(["R58M123", "com.ex.app", "/p/new.apk"]));
}

#[test]
fn act_refuses_unready_devices_missing_builds_and_unknown_sessions() {
    let host = host_with(json!({}), json!({ "ok": true }));
    let on = |device: &str, action: &str, session: &str| act(&host, "o", &[], &json!([{ "device": device, "action": action, "session": session }]));
    assert_eq!(on("emulator-5554", "launch", "s-new"), json!({ "raw": { "ok": false, "error": "not-connected" } }));
    assert_eq!(on("R58M123", "install", "s-flutter"), json!({ "raw": { "ok": false, "error": "no-apk" } }));
    assert_eq!(on("R58M123", "reinstall", "s-aab"), json!({ "raw": { "ok": false, "error": "no-apk" } }));
    assert_eq!(on("R58M123", "launch", "gone"), json!({ "error": "notFound" }));
    assert_eq!(on("R58M123", "launch", "s-flutter"), json!({ "raw": { "ok": true } }));
    let call = channels(&host).into_iter().find(|(c, _)| c == "ccm:dev-open-app").unwrap();
    assert_eq!(call.1, json!(["R58M123", "com.ex.game"]));
}

#[test]
fn shot_sends_one_small_jpeg_and_hides_adb_detail() {
    let data = format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png(1080, 2400)));
    let host = host_with(json!({ "ok": true, "png": data, "width": 1080, "height": 2400 }), json!({}));
    let env = shot(&host, "o", &[], &json!([{ "device": "R58M123" }]));
    let raw = &env["raw"];
    assert_eq!(raw["h"], 1280);
    assert_eq!(raw["w"], 576);
    let bytes = base64::engine::general_purpose::STANDARD.decode(raw["jpeg"].as_str().unwrap()).unwrap();
    assert!(bytes.len() <= super::shot::MAX_BYTES);
    assert_eq!(&bytes[..2], &[0xFF, 0xD8]);
    let failed = host_with(json!({ "ok": false, "error": "secure", "detail": "R58M123 secure layer" }), json!({}));
    assert_eq!(shot(&failed, "o", &[], &json!([{ "device": "R58M123" }])), json!({ "raw": { "ok": false, "error": "secure" } }));
    let broken = host_with(json!({ "ok": true, "png": "data:image/png;base64,AAAA" }), json!({}));
    assert_eq!(shot(&broken, "o", &[], &json!([{ "device": "R58M123" }])), json!({ "raw": { "ok": false, "error": "capture-failed" } }));
}

#[test]
fn fit_keeps_the_aspect_and_never_grows() {
    assert_eq!(super::shot::fit(1080, 2400, 1280), (576, 1280));
    assert_eq!(super::shot::fit(2400, 1080, 960), (960, 432));
    assert_eq!(super::shot::fit(500, 300, 1280), (500, 300));
    assert_eq!(super::shot::fit(0, 0, 720), (1, 1));
}

#[test]
fn the_access_log_gets_one_row_per_finished_control() {
    let cmd = json!({ "action": "install" });
    assert_eq!(rules::log_of("qa.act", &cmd, &json!({ "ok": true, "data": { "ok": true } })), Some(("ok", "qa_install")));
    assert_eq!(rules::log_of("qa.act", &cmd, &json!({ "ok": true, "data": { "ok": false, "error": "timeout" } })), Some(("fail", "qa_install")));
    assert_eq!(rules::log_of("qa.act", &cmd, &json!({ "needsConfirm": {} })), None);
    assert_eq!(rules::log_of("qa.act", &cmd, &json!({ "ok": true, "cancelled": true })), None);
    assert_eq!(rules::log_of("qa.shot", &json!({}), &json!({ "ok": true, "data": {} })), Some(("ok", "qa_shot")));
    assert_eq!(rules::log_of("qa.devices", &json!({}), &json!({ "ok": true })), None);
    assert_eq!(rules::log_of("fs.read", &json!({}), &json!({ "ok": true })), None);
    for a in ["install", "launch", "clear", "reinstall"] {
        assert_eq!(Action::parse(a).unwrap().as_str(), a);
        assert!(Action::parse(a).unwrap().channel().starts_with("ccm:dev-"));
    }
}

#[test]
fn control_needs_full_and_the_list_is_readable() {
    use crate::remote::role::{need_of, Need, Role};
    assert_eq!(need_of("qa.devices"), Some(Need::Read));
    for t in ["qa.shot", "qa.act"] {
        assert_eq!(need_of(t), Some(Need::Full), "{t}");
        assert!(!Role::Chat.allows(t) && !Role::View.allows(t), "{t}");
    }
}
