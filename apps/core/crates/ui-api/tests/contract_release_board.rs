#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod rd;

use rd::{assert_rows, assert_same, check_fixtures, record, run_pairs, s, sd, Row};
use serde_json::{json, Value};
use ui_api::release::ReleaseOutcome;
use ui_api::release_board::*;

fn seed() -> String {
    let dir = rd::world().base.join("rboard");
    std::fs::create_dir_all(dir.join("android/app")).unwrap();
    std::fs::write(dir.join("pubspec.yaml"), "name: demo\nversion: 1.4.2+37\ndependencies:\n  flutter:\n    sdk: flutter\n").unwrap();
    std::fs::write(dir.join("android/app/build.gradle"), "android {\n  defaultConfig {\n    versionCode flutter.versionCode\n  }\n}\n").unwrap();
    dir.to_string_lossy().to_string()
}

fn steps(root: &str) -> Vec<rd::Step> {
    vec![
        s("ccm:release-board", json!([{"root": root}])),
        s("ccm:release-board", json!([{"root": "/definitely/not/inside/base"}])),
        s("ccm:release-board", json!([{}])),
        s("ccm:release-bump-plan", json!([{"root": root, "app": root}])),
        s("ccm:release-bump-plan", json!([{"root": root, "app": "/nope"}])),
        s("ccm:release-bump-plan", json!([{"root": root}])),
        sd("ccm:release-bump-apply", json!([{"root": root, "app": root, "from": {"name": "1.4.2", "code": 37}}])),
        s("ccm:release-bump-apply", json!([{"root": root, "app": root, "from": {"name": "0.1", "code": 1}}])),
    ]
}

fn table() -> Vec<Row> {
    vec![
        row!("ccm:release-board", ReleaseBoardReq, ReleaseOutcome<ReleaseBoard>),
        row!("ccm:release-bump-plan", ReleaseBumpReq, ReleaseOutcome<ReleaseBump>),
        row!("ccm:release-bump-apply", ReleaseBumpApplyReq, ReleaseOutcome<ReleaseBump>),
    ]
}

fn full_board() -> Value {
    json!({
        "ok": true, "root": "/p", "at": 1700000000000u64,
        "git": {"available": true, "tag": "v1.4.1", "total": 12, "feat": 5, "fix": 4, "other": 3, "commits": [{"hash": "a1b2c3d", "kind": "feat", "subject": "feat: shop"}]},
        "apps": [{
            "kind": "flutter", "dir": "/p", "name": "demo", "version": {"name": "1.4.2", "code": 37}, "label": "1.4.2 (37)", "variants": ["release", "noAds"],
            "preflight": {"green": true, "fail": 0, "warn": 2},
            "released": {"code": 36, "name": "1.4.1", "at": 1700000000000u64},
            "lastBuild": {"name": "app-release.apk", "path": "/p/build/app-release.apk", "kind": "apk", "status": "warn", "versionName": "1.4.2", "versionCode": "37", "fileSize": 2048, "at": 1700000000000u64, "skipped": false},
            "review": {"status": "inReview", "since": 1700000000000u64, "at": 1700000000000u64},
            "steps": [{"id": "check", "state": "warn"}, {"id": "bump", "state": "done"}, {"id": "build", "state": "done"}, {"id": "send", "state": "ready"}],
        }],
        "qa": {
            "checklist": {"exists": true, "source": "json", "items": 12, "lastRun": {"stamp": "20261215-101010", "fails": 1, "checked": 10, "total": 12}},
            "scenarios": {"count": 3, "broken": 0, "running": false, "last": {"stamp": "20261215-090000", "passed": 2, "failed": 1, "stopped": false}},
            "cases": {"count": 2, "latest": {"stamp": "20261214-200000", "crashes": 1, "marks": 2}},
        },
        "crash": {"live": 1, "sigs": 2, "total": 5, "last": 1700000000000u64, "top": "java.lang.NullPointerException"},
    })
}

fn inline() -> Vec<(&'static str, Value, Value)> {
    let bump = json!({"ok": true, "app": "/p", "name": "demo", "kind": "flutter", "file": "/p/pubspec.yaml", "from": {"name": "1.4.2", "code": 37}, "to": {"name": "1.4.3", "code": 38}, "lines": [{"line": 2, "before": "version: 1.4.2+37", "after": "version: 1.4.3+38"}], "written": true});
    vec![
        ("ccm:release-board", json!([{"root": "/p"}]), full_board()),
        ("ccm:release-bump-apply", json!([{"root": "/p", "app": "/p", "from": {"name": "1.4.2", "code": 37}}]), bump),
    ]
}

#[test]
fn release_board_matches_the_old_handlers() {
    let root = seed();
    let outs = run_pairs(&steps(&root), false, ui_api::release_board::register);
    assert_same(&outs);
    let board = &outs[0].old;
    assert_eq!((board["ok"].as_bool(), board["apps"][0]["label"].as_str(), board["git"]["available"].as_bool()), (Some(true), Some("1.4.2 (37)"), Some(false)));
    assert_eq!((outs[3].new["to"]["name"].as_str(), outs[3].new["to"]["code"].as_f64()), (Some("1.4.3"), Some(38.0)));
    assert_eq!(outs[6].new, json!({"ok": false, "error": "cancelled"}));
    assert_eq!(outs[7].new, json!({"ok": false, "error": "changed"}));
    assert!(std::fs::read_to_string(rd::world().base.join("rboard/pubspec.yaml")).unwrap().contains("1.4.2+37"));
    record(&outs);
}

#[test]
fn release_board_fixtures_roundtrip() {
    let checked = check_fixtures(&table(), &inline());
    assert!(checked >= 6, "only {checked} fixtures");
}

#[test]
fn every_release_board_channel_has_a_typed_row() {
    assert_rows(ui_api::release_board::channels(), &table(), 3);
}
