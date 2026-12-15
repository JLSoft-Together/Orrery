#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod rd;

use core_desk::{Desk, DeskEnv};
use rd::{assert_rows, assert_same, check_fixtures, record, run_pairs, s, sn, Row, Step};
use serde_json::{json, Value};
use ui_api::cmdhist::{CmdHistRemoveReq, CHANNELS as CMDHIST};
use ui_api::prompts::*;
use ui_api::restore::*;

fn register_all(desk: &mut Desk, env: &DeskEnv) {
    ui_api::cmdhist::register(desk, env);
    ui_api::prompts::register(desk, env);
    ui_api::restore::register(desk, env);
}

fn cmdhist_steps() -> Vec<Step> {
    let p = if cfg!(windows) { "C:\\work\\app" } else { "/work/app" };
    vec![
        sn("ccm:cmdhist-add", json!([p, {"cmd": "git status", "code": 0, "ms": 12, "at": 1}])),
        sn("ccm:cmdhist-add", json!([p, {"cmd": "npm run build", "code": 2, "ms": 5, "at": 2}])),
        s("ccm:cmdhist-remove", json!([p, {"at": 1, "cmd": "git status"}])),
        s("ccm:cmdhist-remove", json!([p, {"at": 1, "cmd": "git status"}])),
        s("ccm:cmdhist-remove", json!([p, {"at": 2, "cmd": "other"}])),
        s("ccm:cmdhist-remove", json!([p, {"at": 2.5, "cmd": "npm run build"}])),
        s("ccm:cmdhist-remove", json!([p, {"at": -1, "cmd": "npm run build"}])),
        s("ccm:cmdhist-remove", json!([p, {"cmd": "npm run build"}])),
        s("ccm:cmdhist-remove", json!([p, {"at": 2}])),
        s("ccm:cmdhist-remove", json!([p, {"at": "2", "cmd": "npm run build"}])),
        s("ccm:cmdhist-remove", json!([p])),
        s("ccm:cmdhist-remove", json!(["relative", {"at": 2, "cmd": "npm run build"}])),
        s("ccm:cmdhist-remove", json!([7, {"at": 2, "cmd": "npm run build"}])),
        s("ccm:cmdhist-remove", json!(null)),
        s("ccm:cmdhist-remove", json!([p, {"at": 2, "cmd": "npm run build"}])),
        sn("ccm:cmdhist-list", json!([p])),
    ]
}

fn prompts_steps() -> Vec<Step> {
    let scope = if cfg!(windows) { "C:\\work\\app" } else { "/work/app" };
    vec![
        s("ccm:prompts-get", json!([])),
        s("ccm:prompts-set", json!([{"op": "upsert", "item": {"id": "p1", "title": "Review", "body": "Review the diff", "scope": "all"}}])),
        s("ccm:prompts-set", json!([{"op": "upsert", "item": {"title": "Fresh", "body": "Line1\r\nLine2", "scope": scope}}])),
        s("ccm:prompts-set", json!([{"op": "upsert", "item": {"id": "p1", "title": "Review 2", "body": "Body 2", "extra": 1}, "noise": true}])),
        s("ccm:prompts-set", json!([{"op": "upsert", "item": {"id": null, "title": "NullId", "body": "b", "scope": null}}])),
        s("ccm:prompts-set", json!([{"op": "upsert", "item": {"id": "p3", "title": "NullScope", "body": "b", "scope": null}}])),
        s("ccm:prompts-set", json!([{"op": "upsert", "item": {"id": "p4", "title": "RelScope", "body": "b", "scope": "relative"}}])),
        s("ccm:prompts-set", json!([{"op": "upsert", "item": {"id": "bad id", "title": "t", "body": "b"}}])),
        s("ccm:prompts-set", json!([{"op": "upsert", "item": {"id": 5, "title": "t", "body": "b"}}])),
        s("ccm:prompts-set", json!([{"op": "upsert", "item": {"title": 5, "body": "b"}}])),
        s("ccm:prompts-set", json!([{"op": "upsert", "item": {"title": "  ", "body": "b"}}])),
        s("ccm:prompts-set", json!([{"op": "upsert", "item": {"title": "t"}}])),
        s("ccm:prompts-set", json!([{"op": "upsert", "item": "x"}])),
        s("ccm:prompts-set", json!([{"op": "upsert"}])),
        s("ccm:prompts-get", json!([])),
        s("ccm:prompts-set", json!([{"op": "reorder", "ids": ["p1", "ghost", "p1"]}])),
        s("ccm:prompts-set", json!([{"op": "reorder", "ids": ["p1", 3, null]}])),
        s("ccm:prompts-set", json!([{"op": "reorder", "ids": "p1"}])),
        s("ccm:prompts-set", json!([{"op": "reorder"}])),
        s("ccm:prompts-set", json!([{"op": "import", "items": [{"id": "keep", "title": "Imp", "body": "b"}, {"title": ""}, 5, null, {"title": "Imp2", "body": "b", "scope": "all"}]}])),
        s("ccm:prompts-set", json!([{"op": "import", "items": "no"}])),
        s("ccm:prompts-set", json!([{"op": "import"}])),
        s("ccm:prompts-set", json!([{"op": "delete", "id": "p1"}])),
        s("ccm:prompts-set", json!([{"op": "delete", "id": "p1"}])),
        s("ccm:prompts-set", json!([{"op": "delete", "id": null}])),
        s("ccm:prompts-set", json!([{"op": "delete"}])),
        s("ccm:prompts-set", json!([{"op": "delete", "id": 4}])),
        s("ccm:prompts-set", json!([{"op": "nope"}])),
        s("ccm:prompts-set", json!([{"op": 3}])),
        s("ccm:prompts-set", json!([null])),
        s("ccm:prompts-set", json!([])),
        s("ccm:prompts-set", json!(["op"])),
        s("ccm:prompts-get", json!([])),
        s("ccm:prompts-export", json!(["{\"prompts\":[{\"title\":\"a\",\"body\":\"Bearer abcdefghijklmnop\"},{\"title\":\"b\"}]}"])),
        s("ccm:prompts-export", json!(["{\"prompts\":[]}"])),
        s("ccm:prompts-export", json!(["{\"prompts\":5}"])),
        s("ccm:prompts-export", json!(["not json"])),
        s("ccm:prompts-export", json!([5])),
        s("ccm:prompts-export", json!([null])),
        s("ccm:prompts-export", json!([])),
    ]
}

fn restore_steps() -> Vec<Step> {
    let dirs = rd::world().base.to_string_lossy().to_string();
    let file = rd::world().base.join("x.apk").to_string_lossy().to_string();
    vec![
        s("ccm:run-state", json!([])),
        s("ccm:run-state", json!([])),
        s("ccm:dirs-exist", json!([[dirs, file, "relative", "//unc/share", 5, null, ""]])),
        s("ccm:dirs-exist", json!([[]])),
        s("ccm:dirs-exist", json!(["not-an-array"])),
        s("ccm:dirs-exist", json!([null])),
        s("ccm:dirs-exist", json!([])),
        s("ccm:dirs-exist", json!([(0..201).map(|i| json!(format!("/x{i}"))).collect::<Vec<_>>()])),
    ]
}

fn table() -> Vec<Row> {
    vec![
        row!("ccm:cmdhist-remove", CmdHistRemoveReq, bool),
        row!("ccm:prompts-get", ui_api::git::fwd::NoArgs, PromptsReply),
        row!("ccm:prompts-set", PromptsSetReq, PromptsReply),
        row!("ccm:prompts-export", PromptsExportReq, PromptsExportReply),
        row!("ccm:prompts-import", ui_api::git::fwd::NoArgs, PromptsImportReply),
        row!("ccm:run-state", ui_api::git::fwd::NoArgs, RunState),
        row!("ccm:dirs-exist", DirsExistReq, Option<Vec<bool>>),
    ]
}

fn inline() -> Vec<(&'static str, Value, Value)> {
    let item = json!({"id": "a", "title": "t", "body": "b", "scope": "all", "updatedAt": 1700000000000u64});
    vec![
        ("ccm:prompts-get", json!([]), json!({"ok": true, "version": 1, "items": [item.clone()], "recovered": true})),
        ("ccm:prompts-set", json!([{"op": "upsert", "item": {"title": "t", "body": "b", "scope": null}}]), json!({"ok": true, "version": 1, "items": [item.clone()], "id": "a", "recovered": true})),
        ("ccm:prompts-set", json!([{"op": "import", "items": [{"title": "t", "body": "b"}]}]), json!({"ok": true, "version": 1, "items": [item], "added": 1, "skipped": 2})),
        ("ccm:prompts-set", json!([{"op": "delete"}]), json!({"ok": false, "error": "invalid-id"})),
        ("ccm:prompts-set", json!([{"op": "reorder", "ids": ["a"]}]), json!({"ok": false, "error": "io"})),
        ("ccm:prompts-export", json!(["{}"]), json!({"ok": true, "file": "/tmp/x.json", "count": 3})),
        ("ccm:prompts-export", json!([null]), json!({"ok": false, "error": "invalid"})),
        ("ccm:prompts-import", json!([]), json!({"ok": true, "data": {"prompts": [1, 2]}})),
        ("ccm:prompts-import", json!([]), json!({"ok": false, "error": "invalid"})),
        ("ccm:run-state", json!([]), json!({"first": false, "unclean": false})),
        ("ccm:dirs-exist", json!([["/a", "/b"]]), json!([true, false])),
    ]
}

#[test]
fn typed_p3_handlers_match_the_old_ones() {
    let mut steps = cmdhist_steps();
    steps.extend(prompts_steps());
    steps.extend(restore_steps());
    let outs = run_pairs(&steps, false, register_all);
    assert_same(&outs);
    record(&outs);
}

#[test]
fn prompts_import_matches_the_old_handler_for_every_file() {
    let _ = rd::world();
    let file = rd::world().base.join("prompts-in.json");
    let _ = std::fs::remove_file(&file);
    let step = || vec![s("ccm:prompts-import", json!([]))];
    let mut outs = run_pairs(&step(), false, register_all);
    for body in ["\u{feff}{\"prompts\":[{\"title\":\"x\",\"body\":\"y\"}]}", "{broken", "[1,2,3]", &format!("\"{}\"", "a".repeat(2 * 1024 * 1024 + 10))] {
        std::fs::write(&file, body).unwrap();
        outs.extend(run_pairs(&step(), false, register_all));
    }
    let _ = std::fs::remove_file(&file);
    assert_same(&outs);
    let kinds: Vec<String> = outs.iter().map(|o| o.old["error"].as_str().unwrap_or("ok").to_owned()).collect();
    assert_eq!(kinds, ["cancelled", "ok", "invalid", "ok", "too-large"]);
    record(&outs);
}

#[test]
fn fixtures_roundtrip_through_the_typed_structs() {
    let checked = check_fixtures(&table(), &inline());
    assert!(checked >= 14, "only {checked} fixtures");
}

#[test]
fn every_p3_desk_channel_has_a_typed_row() {
    let mut declared = CMDHIST.to_vec();
    declared.retain(|c| *c == "ccm:cmdhist-remove");
    declared.extend(ui_api::prompts::channels());
    declared.extend(ui_api::restore::channels());
    assert_rows(declared, &table(), 7);
}

#[test]
fn the_28_spec_channels_are_typed_and_have_fixtures() {
    let reg = ui_api::Registry::standard();
    let mut desk: Vec<&str> = CMDHIST.to_vec();
    desk.extend(["ccm:layouts-list", "ccm:layouts-save", "ccm:layouts-delete", "ccm:layouts-start"]);
    desk.extend(ui_api::prompts::channels());
    desk.extend(ui_api::restore::channels());
    assert_eq!(desk.len(), 13);
    for c in &desk {
        assert_eq!(reg.state(c), Some(ui_api::ChannelState::Typed), "{c}");
    }
    let shell: Vec<&str> = ui_api::local::channels().into_iter().filter(|c| *c != "ccm:orrery-ready").collect();
    assert_eq!(shell.len(), 15);
    for c in desk.iter().chain(&shell) {
        let file = rd::fixture_path(&format!("{}.json", c.replace(':', "_")));
        let fail = rd::fixture_path(&format!("{}.fail.json", c.replace(':', "_")));
        assert!(file.exists() || fail.exists(), "no fixture for {c}");
    }
    assert_eq!(desk.len() + shell.len(), 28);
}
