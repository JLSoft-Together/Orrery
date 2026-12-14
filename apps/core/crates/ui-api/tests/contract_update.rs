#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod rd;

use core_desk::{DeskError, HostFn};
use rd::{assert_rows, assert_same, check_fixtures, record, run_pairs_host, s, Row, Step};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use ui_api::git::fwd::NoArgs;
use ui_api::update::*;
use ui_api::wire::StrArg;

const ASSET: &[u8] = b"orrery-fake-asset";
const DIGEST: &str = "sha256:ba574c903eef35583a1bbe7ab4f526d19e7b2287c7e0f57651ca57daa917f16f";

fn routes(port: u16) -> Vec<(String, Vec<u8>)> {
    let feed = json!({"tag_name": "v2.5.0", "html_url": format!("http://127.0.0.1:{port}/page"), "name": "Rel", "body": "notes", "published_at": "2026-01-02T03:04:05Z",
        "assets": [{"name": "Orrery-2.5.0-arm64.dmg", "size": ASSET.len(), "browser_download_url": format!("http://127.0.0.1:{port}/asset"), "digest": DIGEST}]});
    vec![("/feed".to_string(), feed.to_string().into_bytes()), ("/asset".to_string(), ASSET.to_vec())]
}

fn serve_on(port: u16, routes: Vec<(String, Vec<u8>)>) -> u16 {
    let listener = TcpListener::bind(("127.0.0.1", port)).unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).unwrap_or(0);
            let head = String::from_utf8_lossy(&buf[..n]).to_string();
            let path = head.split_whitespace().nth(1).unwrap_or("/").to_string();
            match routes.iter().find(|(p, _)| *p == path) {
                Some((_, body)) => {
                    let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                    let _ = stream.write_all(body);
                }
                None => {
                    let _ = write!(stream, "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                }
            }
        }
    });
    port
}

fn host() -> HostFn {
    Arc::new(|method: &str, _params: Value| -> Result<Value, DeskError> {
        Ok(match method {
            "update.env" => json!({"kind": "mac", "assetKind": "mac", "canDownload": true, "arch": "arm64"}),
            _ => Value::Null,
        })
    })
}

fn steps() -> Vec<Step> {
    vec![
        s("ccm:update-state", json!([])),
        s("ccm:update-auto", json!([false])),
        s("ccm:update-auto", json!([null])),
        s("ccm:update-skip", json!(["9.9.9"])),
        s("ccm:update-cancel", json!([])),
        s("ccm:update-download", json!([])),
        s("ccm:update-install", json!([])),
        s("ccm:update-check", json!([])),
        s("ccm:update-state", json!([])),
        s("ccm:update-skip", json!(["2.5.0"])),
        s("ccm:update-skip", json!([null])),
        s("ccm:update-cancel", json!([])),
        s("ccm:update-page", json!([])),
        s("ccm:update-reveal", json!([])),
        s("ccm:update-download", json!([])),
        s("ccm:update-reveal", json!([])),
        s("ccm:update-install", json!([])),
        s("ccm:update-check", json!([])),
        s("ccm:update-auto", json!([false])),
    ]
}

fn table() -> Vec<Row> {
    vec![
        row!("ccm:update-state", NoArgs, UpdateState),
        row!("ccm:update-check", NoArgs, UpdateState),
        row!("ccm:update-download", NoArgs, UpdateState),
        row!("ccm:update-cancel", NoArgs, UpdateState),
        row!("ccm:update-install", NoArgs, UpdateState),
        row!("ccm:update-skip", StrArg, UpdateState),
        row!("ccm:update-auto", UpdateAutoReq, UpdateState),
        row!("ccm:update-page", NoArgs, ()),
        row!("ccm:update-reveal", NoArgs, ()),
    ]
}

fn inline() -> Vec<(&'static str, Value, Value)> {
    let base = json!({"current": "1.0.0", "kind": "mac", "canDownload": true, "phase": "available", "release": {"version": "1.1.0", "name": "Rel", "date": "2026-01-02T03:04:05Z", "notes": "n", "url": "https://github.com/x/y/releases/latest", "asset": {"name": "Orrery.dmg", "size": 1234}}, "checkedAt": 1700000000000.0, "progress": null, "error": null, "autoCheck": true, "skipped": null});
    let mut downloading = base.clone();
    downloading["phase"] = json!("downloading");
    downloading["progress"] = json!({"received": 10, "total": 1234, "bps": 99.5});
    let mut failed = base.clone();
    failed["phase"] = json!("error");
    failed["error"] = json!("digest");
    failed["skipped"] = json!("1.1.0");
    failed["release"]["date"] = Value::Null;
    failed["release"]["asset"] = Value::Null;
    vec![
        ("ccm:update-check", json!([]), base),
        ("ccm:update-download", json!([]), downloading),
        ("ccm:update-install", json!([]), failed),
        ("ccm:update-page", json!([]), Value::Null),
    ]
}

#[test]
fn typed_handlers_match_the_old_ones() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let port = serve_on(port, routes(port));
    std::env::set_var("RD_APP_VERSION", "1.0.0");
    std::env::set_var("CCM_UPDATE_FEED", format!("http://127.0.0.1:{port}/feed"));
    let outs = run_pairs_host(&steps(), false, Some(host()), ui_api::update::register);
    assert_same(&outs);
    record(&outs);
}

#[test]
fn fixtures_roundtrip_through_the_typed_structs() {
    let checked = check_fixtures(&table(), &inline());
    assert!(checked >= 9, "only {checked} fixtures");
}

#[test]
fn every_update_channel_has_a_typed_row() {
    assert_rows(ui_api::update::channels(), &table(), 9);
}
