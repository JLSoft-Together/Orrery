#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod rd;

use rd::{assert_rows, assert_same, check_fixtures, s, Row};
use serde_json::{json, Value};
use ui_api::build_check::*;
use ui_api::dev_actions::*;
use ui_api::git::fwd::NoArgs;
use ui_api::handoff_kit::*;
use ui_api::qa::*;
use ui_api::release_build::*;
use ui_api::wire::StrArg;
use ui_api::devices::DevResult;

fn table() -> Vec<Row> {
    vec![
        row!("ccm:qa-scn-list", QaRootReq, OpOutcome<QaScnList>),
        row!("ccm:qa-scn-run", QaScnRunReq, OpOutcome<QaStamp>),
        row!("ccm:qa-scn-stop", QaRootReq, OpOutcome<QaOk>),
        row!("ccm:qa-scn-image", QaScnImageReq, OpOutcome<QaImage>),
        row!("ccm:qa-scn-export", QaScnExportReq, OpOutcome<QaFile>),
        row!("ccm:qa-case-start", QaCaseStartReq, OpOutcome<QaCaseStarted>),
        row!("ccm:qa-case-list", QaRootReq, OpOutcome<QaCaseList>),
        row!("ccm:qa-case-read", QaCaseReadReq, OpOutcome<QaCaseDone>),
        row!("ccm:qa-case-send", QaCaseSendReq, Value),
        row!("ccm:qa-case-state", NoArgs, QaCaseState),
        row!("ccm:qa-case-mark", QaCaseNoteReq, OpOutcome<QaMarked>),
        row!("ccm:qa-case-stop", QaCaseNoteReq, OpOutcome<QaCaseDone>),
        row!("ccm:qa-case-cancel", QaCaseDeviceReq, OpOutcome<QaOk>),
        row!("ccm:qa-watch-state", NoArgs, QaWatchState),
        row!("ccm:qa-watch-set", QaWatchSetReq, OpOutcome<QaWatchState>),
        row!("ccm:qa-watch-clear", QaWatchClearReq, QaWatchState),
        row!("ccm:qa-checklist-load", QaChecklistReq, OpOutcome<QaChecklist>),
        row!("ccm:qa-checklist-create", QaChecklistReq, OpOutcome<QaChecklist>),
        row!("ccm:qa-fail", QaFailReq, OpOutcome<QaFailed>),
        row!("ccm:qa-export", QaChecklistExportReq, OpOutcome<QaChecklistExport>),
        row!("ccm:release-build-plan", StrArg, OpOutcome<ReleasePlan>),
        row!("ccm:release-build-start", ReleaseBuildStartReq, ReleaseStartOutcome),
        row!("ccm:release-build-info", ReleaseBuildInfoReq, OpOutcome<ReleaseBuildInfo>),
        row!("ccm:release-review-list", ReleaseReviewListReq, OpOutcome<ReviewList>),
        row!("ccm:release-review-set", ReleaseReviewSetReq, OpOutcome<ReviewList>),
        row!("ccm:release-send", ReleaseSendReq, Value),
        row!("ccm:build-pick", StrArg, Option<String>),
        row!("ccm:build-check", BuildCheckReq, OpOutcome<BuildChecked>),
        row!("ccm:build-skip", BuildSkipReq, OpOutcome<BuildSkipped>),
        row!("ccm:build-history", BuildHistoryReq, OpOutcome<BuildHistory>),
        row!("ccm:build-compare", BuildCompareReq, OpOutcome<BuildCompare>),
        row!("ccm:dev-open-app", DevAppReq, DevResult),
        row!("ccm:dev-clear-data", DevAppReq, DevResult),
        row!("ccm:dev-reinstall", DevReinstallReq, DevResult),
        row!("ccm:handoff-list", StrArg, Vec<HandoffItem>),
        row!("ccm:handoff-preview", HandoffPreviewReq, HandoffPreview),
        row!("ccm:real-paths", RealPathsReq, std::collections::BTreeMap<String, String>),
        row!("ccm:jin-glossary", NoArgs, Option<Vec<GlossaryRule>>),
        row!("ccm:jin-lib-index", NoArgs, Option<Vec<JinModule>>),
        row!("ccm:error-seen", ErrorSeenReq, Option<ErrorSeenHit>),
    ]
}

fn fail(code: &str) -> Value {
    json!({"ok": false, "error": code})
}

fn entry(skipped: Option<bool>) -> Value {
    let mut e = json!({
        "id": "e1", "key": "/p/a.apk|2048|1700000000000", "at": 1700000000000u64, "machine": "macos:host", "path": "/p/a.apk", "name": "a.apk", "kind": "apk",
        "applicationId": "com.ex", "versionName": "1.2.3", "versionCode": "7", "minSdk": "24", "targetSdk": "35", "debuggable": false,
        "permissions": ["android.permission.INTERNET"], "fileSize": 2048, "compressed": 1024, "size": 4096, "dexMethods": 100, "testAds": null,
        "certSha": "AB", "certSubject": "CN=x", "certDebug": false, "status": "warn",
        "checks": [{"id": "cert", "source": "signature", "status": "ok", "reason": "match", "params": {"sha": "AB"}}, {"id": "testAds", "source": "strings", "status": "fail", "reason": "found", "params": {"ids": ["ca-app-pub-3940256099942544~3347511713"], "n": 1}}],
        "filesTruncated": false,
    });
    if let Some(s) = skipped {
        e["skipped"] = json!(s);
    }
    e
}

fn plan_app() -> Value {
    json!({
        "kind": "flutter", "dir": "/p", "name": "demo", "version": {"code": 37, "name": "1.4.2"}, "variants": ["release", "noAds"], "noAds": {"name": "NO_ADS", "flavor": false},
        "rows": [{"id": "keystore", "status": "ok", "detail": "found", "file": "/p/key.properties", "line": 3, "params": {"store": "up.jks"}}, {"id": "admobTest", "status": "ok", "detail": "none", "file": null, "line": null, "params": {}}],
        "green": true,
    })
}

fn case() -> Value {
    json!({
        "v": 1, "stamp": "20261221-101010", "package": "com.ex", "startedAt": 1700000000000u64, "endedAt": 1700000060000u64, "durationMs": 60000,
        "device": {"label": "Pixel", "model": "Pixel 7", "android": "14"}, "build": {"versionName": "1.2.3", "versionCode": "7"},
        "videos": ["video-1.mp4"], "segMs": 180000, "marks": [{"ms": 1200, "note": "lag"}],
        "crashes": [{"key": "k1", "kind": "java", "exception": "java.lang.NullPointerException", "head": "NPE at Main", "top": ["at a.B"], "count": 2, "firstMs": 500, "times": [500, 900], "own": true, "lines": ["at a.B"]}],
        "timeline": [{"type": "mark", "ms": 1200, "label": "lag"}, {"type": "crash", "ms": 500, "label": "java.lang.NullPointerException", "key": "k1"}],
        "jank": {"total": 100, "janky": 3}, "note": "n", "logFile": "log.txt", "logLines": 40, "logTruncated": false, "dir": "/p/.jin/qa/cases/20261221-101010",
    })
}

fn watch_state() -> Value {
    json!({"ok": true, "live": [{"device": "R5CT", "label": "Pixel", "since": 1700000000000u64}], "sigs": [{"key": "k1", "kind": "java", "exception": "E", "package": "com.ex", "top": ["at a"], "lines": ["l"], "count": 3, "devices": ["Pixel"], "first": 1, "last": 2}], "max": 4})
}

fn inline() -> Vec<(&'static str, Value, Value)> {
    let items = json!([{"id": "home-1", "screen": "Home", "step": "Open", "expect": "ok", "tag": null}, {"id": "ads-1", "screen": "Ads", "step": "Fill", "expect": "ok", "tag": "ads"}]);
    let review = json!({"ok": true, "items": [{"app": "/p", "version": "1.4.2 (37)", "status": "inReview", "since": 5, "at": 6, "source": "manual"}]});
    let compare = json!({
        "ok": true, "before": entry(None), "after": entry(None),
        "rows": [{"id": "fileSize", "unit": "bytes", "before": 100, "after": 120, "delta": 20, "trend": "worse"}, {"id": "cert", "unit": "text", "before": "X", "after": null, "delta": null, "trend": "na"}],
        "manifest": {"versionName": ["1", "2"], "versionCode": [null, "2"], "applicationId": ["a", "a"], "permissionsAdded": ["B"], "permissionsRemoved": [], "testAdsBefore": [], "testAdsAfter": ["x"]},
        "added": [{"name": "c", "compressed": 9, "size": 9}], "removed": [], "addedCount": 1, "removedCount": 0, "filesPartial": false,
    });
    vec![
        ("ccm:qa-scn-list", json!([{"root": "/p"}]), json!({"ok": true, "dir": "/p/.jin/qa", "scenarios": [{"flow": "login", "file": "/p/.jin/qa/login.yaml", "name": "Login", "package": "com.ex", "ops": ["tap", "assert"], "error": null}], "runner": true, "node": true, "running": false, "last": {"stamp": "20261221-101010", "device": "Pixel", "flows": [{"flow": "login", "ok": false, "error": "runner", "failures": [], "steps": [], "shots": [], "crashes": []}], "stopped": false}})),
        ("ccm:qa-scn-list", json!([{"root": "/p"}]), json!({"ok": true, "dir": "/p/.jin/qa", "scenarios": [], "runner": false, "node": false, "running": false, "last": null})),
        ("ccm:qa-scn-list", json!([{}]), fail("invalid")),
        ("ccm:qa-scn-run", json!([{"root": "/p", "stamp": "20261221-101010", "device": "R5CT", "label": "Pixel", "flows": ["login"], "threshold": 0.05}]), json!({"ok": true, "stamp": "20261221-101010"})),
        ("ccm:qa-scn-stop", json!([{"root": "/p"}]), json!({"ok": true})),
        ("ccm:qa-scn-image", json!([{"root": "/p", "path": "/p/.jin/qa/a.png"}]), json!({"ok": true, "png": "data:image/png;base64,AA=="})),
        ("ccm:qa-scn-export", json!([{"root": "/p", "stamp": "20261221-101010", "day": "2026-12-21"}]), json!({"ok": true, "file": "/p/.planning/qa/2026-12-21/QA.md"})),
        ("ccm:qa-case-start", json!([{"root": "/p", "device": "R5CT", "package": "com.ex", "stamp": "20261221-101010", "label": "Pixel"}]), json!({"ok": true, "startedAt": 1700000000000u64, "segMs": 180000, "segsMax": 10})),
        ("ccm:qa-case-start", json!([{"root": "/p", "device": "R5CT", "package": "com.ex", "stamp": "20261221-101010"}]), fail("busy")),
        ("ccm:qa-case-state", json!([]), json!({"ok": true, "live": [{"device": "R5CT", "root": "/p", "package": "com.ex", "stamp": "20261221-101010", "startedAt": 1700000000000u64, "marks": [{"ms": 10, "note": "a"}], "segments": 1}], "segMs": 180000, "segsMax": 10})),
        ("ccm:qa-case-mark", json!([{"device": "R5CT", "note": "lag"}]), json!({"ok": true, "ms": 1200, "count": 1})),
        ("ccm:qa-case-stop", json!([{"device": "R5CT", "note": "done"}]), json!({"ok": true, "case": case()})),
        ("ccm:qa-case-cancel", json!([{"device": "R5CT"}]), json!({"ok": true})),
        ("ccm:qa-case-list", json!([{"root": "/p"}]), json!({"ok": true, "dir": "/p/.jin/qa/cases", "cases": [{"stamp": "20261221-101010", "package": "com.ex", "startedAt": 1700000000000u64, "durationMs": 60000, "crashes": 1, "marks": 1, "device": "Pixel"}]})),
        ("ccm:qa-case-read", json!([{"root": "/p", "stamp": "20261221-101010"}]), json!({"ok": true, "case": case()})),
        ("ccm:qa-case-read", json!([{"root": "/p", "stamp": "bad"}]), fail("invalid")),
        ("ccm:qa-case-send", json!([{"root": "/p", "stamp": "20261221-101010", "caption": "c"}]), json!({"ok": true})),
        ("ccm:qa-watch-state", json!([]), watch_state()),
        ("ccm:qa-watch-set", json!([{"device": "R5CT", "on": true, "label": "Pixel"}]), watch_state()),
        ("ccm:qa-watch-set", json!([{"device": "R5CT", "on": true}]), fail("limit")),
        ("ccm:qa-watch-clear", json!([{"key": "k1"}]), watch_state()),
        ("ccm:qa-checklist-load", json!([{"root": "/p", "lang": "vi"}]), json!({"ok": true, "exists": true, "source": "json", "file": "/p/.jin/qa/checklist.json", "items": items})),
        ("ccm:qa-checklist-load", json!([{"root": "/p"}]), json!({"ok": false, "error": "parse", "file": "/p/.jin/qa/checklist.json"})),
        ("ccm:qa-checklist-create", json!([{"root": "/p", "lang": "en"}]), json!({"ok": true, "exists": false, "source": "template", "file": "/p/.jin/qa/checklist.json", "items": items})),
        ("ccm:qa-fail", json!([{"root": "/p", "stamp": "20261221-101010", "item": {"id": "ads-1", "screen": "Ads", "step": "Fill"}, "note": "x", "device": "R5CT"}]), json!({"ok": true, "line": "QA fail: Ads / Fill", "shot": "/p/.jin/qa/runs/s/ads-1.png", "todo": null, "shotTried": true})),
        ("ccm:qa-export", json!([{"root": "/p", "stamp": "20261221-101010", "lang": "en", "build": "1.2.3", "when": "now", "results": {"home-1": {"status": "pass"}}}]), json!({"ok": true, "file": "/p/.jin/qa/runs/s/QA.md", "fails": 1, "checked": 2, "total": 2})),
        ("ccm:release-build-plan", json!(["/p"]), json!({"ok": true, "root": "/p", "apps": [plan_app()], "at": 1700000000000u64})),
        ("ccm:release-build-start", json!([{"root": "/p", "app": "/p", "variant": "release", "artifact": "apk"}]), json!({"ok": true, "sessionId": "s1"})),
        ("ccm:release-build-start", json!([{"root": "/p", "app": "/p", "variant": "release", "artifact": "apk"}]), json!({"ok": true})),
        ("ccm:release-build-start", json!([{"root": "/p", "app": "/p", "variant": "release", "artifact": "apk"}]), json!({"ok": false, "error": "preflight", "app": plan_app()})),
        ("ccm:release-build-start", json!([{"root": "/p", "app": "/p", "variant": "release", "artifact": "apk"}]), json!({"ok": false, "error": {"code": "run-pending"}})),
        ("ccm:release-build-start", json!([{"root": "/p", "app": "/p", "variant": "release", "artifact": "apk"}]), json!({"ok": false, "error": {"code": "env", "detail": "no jdk"}})),
        ("ccm:release-build-info", json!([{"root": "/p", "path": "/p/a.apk"}]), json!({"ok": true, "path": "/p/a.apk", "name": "a.apk", "kind": "apk", "size": 2048, "sha256": "ab", "applicationId": "com.ex", "versionName": "1.2.3", "versionCode": "7", "prev": {"name": "b.apk", "versionName": "1.2.2", "fileSize": 2000, "at": 5}, "delta": 48})),
        ("ccm:release-build-info", json!([{"root": "/p", "path": "/p/a.apk"}]), json!({"ok": true, "path": "/p/a.apk", "name": "a.apk", "kind": "apk", "size": 2048, "sha256": null, "applicationId": null, "versionName": null, "versionCode": null, "prev": null, "delta": null})),
        ("ccm:release-review-list", json!([{"root": "/p"}]), review.clone()),
        ("ccm:release-review-set", json!([{"root": "/p", "app": "/p", "version": "1.4.2 (37)", "status": "inReview"}]), review),
        ("ccm:release-send", json!([{"root": "/p", "path": "/p/a.apk", "to": "telegram", "caption": "c"}]), json!({"ok": true, "to": "telegram"})),
        ("ccm:build-pick", json!(["/p"]), json!("/p/a.apk")),
        ("ccm:build-pick", json!(["/p"]), Value::Null),
        ("ccm:build-check", json!([{"root": "/p", "path": "/p/a.apk", "cached": true}]), json!({"ok": true, "entry": entry(None), "skipped": false, "blocked": true, "cached": true})),
        ("ccm:build-check", json!([{"root": "/p", "path": "/p/a.apk"}]), json!({"ok": true, "entry": entry(None), "skipped": false, "blocked": false})),
        ("ccm:build-skip", json!([{"root": "/p", "id": "e1"}]), json!({"ok": true, "skipped": true, "id": "e1"})),
        ("ccm:build-history", json!([{"root": "/p"}]), json!({"ok": true, "machine": "macos:host", "entries": [entry(Some(true))]})),
        ("ccm:build-compare", json!([{"root": "/p", "a": "e1", "b": "e2"}]), compare),
        ("ccm:build-compare", json!([{"root": "/p", "a": "e1"}]), fail("invalid")),
        ("ccm:dev-open-app", json!(["R5CT", "com.ex"]), json!({"ok": true})),
        ("ccm:dev-open-app", json!(["R5CT", "com.ex"]), json!({"ok": false, "error": "launch-failed", "detail": "x"})),
        ("ccm:dev-clear-data", json!(["R5CT", "com.ex"]), fail("cancelled")),
        ("ccm:dev-reinstall", json!(["R5CT", "com.ex", "/p/a.apk"]), json!({"ok": true})),
        ("ccm:handoff-list", json!(["/p"]), json!([{"name": "HANDOFF-a.md", "modifiedAt": 9, "bytes": 120}])),
        ("ccm:handoff-list", json!(["/p"]), json!([])),
        ("ccm:handoff-preview", json!(["/p", "HANDOFF-a.md"]), json!({"ok": true, "lines": ["a", "b"]})),
        ("ccm:handoff-preview", json!(["/p", "x"]), json!({"ok": false})),
        ("ccm:real-paths", json!([["/a/link"]]), json!({"/a/link": "/a/real"})),
        ("ccm:real-paths", json!([[]]), json!({})),
        ("ccm:jin-glossary", json!([]), json!([{"avoid": "tran", "use": "max", "strict": true}])),
        ("ccm:jin-glossary", json!([]), Value::Null),
        ("ccm:jin-lib-index", json!([]), json!([{"id": "android/ads-aoa", "platform": "android", "summary": "App Open", "tags": ["ads"]}])),
        ("ccm:jin-lib-index", json!([]), Value::Null),
        ("ccm:error-seen", json!([{"project": "/p", "kind": "run", "text": "boom", "id": "r1", "day": "2026-12-21"}]), json!({"count": 2, "prev": 100})),
        ("ccm:error-seen", json!([{"project": "/p", "kind": "run", "text": "boom", "id": "r1", "day": "2026-12-21"}]), json!({"count": 1, "prev": null})),
        ("ccm:error-seen", json!([{"project": "/p", "kind": "x", "text": "", "id": "", "day": ""}]), Value::Null),
    ]
}

fn root() -> String {
    rd::world().proj.to_string_lossy().to_string()
}

fn register_all(d: &mut core_desk::Desk, env: &core_desk::DeskEnv) {
    ui_api::qa::register(d, env);
    ui_api::release_build::register(d, env);
    ui_api::build_check::register(d, env);
    ui_api::dev_actions::register(d, env);
    ui_api::handoff_kit::register(d, env);
}

#[test]
fn qa_release_build_and_kit_match_the_old_handlers() {
    let r = root();
    let steps = vec![
        s("ccm:qa-scn-list", json!([{"root": r}])),
        s("ccm:qa-scn-list", json!([{"root": "/definitely/not/inside/base"}])),
        s("ccm:qa-scn-stop", json!([{"root": r}])),
        s("ccm:qa-scn-run", json!([{"root": r, "stamp": "bad"}])),
        s("ccm:qa-scn-image", json!([{"root": r, "path": "x.txt"}])),
        s("ccm:qa-scn-export", json!([{"root": r, "stamp": "20261221-101010", "day": "2026-12-21"}])),
        s("ccm:qa-case-state", json!([])),
        s("ccm:qa-case-list", json!([{"root": r}])),
        s("ccm:qa-case-read", json!([{"root": r, "stamp": "20261221-101010"}])),
        s("ccm:qa-case-start", json!([{"root": r}])),
        s("ccm:qa-case-mark", json!([{"device": "R5CT", "note": "x"}])),
        s("ccm:qa-case-stop", json!([{"device": "R5CT"}])),
        s("ccm:qa-case-cancel", json!([{"device": "R5CT"}])),
        s("ccm:qa-watch-state", json!([])),
        s("ccm:qa-watch-set", json!([{"device": "R5CT"}])),
        s("ccm:qa-watch-clear", json!([{}])),
        s("ccm:qa-checklist-load", json!([{"root": r, "lang": "vi"}])),
        s("ccm:qa-checklist-load", json!([{"root": "/definitely/not/inside/base"}])),
        s("ccm:qa-checklist-create", json!([{"root": r, "lang": "en"}])),
        s("ccm:qa-checklist-load", json!([{"root": r}])),
        s("ccm:qa-export", json!([{"root": r, "stamp": "20261221-101010", "lang": "en", "build": "1.0", "when": "now", "results": {}}])),
        s("ccm:release-build-plan", json!([r])),
        s("ccm:release-build-plan", json!(["/definitely/not/inside/base"])),
        s("ccm:release-build-start", json!([{"root": r}])),
        s("ccm:release-build-info", json!([{"root": r, "path": "/nope.apk"}])),
        s("ccm:release-review-list", json!([{"root": r}])),
        s("ccm:release-review-set", json!([{"root": r, "app": r, "version": "1.0 (1)", "status": "bogus"}])),
        s("ccm:release-send", json!([{"root": r, "path": "/nope.apk", "to": "telegram"}])),
        s("ccm:build-check", json!([{"root": r, "path": "/nope.apk"}])),
        s("ccm:build-skip", json!([{"root": r, "id": "nope"}])),
        s("ccm:build-history", json!([{"root": r}])),
        s("ccm:build-compare", json!([{"root": r, "a": "x", "b": "y"}])),
        s("ccm:dev-open-app", json!(["R5CT", "bad pkg"])),
        s("ccm:dev-clear-data", json!(["-x", "com.ex"])),
        s("ccm:dev-reinstall", json!(["R5CT", "com.ex", "relative.apk"])),
        s("ccm:handoff-list", json!([r])),
        s("ccm:handoff-list", json!(["relative"])),
        s("ccm:handoff-preview", json!([r, "HANDOFF-none.md"])),
        s("ccm:real-paths", json!([[r, "relative"]])),
        s("ccm:real-paths", json!(["x"])),
        s("ccm:error-seen", json!([{"project": r, "kind": "run", "text": "boom here", "id": "r1", "day": "2026-12-21"}])),
        s("ccm:error-seen", json!([{}])),
    ];
    let outs = rd::run_pairs(&steps, false, register_all);
    assert_same(&outs);
    assert_eq!(outs[1].new, json!({"ok": false, "error": "denied"}));
    assert_eq!(outs[3].new, json!({"ok": false, "error": "invalid"}));
    assert_eq!(outs[6].new["live"], json!([]));
    assert_eq!(outs[16].new["source"], json!("template"));
    assert_eq!(outs[40].new["count"], json!(1));
}

#[test]
fn qa_release_build_and_kit_fixtures_roundtrip() {
    let checked = check_fixtures(&table(), &inline());
    assert!(checked >= 60, "only {checked} fixtures");
}

#[test]
fn every_qa_release_build_and_kit_channel_has_a_typed_row() {
    let mut declared = ui_api::qa::channels();
    declared.extend(ui_api::release_build::channels());
    declared.extend(ui_api::build_check::channels());
    declared.extend(ui_api::dev_actions::channels());
    declared.extend(ui_api::handoff_kit::channels());
    assert_rows(declared, &table(), 40);
}
