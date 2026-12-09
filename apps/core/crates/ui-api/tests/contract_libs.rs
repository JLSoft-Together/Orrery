#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod rd;

use rd::{assert_rows, assert_same, check_fixtures, record, run_pairs, s, Row, Step};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use ui_api::libs::*;

const PACKUMENT: &str = r#"{"versions":{"1.0.0":{},"1.1.0":{},"2.0.0-beta.1":{}}}"#;
const BATCH: &str = r#"{"results":[{"vulns":[{"id":"GHSA-test-0001"}]}]}"#;
const VULN: &str = r#"{"id":"GHSA-test-0001","aliases":["CVE-2000-0001"],"summary":"demo advisory","database_specific":{"severity":"HIGH"},"affected":[{"package":{"ecosystem":"npm","name":"left-pad"},"versions":["1.0.0"],"ranges":[{"type":"SEMVER","events":[{"introduced":"0"},{"fixed":"1.1.0"}]}]}]}"#;

fn serve() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = Vec::new();
            let mut chunk = [0u8; 2048];
            let head_end = loop {
                let n = stream.read(&mut chunk).unwrap_or(0);
                if n == 0 {
                    break None;
                }
                buf.extend_from_slice(&chunk[..n]);
                if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    break Some(i + 4);
                }
            };
            let Some(head_end) = head_end else { continue };
            let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
            let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse::<usize>().ok())).unwrap_or(0);
            while buf.len() < head_end + len {
                let n = stream.read(&mut chunk).unwrap_or(0);
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&chunk[..n]);
            }
            let line = head.lines().next().unwrap_or("");
            let (status, body) = if line.contains("/npm/left-pad") {
                ("200 OK", PACKUMENT)
            } else if line.starts_with("POST") && line.contains("/v1/querybatch") {
                ("200 OK", BATCH)
            } else if line.contains("/v1/vulns/GHSA-test-0001") {
                ("200 OK", VULN)
            } else {
                ("404 Not Found", "{}")
            };
            let reply = format!("HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            let _ = stream.write_all(reply.as_bytes());
        }
    });
    base
}

fn steps() -> Vec<Step> {
    let one = json!({"queries": [{"eco": "npm", "name": "left-pad"}]});
    let vuln = json!({"queries": [{"eco": "npm", "name": "left-pad", "version": "1.0.0"}]});
    vec![
        s("ccm:libs-check", json!([one])),
        s("ccm:libs-check", json!([{"queries": [{"eco": "npm", "name": "left-pad"}], "fresh": true}])),
        s("ccm:libs-check", json!([{"queries": [{"eco": "npm", "name": "missing-pkg"}, {"eco": "npm", "name": "left-pad"}]}])),
        s("ccm:libs-check", json!([{"queries": [{"eco": "bogus", "name": "x"}]}])),
        s("ccm:libs-check", json!([{"queries": "nope"}])),
        s("ccm:libs-check", json!([null])),
        s("ccm:libs-vulns", json!([vuln])),
        s("ccm:libs-vulns", json!([{"queries": [{"eco": "npm", "name": "left-pad", "version": "1.0.0"}], "fresh": true}])),
        s("ccm:libs-vulns", json!([{"queries": [{"eco": "npm", "name": "left-pad"}]}])),
        s("ccm:libs-vulns", json!([{"queries": 5}])),
    ]
}

fn table() -> Vec<Row> {
    vec![row!("ccm:libs-check", LibsReq, LibsOutcome<LibsChecked>), row!("ccm:libs-vulns", LibsReq, LibsOutcome<LibsVulnsChecked>)]
}

fn inline() -> Vec<(&'static str, Value, Value)> {
    let q = json!({"queries": [{"eco": "maven", "name": "androidx.core:core"}], "fresh": true});
    vec![
        ("ccm:libs-check", json!([q.clone()]), json!({"ok": true, "results": [
            {"eco": "maven", "name": "androidx.core:core", "ok": true, "registry": "google", "stable": "1.13.1", "pre": null, "checkedAt": 1700000000000u64},
            {"eco": "npm", "name": "x", "ok": false, "error": "network"},
            null
        ]})),
        ("ccm:libs-check", json!([q]), json!({"ok": false, "error": "too-many"})),
        ("ccm:libs-vulns", json!([{"queries": [{"eco": "npm", "name": "left-pad", "version": "1.0.0"}]}]), json!({"ok": true, "results": [
            {"eco": "npm", "name": "left-pad", "version": "1.0.0", "ok": true, "vulns": [{"id": "GHSA-test-0001", "aliases": ["CVE-2000-0001"], "summary": "demo", "severity": "high", "fixed": null}], "checkedAt": 1700000000000u64},
            {"eco": "npm", "name": "y", "version": "1.0.0", "ok": false, "error": "timeout"}
        ]})),
        ("ccm:libs-vulns", json!([{"queries": []}]), json!({"ok": false, "error": "network"})),
    ]
}

#[test]
fn typed_handlers_match_the_old_ones() {
    let base = serve();
    std::env::set_var("RD_LIBS_REGISTRY", &base);
    std::env::set_var("RD_OSV_URL", &base);
    let outs = run_pairs(&steps(), false, ui_api::libs::register);
    assert_same(&outs);
    record(&outs);
}

#[test]
fn fixtures_roundtrip_through_the_typed_structs() {
    let checked = check_fixtures(&table(), &inline());
    assert!(checked >= 6, "only {checked} fixtures");
}

#[test]
fn every_libs_channel_has_a_typed_row() {
    assert_rows(ui_api::libs::channels(), &table(), 2);
}
