#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod rd;

use rd::{assert_rows, assert_same, check_fixtures, record, run_pairs, s, sn, Row, Step};
use serde_json::{json, Value};
use ui_api::disk::*;
use ui_api::git::fwd::NoArgs;
use ui_api::wire::StrArg;

fn fake_space() -> String {
    let file = rd::world().base.join("fake-space.json");
    std::fs::write(&file, r#"{"free": 50000000000, "total": 100000000000}"#).unwrap();
    file.to_string_lossy().to_string()
}

fn steps() -> Vec<Step> {
    let proj = format!("{}/proj", rd::world().base.to_string_lossy());
    let mount = core_desk::disk::space::mount_of(&proj).unwrap();
    vec![
        s("ccm:disk-state", json!([])),
        s("ccm:disk-projects", json!([[proj.clone(), "", 7]])),
        s("ccm:disk-refresh", json!([])),
        s("ccm:disk-projects", json!([[]])),
        sn("ccm:disk-projects", json!(["not-a-list"])),
        s("ccm:disk-refresh", json!([])),
        s("ccm:disk-open", json!([mount])),
        s("ccm:disk-open", json!(["/definitely/not/a/mount"])),
        sn("ccm:disk-open", json!([null])),
        s("ccm:disk-set", json!([{"warnGb": 20}])),
        s("ccm:disk-set", json!([{"warnGb": 7}])),
        sn("ccm:disk-set", json!([null])),
        s("ccm:disk-set", json!([{"warnGb": 0}])),
        s("ccm:disk-state", json!([])),
        s("ccm:disk-set", json!([{"warnGb": 10}])),
    ]
}

fn table() -> Vec<Row> {
    vec![
        row!("ccm:disk-state", NoArgs, DiskState),
        row!("ccm:disk-refresh", NoArgs, DiskState),
        row!("ccm:disk-set", DiskSetReq, Option<DiskState>),
        row!("ccm:disk-projects", DiskProjectsReq, bool),
        row!("ccm:disk-open", StrArg, bool),
    ]
}

fn inline() -> Vec<(&'static str, Value, Value)> {
    let drive = |level: &str| json!({"mount": "/", "label": "/", "freeBytes": 5368709120u64, "totalBytes": 107374182400u64, "level": level, "places": ["claude", "data", "project"]});
    let state = |level: &str| json!({"warnGb": 10, "at": 1700000000000u64, "drives": [drive(level)]});
    vec![
        ("ccm:disk-state", json!([]), state("warn")),
        ("ccm:disk-refresh", json!([]), state("danger")),
        ("ccm:disk-set", json!([{"warnGb": 10}]), state("ok")),
        ("ccm:disk-open", json!(["/"]), json!(true)),
    ]
}

#[test]
fn typed_handlers_match_the_old_ones() {
    std::env::set_var("CCM_E2E_DISK", fake_space());
    let outs = run_pairs(&steps(), false, ui_api::disk::register);
    assert_same(&outs);
    record(&outs);
}

#[test]
fn alert_payload_roundtrips() {
    let alert = json!({"type": "disk.alert", "label": "C:", "level": "warn", "freeBytes": 5368709120u64, "totalBytes": 107374182400u64});
    assert!(rd::resp_rt::<DiskAlert>(&alert).is_empty());
}

#[test]
fn fixtures_roundtrip_through_the_typed_structs() {
    let checked = check_fixtures(&table(), &inline());
    assert!(checked >= 9, "only {checked} fixtures");
}

#[test]
fn every_disk_channel_has_a_typed_row() {
    assert_rows(ui_api::disk::channels(), &table(), 5);
}
