#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod rd;

use rd::{assert_rows, assert_same, check_fixtures, record, run_pairs, s, sd, sn, Row, Step};
use serde_json::{json, Value};
use ui_api::git::fwd::NoArgs;
use ui_api::preview::*;
use ui_api::wire::StrArg;

fn layout_file() -> Value {
    json!("<BASE>/droid/app/src/main/res/layout/a.xml")
}

fn drawable_file() -> Value {
    json!("<BASE>/droid/app/src/main/res/drawable/d.xml")
}

fn device() -> Value {
    json!({"width": 1080, "height": 1920, "density": 420})
}

fn layout() -> Value {
    json!({"project": "<BASE>/proj", "name": "Work", "panes": {"p1": {"kind": "changes", "cwd": "<BASE>/proj"}}, "tabs": [{"root": {"pane": "p1"}, "focus": "p1"}]})
}

fn steps() -> Vec<Step> {
    vec![
        sn("ccm:layout-status", json!([])),
        s("ccm:layout-install-status", json!([])),
        sd("ccm:layout-download", json!([])),
        s("ccm:layout-uninstall", json!([])),
        s("ccm:layout-render", json!([{"file": layout_file(), "device": device(), "theme": null, "locale": null, "night": false, "scale": 1, "slot": 0, "text": null}])),
        s("ccm:layout-render", json!([{"file": "/outside/a.xml", "device": device()}])),
        s("ccm:layout-render", json!([{"file": layout_file(), "device": {"width": "x"}}])),
        s("ccm:drawable-render", json!([{"file": drawable_file(), "width": 64, "height": 64, "density": 160, "states": ["pressed"], "night": false, "text": null}])),
        s("ccm:drawable-render", json!([{"file": "/outside/d.xml", "width": 64, "height": 64, "density": 160}])),
        s("ccm:layout-warmup", json!([{"file": layout_file()}])),
        s("ccm:layout-warmup", json!([{"file": "/outside/a.xml"}])),
        s("ccm:layout-model-status", json!([{"file": layout_file()}])),
        s("ccm:layout-model-status", json!([{"file": "/outside/a.xml"}])),
        s("ccm:layout-model-refresh", json!([{"file": layout_file()}])),
        s("ccm:layout-model-pick", json!([{"file": layout_file(), "module": ":app"}])),
        s("ccm:layouts-list", json!(["<BASE>/proj"])),
        s("ccm:layouts-save", json!([layout()])),
        s("ccm:layouts-save", json!([{"name": "x"}])),
        s("ccm:layouts-list", json!(["<BASE>/proj"])),
        s("ccm:layouts-delete", json!(["<BASE>/proj", "missing"])),
        s("ccm:layouts-start", json!(["<BASE>/proj", null])),
        s("ccm:layouts-start", json!(["<BASE>/proj"])),
        s("ccm:layouts-start", json!(["<BASE>/proj", "missing"])),
        s("ccm:fwp-scan", json!(["<BASE>/proj", true])),
        s("ccm:fwp-scan", json!(["<BASE>/proj", false])),
        s("ccm:fwp-scan", json!(["/outside", true])),
        s("ccm:fwp-start", json!(["<BASE>/proj", "emulator-5554", null])),
        s("ccm:fwp-start", json!(["/outside", "emulator-5554", null])),
        s("ccm:fwp-show", json!(["a#b"])),
        s("ccm:fwp-show", json!([""])),
        s("ccm:fwp-get", json!([])),
        s("ccm:fwp-stop", json!([])),
    ]
}

fn table() -> Vec<Row> {
    vec![
        row!("ccm:layout-status", NoArgs, LayoutStatus),
        row!("ccm:layout-download", NoArgs, LayoutBundleStatus),
        row!("ccm:layout-install-status", NoArgs, LayoutInstallStatus),
        row!("ccm:layout-uninstall", NoArgs, LayoutUninstall),
        row!("ccm:layout-render", LayoutRenderReq, LayoutOutcome<LayoutRenderOk>),
        row!("ccm:drawable-render", DrawableRenderReq, LayoutOutcome<DrawableRenderOk>),
        row!("ccm:layout-warmup", LayoutFileReq, LayoutOutcome<LayoutOk>),
        row!("ccm:layout-model-status", LayoutFileReq, Option<LayoutModelInfo>),
        row!("ccm:layout-model-refresh", LayoutFileReq, Option<LayoutModelInfo>),
        row!("ccm:layout-model-pick", LayoutModelPickReq, Option<LayoutModelInfo>),
        row!("ccm:layouts-list", StrArg, Vec<Value>),
        row!("ccm:layouts-save", LayoutsSaveReq, LayoutsSaveResult),
        row!("ccm:layouts-delete", LayoutsDeleteReq, bool),
        row!("ccm:layouts-start", LayoutsStartReq, bool),
        row!("ccm:fwp-scan", FwpScanReq, FwpScanResult),
        row!("ccm:fwp-start", FwpStartReq, FwpResult),
        row!("ccm:fwp-show", StrArg, FwpResult),
        row!("ccm:fwp-stop", NoArgs, FwpResult),
        row!("ccm:fwp-get", NoArgs, FwpSnapshot),
    ]
}

fn inline() -> Vec<(&'static str, Value, Value)> {
    let bundle = json!({"state": "downloading", "pct": 40});
    let model = json!({"target": {"root": "/p", "module": ":app", "name": "a"}, "library": {"module": ":lib", "candidates": [":app"], "linked": false}, "state": {"state": "ready", "at": 5, "resCount": 3, "classpathCount": 4, "warnings": 0}, "hasModel": true, "themes": ["Theme.A"], "codeChanged": false});
    let none = json!({"target": null, "reason": "no-module", "state": {"state": "none"}, "hasModel": false, "themes": []});
    let render = json!({"ok": true, "width": 1080, "height": 1920, "viewTree": {"class": "L", "bounds": [0, 0, 1, 1], "children": []}, "diagnostics": [{"severity": "info", "message": "m"}], "renderMs": 33, "frameworkOnly": false, "builtinLibs": true, "sourceOnly": false, "prebuiltAt": 5, "pngUrl": "http://127.0.0.1:1/a.png", "cached": true});
    let drawable = json!({"ok": true, "kind": "color", "pngUrl": null, "width": 64, "height": 64, "swatches": [{"state": "pressed", "color": "#FF000000"}], "diagnostics": [], "renderMs": 3, "frameworkOnly": true, "builtinLibs": false, "sourceOnly": false});
    let entry = json!({"id": "a.dart#b", "file": "a.dart", "line": 3, "symbol": "b", "label": "B", "call": "b()", "kind": "class", "skipped": "params"});
    let err = json!({"code": "build", "detail": "d", "build": {"file": "a.dart", "line": 1, "col": 2, "message": "m", "severity": "error"}, "entry": "a.dart#b"});
    vec![
        ("ccm:layout-download", json!([]), bundle),
        ("ccm:layout-status", json!([]), json!({"bundle": {"state": "ready", "dir": "/k"}, "jdk": {"ok": true, "home": "/jdk", "version": 17}, "daemon": "ready", "jar": true, "apiLevel": 36, "stage": null})),
        ("ccm:layout-status", json!([]), json!({"bundle": {"state": "error", "code": "net"}, "jdk": {"ok": false, "code": "jdk-missing", "detail": "d"}, "daemon": "starting", "jar": false, "apiLevel": 36, "stage": "jvm"})),
        ("ccm:layout-uninstall", json!([]), json!({"ok": false, "code": "busy", "status": {"available": true, "installed": false, "version": null, "pinnedVersion": "1.0", "sizeBytes": 0, "downloadBytes": 10, "bundle": {"state": "missing"}}})),
        ("ccm:layout-render", json!([{"file": "/p/a.xml", "device": {"width": 1}}]), render),
        ("ccm:layout-render", json!([{"file": "/p/a.xml", "device": {"width": 1}}]), json!({"ok": false, "code": "render-failed", "detail": "d"})),
        ("ccm:drawable-render", json!([{"file": "/p/d.xml"}]), drawable),
        ("ccm:layout-warmup", json!([{"file": "/p/a.xml"}]), json!({"ok": true})),
        ("ccm:layout-model-status", json!([{"file": "/p/a.xml"}]), model),
        ("ccm:layout-model-status", json!([{"file": "/p/a.xml"}]), none),
        ("ccm:layouts-save", json!([{"name": "x"}]), json!({"ok": true, "layout": {"id": "i", "project": "/p", "name": "x", "panes": {}, "tabs": []}})),
        ("ccm:fwp-scan", json!(["/p", true]), json!({"flutter": true, "root": "/p", "entries": [entry]})),
        ("ccm:fwp-start", json!(["/p", "d", null]), json!({"ok": false, "error": err})),
        ("ccm:fwp-get", json!([]), json!({"state": "running", "root": "/p", "deviceId": "d", "appId": "a", "current": "a.dart#b", "progress": null, "error": err, "entries": [entry], "log": ["x"]})),
    ]
}

#[test]
fn typed_handlers_match_the_old_ones() {
    let outs = run_pairs(&steps(), false, ui_api::preview::register);
    assert_same(&outs);
    record(&outs);
}

#[test]
fn fixtures_roundtrip_through_the_typed_structs() {
    let checked = check_fixtures(&table(), &inline());
    assert!(checked >= 19, "only {checked} fixtures");
}

#[test]
fn every_preview_channel_has_a_typed_row() {
    assert_rows(ui_api::preview::channels(), &table(), 19);
}
