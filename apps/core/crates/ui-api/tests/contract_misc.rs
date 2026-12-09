#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod rd;

use rd::{assert_rows, assert_same, check_fixtures, record, run_pairs, s, sd, sn, Row, Step};
use serde_json::{json, Value};
use ui_api::backup::*;
use ui_api::build_clean::*;
use ui_api::git::fwd::NoArgs;
use ui_api::power::*;
use ui_api::release::*;
use ui_api::wire::StrArg;

fn base() -> std::path::PathBuf {
    rd::world().base.clone()
}

fn backup_steps() -> Vec<Step> {
    vec![
        s("ccm:backup-export", json!([])),
        s("ccm:backup-pick", json!([])),
        s("ccm:backup-apply", json!([null, null])),
        s("ccm:backup-apply", json!(["tok", ["appearance"]])),
        s("ccm:backup-apply", json!(["tok", []])),
        s("ccm:backup-apply", json!(["tok", ["bogus"]])),
        s("ccm:backup-relaunch", json!([])),
    ]
}

fn write_backup() {
    let doc = json!({"format": "orrery-backup", "version": 1, "app": "1.2.3", "platform": "darwin", "createdAt": "2026-01-01T00:00:00.000Z", "local": {"ccm.theme": "dark"}, "files": {}, "github": [{"login": "octo", "name": "Octo"}]});
    std::fs::write(base().join("in-backup.json"), serde_json::to_string(&doc).unwrap()).unwrap();
}

fn release_steps() -> Vec<Step> {
    let w = rd::world();
    let (root, app) = (w.android.to_string_lossy().to_string(), w.android.join("app").to_string_lossy().to_string());
    let proj = w.proj.to_string_lossy().to_string();
    vec![
        s("ccm:release-check", json!([root])),
        s("ccm:release-check", json!(["relative/dir"])),
        s("ccm:release-check", json!(["/definitely/not/inside/base"])),
        s("ccm:release-check", json!([proj])),
        sn("ccm:release-check", json!([null])),
        s("ccm:release-mark", json!([{"root": root, "app": app}])),
        s("ccm:release-mark", json!([{"root": root, "app": "/elsewhere/app"}])),
        s("ccm:release-mark", json!([{"root": root}])),
        s("ccm:release-check", json!([root])),
        s("ccm:release-verify", json!([{"root": root, "app": app}])),
        s("ccm:release-verify", json!([{"root": root, "app": app, "pick": true}])),
        s("ccm:release-verify", json!([{"root": root, "app": "relative"}])),
        s("ccm:release-remember", json!([{"root": root, "app": app}])),
        s("ccm:release-remember", json!([{"root": "/definitely/not/inside/base", "app": app}])),
    ]
}

fn seed_build() -> String {
    let w = rd::world();
    for rel in ["build/out.bin", "node_modules/pkg/a.txt"] {
        let f = w.proj.join(rel);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, "0123456789").unwrap();
    }
    w.proj.to_string_lossy().to_string()
}

fn build_steps(proj: &str) -> Vec<Step> {
    vec![
        s("ccm:build-scan", json!([[proj]])),
        s("ccm:build-scan", json!([["/definitely/not/a/dir"]])),
        s("ccm:build-scan", json!([["relative"]])),
        s("ccm:build-scan", json!(["nope"])),
        sd("ccm:build-clean", json!([{"items": [{"root": proj, "rel": "build"}], "trash": false}])),
        s("ccm:build-clean", json!([{"items": [{"root": proj, "rel": "build"}], "busy": [{"name": "vite", "cwd": proj}]}])),
        s("ccm:build-clean", json!([{"items": [{"root": "/never/scanned", "rel": "build"}]}])),
        s("ccm:build-clean", json!([{"items": [{"root": proj, "rel": "src"}]}])),
        s("ccm:build-clean", json!([{"items": []}])),
        s("ccm:build-cancel", json!([])),
    ]
}

fn awake_steps() -> Vec<Step> {
    vec![
        s("ccm:awake-state", json!([])),
        s("ccm:awake-mode", json!(["running"])),
        s("ccm:awake-state", json!([])),
        s("ccm:awake-mode", json!(["off"])),
        s("ccm:awake-mode", json!(["bogus"])),
        s("ccm:awake-mode", json!([null])),
        s("ccm:awake-mode", json!(["plugged"])),
        s("ccm:awake-state", json!([])),
    ]
}

fn table() -> Vec<Row> {
    vec![
        row!("ccm:backup-export", NoArgs, BackupOutcome<BackupExported>),
        row!("ccm:backup-pick", NoArgs, BackupOutcome<BackupPreview>),
        row!("ccm:backup-apply", BackupApplyReq, BackupOutcome<BackupApplied>),
        row!("ccm:backup-relaunch", NoArgs, bool),
        row!("ccm:release-check", StrArg, ReleaseOutcome<ReleaseChecked>),
        row!("ccm:release-mark", ReleaseAppReq, ReleaseOutcome<ReleaseChecked>),
        row!("ccm:release-verify", ReleaseVerifyReq, ReleaseOutcome<ReleaseVerified>),
        row!("ccm:release-remember", ReleaseAppReq, ReleaseOutcome<ReleaseChecked>),
        row!("ccm:build-scan", BuildScanReq, Option<Vec<BuildProject>>),
        row!("ccm:build-clean", BuildCleanReq, BuildCleanResult),
        row!("ccm:build-cancel", NoArgs, bool),
        row!("ccm:awake-state", NoArgs, AwakeState),
        row!("ccm:awake-mode", AwakeModeReq, Option<AwakeState>),
    ]
}

fn inline() -> Vec<(&'static str, Value, Value)> {
    let section = json!({"id": "appearance", "count": 2, "missingPaths": ["/gone/x"]});
    let finding = json!({"rule": "cert", "section": "signing", "status": "ok", "detail": "match", "params": {"sha": "AB:CD:EF:01…23:45"}, "file": "/p/app.apk", "line": null});
    let app = json!({"kind": "android", "dir": "/p/app", "name": ":app", "version": {"code": 7, "name": "1.2"}, "released": {"code": 6, "name": "1.1", "at": 1700000000000u64}, "cert": {"sha256": "AA:BB", "at": 1700000000000u64}, "findings": [finding.clone()]});
    let dir = json!({"rel": "build", "name": "build", "kind": "gradle", "bytes": 1024, "files": 3, "newestMs": null, "reinstall": false});
    let state = |reason: &str, hold: bool, at: Value| json!({"mode": "running", "holding": hold, "reason": reason, "agents": 1, "jobs": 0, "releaseAt": at});
    vec![
        ("ccm:backup-export", json!([]), json!({"ok": true, "file": "/h/orrery.json", "sections": [section.clone()]})),
        ("ccm:backup-pick", json!([]), json!({"ok": true, "token": "t1", "file": "orrery.json", "app": "1.2.3", "platform": "darwin", "createdAt": "2026-01-01T00:00:00.000Z", "sections": [section], "github": ["octo"]})),
        ("ccm:backup-apply", json!(["t1", ["appearance"]]), json!({"ok": true, "local": {"ccm.theme": "dark"}, "github": ["octo"]})),
        ("ccm:backup-apply", json!(["t1", ["appearance"]]), json!({"ok": false, "error": "write"})),
        ("ccm:release-check", json!(["/p"]), json!({"ok": true, "root": "/p", "apps": [app], "checkedAt": 1700000000000u64})),
        ("ccm:release-verify", json!([{"root": "/p", "app": "/p/app", "pick": true}]), json!({"ok": true, "file": "/p/app.apk", "artifact": "apk", "sha256": "AA:BB", "subject": null, "debugKey": false, "finding": finding})),
        ("ccm:release-verify", json!([{"root": "/p", "app": "/p/app"}]), json!({"ok": false, "error": "no-jdk"})),
        ("ccm:build-scan", json!([["/p"]]), json!([{"root": "/p", "git": true, "dirs": [dir.clone()], "bytes": 1024}, {"root": "/q", "git": false, "dirs": [], "bytes": 0, "error": "refused"}])),
        ("ccm:build-clean", json!([{"items": [{"root": "/p", "rel": "build"}], "trash": true, "busy": [{"name": "vite", "cwd": "/p"}], "ignoreDaemons": true}]), json!({"ok": true, "dirs": 1, "bytes": 1024, "failed": 0, "removed": [{"root": "/p", "rel": "build"}]})),
        ("ccm:build-clean", json!([{"items": [{"root": "/p", "rel": "build"}]}]), json!({"ok": false, "error": "daemons", "daemons": [{"pid": 4242, "start": "10:00", "name": "GradleDaemon"}]})),
        ("ccm:awake-state", json!([]), state("grace", true, json!(1700000120000u64))),
        ("ccm:awake-state", json!([]), state("battery", false, Value::Null)),
        ("ccm:awake-mode", json!(["running"]), state("working", true, Value::Null)),
    ]
}

#[test]
fn backup_matches_the_old_handlers() {
    let _ = std::fs::remove_file(base().join("in-backup.json"));
    let first = run_pairs(&backup_steps(), false, ui_api::backup::register);
    write_backup();
    let second = run_pairs(&backup_steps(), false, ui_api::backup::register);
    assert_same(&first);
    assert_same(&second);
    assert!(second.iter().any(|o| o.old["ok"] == true && o.old.get("token").is_some()));
    record(&first);
    record(&second);
}

#[test]
fn release_matches_the_old_handlers() {
    let outs = run_pairs(&release_steps(), false, ui_api::release::register);
    assert_same(&outs);
    record(&outs);
}

#[test]
fn build_clean_matches_the_old_handlers() {
    let proj = seed_build();
    let outs = run_pairs(&build_steps(&proj), false, ui_api::build_clean::register);
    assert_same(&outs);
    assert!(outs.iter().any(|o| o.channel == "ccm:build-scan" && o.old.as_array().is_some_and(|a| !a[0]["dirs"].as_array().unwrap().is_empty())));
    assert!(base().join("proj/build/out.bin").exists());
    record(&outs);
}

#[test]
fn awake_matches_the_old_handlers() {
    std::env::set_var("CCM_E2E_AWAKE_LOG", base().join("awake.log"));
    std::env::set_var("CCM_E2E_POWER", "ac");
    let outs = run_pairs(&awake_steps(), false, ui_api::power::register);
    assert_same(&outs);
    record(&outs);
    let log = std::fs::read_to_string(base().join("awake.log")).unwrap_or_default();
    assert!(!log.contains("start"), "no power assertion expected: {log}");
}

#[test]
fn awake_event_payload_roundtrips() {
    let state = json!({"mode": "plugged", "holding": true, "reason": "working", "agents": 2, "jobs": 1, "releaseAt": null});
    assert!(rd::resp_rt::<AwakeState>(&state).is_empty());
}

#[test]
fn build_progress_payload_roundtrips() {
    for ev in [json!({"op": "scan", "dirs": 2, "bytes": 2048}), json!({"op": "clean", "root": "/p", "dirs": 1, "bytes": 512, "totalBytes": 1024})] {
        assert!(rd::resp_rt::<BuildProgress>(&ev).is_empty());
    }
}

#[test]
fn fixtures_roundtrip_through_the_typed_structs() {
    let checked = check_fixtures(&table(), &inline());
    assert!(checked >= 25, "only {checked} fixtures");
}

#[test]
fn every_misc_channel_has_a_typed_row() {
    let mut declared = ui_api::backup::channels();
    declared.extend(ui_api::release::channels());
    declared.extend(ui_api::build_clean::channels());
    declared.extend(ui_api::power::channels());
    assert_rows(declared, &table(), 13);
}
