#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod rd;

use common::same;
use host_core::ipc::CallerPage;
use host_core::facade::config_from;
use host_core::testing::{lock, FakeUi, FakeWorkspace};
use host_core::{HostCore, ShellKind};
use rd::{assert_rows, check_fixtures, fixture_path, Row};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use ui_api::git::fwd::NoArgs;
use ui_api::local::*;

const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

struct Rig {
    core: Arc<HostCore>,
    ui: Arc<FakeUi>,
    dir: PathBuf,
}

fn temp_core(tag: &str) -> (Arc<HostCore>, PathBuf) {
    let dir = std::env::temp_dir().join(format!("ui-api-local-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let data = dir.to_string_lossy().into_owned();
    let get = move |k: &str| match k {
        "CCM_DATA_DIR" => Some(data.clone()),
        "CCM_PORT" => Some("0".to_owned()),
        _ => None,
    };
    let cfg = config_from("9.9.9", &[], &get).expect("config");
    (HostCore::prepare(cfg).expect("prepare"), dir)
}

fn rig(tag: &str) -> Rig {
    let (core, dir) = temp_core(tag);
    let ui = Arc::new(FakeUi::new().with_main(true));
    core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
    *lock(&ui.pick_answer) = Some(vec![dir.clone()]);
    Rig { core, ui, dir }
}

fn effects(r: &Rig) -> Value {
    json!({
        "badges": *lock(&r.ui.badges),
        "urls": *lock(&r.ui.urls),
        "backgrounds": *lock(&r.ui.backgrounds),
        "images": lock(&r.ui.clipboard_images).len(),
        "picks": lock(&r.ui.picks).iter().map(|p| (p.folder, p.start.is_some())).collect::<Vec<_>>(),
        "login": *lock(&r.ui.login),
        "locale": r.core.locale(),
        "tray": r.ui.tray_refreshes.load(Ordering::SeqCst) > 0,
    })
}

fn page<'a>(label: &'a str) -> CallerPage<'a> {
    CallerPage::of(label)
}

fn look() -> Value {
    json!({"canvas": "#101010", "surface": "#202020", "ink": "#eeeeee", "muted": "#999999", "faint": "#666666", "accent": "#3366ff", "dark": true})
}

fn calls(dir: &str, png_file: &str) -> Vec<(&'static str, &'static str, &'static str, Value)> {
    let data_url = format!("data:image/png;base64,{PNG}");
    let waiting = json!({"total": 2, "running": 1, "errors": 0, "items": []});
    vec![
        ("main", "ccm:pty-endpoint", "", json!([])),
        ("main", "ccm:editor-dirty", "", json!([["a.ts"], true])),
        ("main", "ccm:editor-dirty", "", json!([])),
        ("compact", "ccm:editor-dirty", "", json!([null, "x"])),
        ("main", "ccm:editor-save-reply", "", json!([7, true])),
        ("main", "ccm:editor-save-reply", "", json!([7.5, true])),
        ("main", "ccm:editor-save-reply", "", json!(["7", 1])),
        ("compact", "ccm:editor-save-reply", "", json!([8, false])),
        ("main", "ccm:pick-folder", "", json!([dir])),
        ("main", "ccm:pick-folder", "", json!(["relative"])),
        ("main", "ccm:pick-folder", "", json!([5])),
        ("main", "ccm:pick-folder", "", json!([])),
        ("main", "ccm:open-external", "", json!(["https://example.com/a"])),
        ("main", "ccm:open-external", "", json!(["HTTP://example.com"])),
        ("main", "ccm:open-external", "", json!(["file:///etc/passwd"])),
        ("main", "ccm:open-external", "", json!(["javascript:alert(1)"])),
        ("main", "ccm:open-external", "", json!([7])),
        ("main", "ccm:open-external", "", json!([])),
        ("main", "ccm:appearance", "", json!([look()])),
        ("main", "ccm:appearance", "", json!([look()])),
        ("main", "ccm:appearance", "", json!([{"canvas": "#fff"}])),
        ("main", "ccm:appearance", "", json!([7])),
        ("main", "ccm:appearance", "", json!([])),
        ("main", "ccm:locale", "", json!(["vi"])),
        ("main", "ccm:locale", "", json!(["en"])),
        ("main", "ccm:locale", "", json!(["fr"])),
        ("main", "ccm:locale", "", json!([3])),
        ("main", "ccm:login-item", "", json!([])),
        ("main", "ccm:login-item", "", json!([true])),
        ("main", "ccm:login-item", "", json!([false])),
        ("main", "ccm:login-item", "", json!(["yes"])),
        ("main", "ccm:orrery-reply", "a1", json!(["a1", {"ok": true}])),
        ("compact", "ccm:orrery-reply", "a1", json!(["a1", {"ok": false}])),
        ("main", "ccm:orrery-reply", "a2", json!([5, {"ok": true}])),
        ("main", "ccm:orrery-reply", "a2", json!(["a2"])),
        ("main", "ccm:orrery-ready", "", json!([])),
        ("compact", "ccm:orrery-ready", "", json!([])),
        ("main", "ccm:focus-reply", "focus", json!([true])),
        ("compact", "ccm:focus-reply", "focus", json!([true])),
        ("main", "ccm:focus-reply", "focus", json!(["true"])),
        ("main", "ccm:menu-toast-sync", "", json!([{"items": []}])),
        ("main", "ccm:menu-toast-sync", "", json!([])),
        ("compact", "ccm:menu-toast-sync", "", json!([null])),
        ("main", "ccm:badge", "", json!([3, true])),
        ("main", "ccm:badge", "", json!([5000, false])),
        ("main", "ccm:badge", "", json!([-1, true])),
        ("main", "ccm:badge", "", json!([2.5, "x"])),
        ("compact", "ccm:badge", "", json!([4, true])),
        ("main", "ccm:badge", "", json!([])),
        ("main", "ccm:tray-waiting", "", json!([waiting.clone()])),
        ("compact", "ccm:tray-waiting", "", json!([waiting])),
        ("main", "ccm:tray-waiting", "", json!([null])),
        ("main", "ccm:tray-waiting", "", json!([])),
        ("main", "ccm:clipboard-image", "", json!([data_url])),
        ("main", "ccm:clipboard-image", "", json!(["data:image/png;base64,AAAA"])),
        ("main", "ccm:clipboard-image", "", json!([7])),
        ("main", "ccm:clipboard-image", "", json!([])),
        ("main", "ccm:clipboard-image-file", "", json!([png_file])),
        ("main", "ccm:clipboard-image-file", "", json!(["relative.png"])),
        ("main", "ccm:clipboard-image-file", "", json!([3])),
        ("main", "ccm:clipboard-image-file", "", json!([])),
    ]
}

fn asked(r: &Rig, key: &str) -> Option<std::sync::mpsc::Receiver<Value>> {
    (!key.is_empty()).then(|| r.core.asks().open(key))
}

fn run(use_typed: bool) -> Vec<(String, Value, Value, Value, Value)> {
    let r = rig(if use_typed { "typed" } else { "old" });
    let png = r.dir.join("clip.png");
    std::fs::write(&png, base64_png()).unwrap();
    let dir = r.dir.to_string_lossy().to_string();
    let mut out = Vec::new();
    for (label, channel, key, args) in calls(&dir, &png.to_string_lossy()) {
        let rx = asked(&r, key);
        let list = args.as_array().cloned().unwrap_or_default();
        let got = if use_typed { ui_api::local::dispatch(&r.core, page(label), channel, &list).map_err(|e| e.to_string()) } else { host_core::ipc::dispatch(&r.core, page(label), channel, &list) };
        let reply = rx.and_then(|rx| rx.try_recv().ok()).unwrap_or(Value::Null);
        let mut output = match got {
            Ok(v) => v,
            Err(e) => json!({"__err": e}),
        };
        if channel == "ccm:pty-endpoint" && output.is_object() {
            output = json!({"url": "<ws>", "protocol": "<protocol>"});
        }
        if let Some(text) = output.as_str() {
            output = json!(text.replace(&dir, "<DIR>"));
        }
        let mut shown = args.clone();
        if let Some(s) = shown.get_mut(0).filter(|s| s.as_str().is_some_and(|t| t.starts_with(&dir))) {
            *s = json!(s.as_str().unwrap().replace(&dir, "<DIR>"));
        }
        out.push((channel.to_owned(), shown, output, reply, effects(&r)));
    }
    let _ = std::fs::remove_dir_all(&r.dir);
    out
}

fn base64_png() -> Vec<u8> {
    let table = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut bits = 0u32;
    let mut n = 0;
    let mut out = Vec::new();
    for c in PNG.bytes().filter(|c| *c != b'=') {
        bits = (bits << 6) | table.iter().position(|t| *t == c).unwrap() as u32;
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((bits >> n) as u8);
            bits &= (1 << n) - 1;
        }
    }
    out
}

fn table() -> Vec<Row> {
    vec![
        row!("ccm:pty-endpoint", NoArgs, Option<PtyEndpoint>),
        row!("ccm:editor-dirty", EditorDirtyReq, ()),
        row!("ccm:editor-save-reply", EditorSaveReplyReq, ()),
        row!("ccm:pick-folder", PickFolderReq, Option<String>),
        row!("ccm:open-external", OpenExternalReq, bool),
        row!("ccm:appearance", AppearanceReq, bool),
        row!("ccm:locale", LocaleReq, bool),
        row!("ccm:login-item", LoginItemReq, Option<bool>),
        row!("ccm:orrery-reply", OrreryReplyReq, ()),
        row!("ccm:orrery-ready", NoArgs, ()),
        row!("ccm:focus-reply", FocusReplyReq, ()),
        row!("ccm:menu-toast-sync", MenuToastSyncReq, ()),
        row!("ccm:badge", BadgeReq, ()),
        row!("ccm:tray-waiting", TrayWaitingReq, ()),
        row!("ccm:clipboard-image", ClipboardImageReq, bool),
        row!("ccm:clipboard-image-file", ClipboardImageFileReq, bool),
    ]
}

fn inline() -> Vec<(&'static str, Value, Value)> {
    vec![
        ("ccm:pty-endpoint", json!([]), json!({"url": "ws://127.0.0.1:1/pty", "protocol": "ccm.pty.x"})),
        ("ccm:login-item", json!([true]), json!(true)),
        ("ccm:login-item", json!([null]), Value::Null),
    ]
}

#[test]
fn typed_local_channels_answer_and_act_like_the_old_dispatch() {
    let old = run(false);
    let new = run(true);
    assert_eq!(old.len(), new.len());
    let mut bad = Vec::new();
    for (o, n) in old.iter().zip(&new) {
        let mut diffs = Vec::new();
        same(&o.2, &n.2, "$out", &mut diffs);
        same(&o.3, &n.3, "$reply", &mut diffs);
        same(&o.4, &n.4, "$effects", &mut diffs);
        if !diffs.is_empty() {
            bad.push(format!("{} {}: {diffs:?}", o.0, o.1));
        }
        assert!(n.2.get("__err").is_none(), "{} {}: typed errored {}", o.0, o.1, n.2);
    }
    assert!(bad.is_empty(), "{bad:#?}");
    if std::env::var("UI_API_RECORD").is_ok() {
        let mut seen = std::collections::BTreeSet::new();
        for (channel, args, output, _, _) in &old {
            let no_args = matches!(channel.as_str(), "ccm:pty-endpoint" | "ccm:orrery-ready");
            if args.as_array().is_some_and(|a| a.is_empty()) && !no_args {
                continue;
            }
            let file = format!("{}{}.json", channel.replace(':', "_"), if output == &json!(false) { ".fail" } else { "" });
            if seen.insert(file.clone()) {
                let body = json!({"args": args, "output": output});
                std::fs::write(fixture_path(&file), serde_json::to_string_pretty(&body).unwrap() + "\n").unwrap();
            }
        }
    }
}

#[test]
fn local_calls_cover_every_channel_and_both_pages() {
    let covered: std::collections::BTreeSet<&str> = calls("/d", "/f.png").iter().map(|c| c.1).collect();
    let declared: std::collections::BTreeSet<&str> = ui_api::local::CHANNELS.iter().copied().collect();
    assert_eq!(covered, declared);
    assert!(calls("/d", "/f.png").iter().any(|c| c.0 == "compact"));
}

#[test]
fn an_unknown_local_channel_is_not_found() {
    let r = rig("unknown");
    let err = ui_api::local::dispatch(&r.core, CallerPage::Main, "ccm:nope", &[]).unwrap_err();
    assert_eq!(err.code, ui_api::ErrorCode::NotFound);
    let _ = std::fs::remove_dir_all(&r.dir);
}

#[test]
fn fixtures_roundtrip_through_the_typed_structs() {
    let checked = check_fixtures(&table(), &inline());
    assert!(checked >= 18, "only {checked} fixtures");
}

#[test]
fn every_local_channel_has_a_typed_row() {
    assert_rows(ui_api::local::channels(), &table(), 16);
}
