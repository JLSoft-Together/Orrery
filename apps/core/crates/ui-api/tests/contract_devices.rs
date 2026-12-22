#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod rd;

use rd::{assert_rows, assert_same, check_fixtures, record, run_pairs, s, sd, sn, Row, Step};
use serde_json::{json, Value};
use ui_api::devices::conn::*;
use ui_api::devices::data::*;
use ui_api::devices::tools::*;
use ui_api::devices::*;
use ui_api::git::fwd::NoArgs;
use ui_api::wire::StrArg;

const TRANSFER: &str = "0123456789abcdef";

fn missing_adb() -> Vec<Step> {
    vec![
        s("ccm:dev-snapshot", json!([])),
        s("ccm:dev-hold", json!([true])),
        s("ccm:dev-hold", json!([false])),
        s("ccm:dev-hold", json!(["x"])),
        s("ccm:dev-connect", json!(["1.2.3.4:5555"])),
        s("ccm:dev-connect", json!(["not an address"])),
        s("ccm:dev-pair", json!(["1.2.3.4:37000", "123456"])),
        s("ccm:dev-pair", json!(["1.2.3.4:37000", "12"])),
        s("ccm:dev-disconnect", json!([["abc"]])),
        s("ccm:dev-connect-many", json!([["1.2.3.4:5555"]])),
        s("ccm:dev-to-wifi", json!(["abc"])),
        s("ccm:dev-remove", json!([["abc"]])),
        s("ccm:dev-alias", json!(["abc", "x"])),
        s("ccm:dev-auto-connect", json!([false])),
        s("ccm:dev-agent-input", json!([false])),
        s("ccm:dev-agent-input", json!(["x"])),
        s("ccm:dev-input", json!(["abc", {"type": "tap", "x": 1, "y": 2}])),
        s("ccm:dev-input", json!(["abc", {"type": "shell"}])),
        s("ccm:dev-tap-node", json!(["abc", {"text": "OK"}, false])),
        s("ccm:dev-screen", json!(["abc", true])),
        s("ccm:dev-clipboard-get", json!(["abc"])),
        s("ccm:dev-clipboard-set", json!(["abc", "x", false])),
        s("ccm:dev-discover", json!([])),
        s("ccm:dev-qr-start", json!([])),
        s("ccm:dev-qr-cancel", json!(["orrery-none"])),
        s("ccm:dev-screencap", json!(["abc"])),
        s("ccm:dev-uidump", json!(["abc"])),
        s("ccm:dev-ui-read", json!(["abc", null])),
        s("ccm:dev-ui-set", json!(["abc", {"key": "night", "value": "yes"}, null])),
        s("ccm:dev-ui-restore", json!(["abc", null])),
        s("ccm:dev-manifest", json!(["<BASE>/droid"])),
        s("ccm:dev-manifest", json!(["/outside"])),
        s("ccm:dev-launch", json!(["abc", {"kind": "uri", "uri": "http://x", "pkg": null}])),
        s("ccm:avd-list", json!([])),
        s("ccm:avd-start", json!(["Pixel_7", "normal"])),
        s("ccm:avd-stop", json!(["Pixel_7"])),
        s("ccm:dev-install", json!(["abc", "<BASE>/x.apk"])),
        s("ccm:dev-install", json!(["abc", "/x.apk"])),
        s("ccm:dev-bundle-info", json!(["/x.xapk"])),
        s("ccm:dev-bundle-info", json!(["<BASE>/x.apk"])),
        s("ccm:dev-open-pair", json!(["abc", "WIFI:T:ADB;S:x;P:1;;"])),
        s("ccm:dev-reverse", json!(["abc", 8080, true])),
        s("ccm:dev-pkg-version", json!(["abc", "com.ex"])),
        s("ccm:dev-variant", json!([{"op": "sweep"}])),
        s("ccm:dev-variant", json!([{"op": "apply", "id": "abc", "night": true}])),
        s("ccm:dev-built-apk", json!(["<BASE>/droid", ":app", "debug"])),
        s("ccm:apk-pick", json!([null])),
        s("ccm:apk-analyze", json!([{"path": "/x.apk", "root": null}])),
        s("ccm:apk-analyze", json!([{"path": "<BASE>/x.apk", "root": null}])),
        s("ccm:apk-compare", json!([{"path": "/x.apk", "other": "/y.apk"}])),
        s("ccm:capture-get", json!([])),
        s("ccm:capture-pick", json!([])),
        s("ccm:capture-set", json!([{"asFile": false}])),
        s("ccm:capture-set", json!(["bad"])),
        s("ccm:capture-shot", json!([{"png": "x", "device": "d", "frame": null}])),
        s("ccm:capture-open", json!([])),
        s("ccm:phone-state", json!([])),
        s("ccm:phone-set", json!([{"enabled": true, "idleMinutes": 10}])),
        s("ccm:phone-set", json!([{"ntfyTopic": "abc"}])),
        s("ccm:phone-set", json!(["bad"])),
        s("ccm:phone-test", json!([])),
        s("ccm:dev-rec-start", json!(["abc"])),
        s("ccm:dev-rec-stop", json!(["abc"])),
        s("ccm:dev-rec-cancel", json!(["abc"])),
        s("ccm:dev-rec-save", json!([TRANSFER, "clip"])),
        s("ccm:dev-rec-discard", json!([TRANSFER])),
        s("ccm:devfs-list", json!(["abc", {"kind": "sdcard"}, "/sdcard"])),
        s("ccm:devfs-mkdir", json!(["abc", {"kind": "sdcard"}, "/sdcard", "x"])),
        s("ccm:devfs-delete", json!(["abc", {"kind": "sdcard"}, "/sdcard/x", false])),
        s("ccm:devfs-pull", json!(["abc", {"transfer": TRANSFER, "scope": {"kind": "sdcard"}, "path": "/sdcard/x", "kind": "file", "size": 1, "dest": {"kind": "pick"}}])),
        s("ccm:devfs-push", json!(["abc", {"transfer": TRANSFER, "scope": {"kind": "sdcard"}, "dir": "/sdcard", "source": {"kind": "pick"}}])),
        s("ccm:devfs-cancel", json!([TRANSFER])),
        s("ccm:devfs-open", json!(["/tmp/none.txt", "open"])),
        s("ccm:perf-history", json!(["com.ex"])),
        s("ccm:perf-clear", json!(["com.ex"])),
        s("ccm:perf-reset", json!(["abc", "com.ex"])),
        s("ccm:perf-measure", json!(["abc", "com.ex", "Pixel"])),
        s("ccm:perf-cold", json!(["abc", "com.ex", "Pixel"])),
        s("ccm:appdata-list", json!(["abc", "com.ex"])),
        s("ccm:appdata-db-open", json!(["abc", "com.ex", "a.db"])),
        s("ccm:appdata-db-rows", json!([TRANSFER, "t", 0])),
        s("ccm:appdata-db-query", json!([TRANSFER, "select 1"])),
        s("ccm:appdata-db-close", json!([TRANSFER])),
        s("ccm:appdata-prefs-read", json!(["abc", "com.ex", "p.xml"])),
        s("ccm:appdata-prefs-write", json!(["abc", "com.ex", "p.xml", {"key": "k", "type": "string", "before": "a", "after": "b"}])),
        s("ccm:appdata-prefs-restore", json!(["abc", "com.ex", "p.xml"])),
        s("ccm:appdata-export", json!(["abc", "com.ex"])),
        s("ccm:appdata-import", json!(["abc", "com.ex", "Pixel"])),
        sd("ccm:dev-remove", json!([["abc"]])),
    ]
}

fn fake_adb() -> Vec<Step> {
    vec![
        s("ccm:dev-snapshot", json!([])),
        s("ccm:dev-pkg-version", json!(["FAKE123", "com.ex"])),
        s("ccm:dev-reverse", json!(["FAKE123", 8080, true])),
        s("ccm:dev-install", json!(["FAKE123", "<BASE>/x.apk"])),
        s("ccm:dev-launch", json!(["FAKE123", {"kind": "uri", "uri": "http://x", "pkg": null}])),
        s("ccm:dev-open-pair", json!(["FAKE123", "WIFI:T:ADB;S:x;P:1;;"])),
        s("ccm:dev-screencap", json!(["FAKE123"])),
        s("ccm:dev-uidump", json!(["FAKE123"])),
        s("ccm:dev-ui-read", json!(["FAKE123", null])),
        s("ccm:dev-disconnect", json!([["FAKE123"]])),
        s("ccm:dev-connect-many", json!([["1.2.3.4:5555"]])),
        s("ccm:dev-discover", json!([])),
        s("ccm:dev-to-wifi", json!(["FAKE123"])),
        s("ccm:dev-alias", json!(["FAKE123", "desk phone"])),
        s("ccm:dev-snapshot", json!([])),
        s("ccm:dev-alias", json!(["FAKE123", null])),
        s("ccm:dev-auto-connect", json!([false])),
        s("ccm:dev-remove", json!([["FAKE123"]])),
        s("ccm:dev-variant", json!([{"op": "apply", "id": "FAKE123", "night": true}])),
        s("ccm:dev-variant", json!([{"op": "restore", "id": "FAKE123"}])),
        s("ccm:devfs-list", json!(["FAKE123", {"kind": "sdcard"}, "/sdcard"])),
        s("ccm:devfs-mkdir", json!(["FAKE123", {"kind": "sdcard"}, "/sdcard", "x"])),
        s("ccm:devfs-delete", json!(["FAKE123", {"kind": "sdcard"}, "/sdcard/x", false])),
        sd("ccm:devfs-delete", json!(["FAKE123", {"kind": "sdcard"}, "/sdcard/x", false])),
        s("ccm:perf-reset", json!(["FAKE123", "com.ex"])),
        s("ccm:perf-measure", json!(["FAKE123", "com.ex", "Pixel"])),
        s("ccm:perf-history", json!(["com.ex"])),
        s("ccm:perf-clear", json!(["com.ex"])),
        s("ccm:appdata-list", json!(["FAKE123", "com.ex"])),
        s("ccm:dev-rec-start", json!(["FAKE123"])),
        s("ccm:dev-rec-stop", json!(["FAKE123"])),
        sn("ccm:avd-list", json!([])),
    ]
}

fn table() -> Vec<Row> {
    vec![
        row!("ccm:dev-snapshot", NoArgs, DevSnapshot),
        row!("ccm:dev-hold", DevHoldReq, bool),
        row!("ccm:dev-connect", StrArg, DevResult),
        row!("ccm:dev-pair", DevPairReq, DevResult),
        row!("ccm:dev-disconnect", DevIdsReq, Vec<DevBatch>),
        row!("ccm:dev-connect-many", DevIdsReq, Vec<DevBatch>),
        row!("ccm:dev-to-wifi", StrArg, DevResult),
        row!("ccm:dev-remove", DevIdsReq, DevResult),
        row!("ccm:dev-alias", DevAliasReq, DevResult),
        row!("ccm:dev-auto-connect", DevAutoConnectReq, DevResult),
        row!("ccm:dev-agent-input", DevAgentInputReq, DevResult),
        row!("ccm:dev-input", DevInputReq, DevInputResult),
        row!("ccm:dev-tap-node", DevTapNodeReq, DevInputResult),
        row!("ccm:dev-screen", DevScreenReq, DevInputResult),
        row!("ccm:dev-clipboard-get", StrArg, DevClipResult),
        row!("ccm:dev-clipboard-set", DevClipSetReq, DevInputResult),
        row!("ccm:dev-discover", NoArgs, DevBatchResult),
        row!("ccm:dev-qr-start", NoArgs, QrStartResult),
        row!("ccm:dev-qr-cancel", StrArg, DevResult),
        row!("ccm:dev-screencap", DevShotReq, DevCapture),
        row!("ccm:dev-uidump", StrArg, DevUiDump),
        row!("ccm:dev-ui-read", DevUiReadReq, DevUiResult),
        row!("ccm:dev-ui-set", DevUiSetReq, DevUiResult),
        row!("ccm:dev-ui-restore", DevUiReadReq, DevUiResult),
        row!("ccm:dev-manifest", StrArg, DevManifest),
        row!("ccm:dev-launch", DevLaunchReq, DevResult),
        row!("ccm:avd-list", NoArgs, AvdList),
        row!("ccm:avd-start", AvdStartReq, DevResult),
        row!("ccm:avd-stop", StrArg, DevResult),
        row!("ccm:dev-rec-start", StrArg, RecStart),
        row!("ccm:dev-rec-stop", StrArg, RecStop),
        row!("ccm:dev-rec-cancel", StrArg, DevResult),
        row!("ccm:dev-rec-save", RecSaveReq, RecSave),
        row!("ccm:dev-rec-discard", StrArg, bool),
        row!("ccm:devfs-list", DevFsListReq, DevFsList),
        row!("ccm:devfs-mkdir", DevFsMkdirReq, DevFsResult),
        row!("ccm:devfs-delete", DevFsDeleteReq, DevFsResult),
        row!("ccm:devfs-pull", DevFsTransferReq, DevFsPulled),
        row!("ccm:devfs-push", DevFsTransferReq, DevFsPushed),
        row!("ccm:devfs-cancel", StrArg, bool),
        row!("ccm:devfs-open", DevFsOpenReq, bool),
        row!("ccm:perf-history", StrArg, PerfHistory),
        row!("ccm:perf-clear", StrArg, PerfHistory),
        row!("ccm:perf-reset", PerfResetReq, PerfReset),
        row!("ccm:perf-measure", PerfMeasureReq, PerfMeasure),
        row!("ccm:perf-cold", PerfMeasureReq, PerfMeasure),
        row!("ccm:appdata-list", AppDataListReq, AppDataList),
        row!("ccm:appdata-db-open", AppDbOpenReq, AppDbOpen),
        row!("ccm:appdata-db-rows", AppDbRowsReq, AppDbRows),
        row!("ccm:appdata-db-query", AppDbQueryReq, AppDbRows),
        row!("ccm:appdata-db-close", StrArg, bool),
        row!("ccm:appdata-prefs-read", AppPrefsReq, AppPrefs),
        row!("ccm:appdata-prefs-write", AppPrefsWriteReq, AppPrefs),
        row!("ccm:appdata-prefs-restore", AppPrefsReq, AppPrefs),
        row!("ccm:appdata-export", AppDataListReq, AppDataExport),
        row!("ccm:appdata-import", AppDataImportReq, AppDataImport),
        row!("ccm:dev-install", DevInstallReq, DevResult),
        row!("ccm:dev-bundle-info", StrArg, BundleInfo),
        row!("ccm:dev-open-pair", DevOpenPairReq, DevResult),
        row!("ccm:dev-reverse", DevReverseReq, DevResult),
        row!("ccm:dev-pkg-version", DevPkgVersionReq, PkgVersion),
        row!("ccm:dev-variant", DevVariantReq, VariantResult),
        row!("ccm:dev-built-apk", DevBuiltApkReq, BuiltApk),
        row!("ccm:apk-pick", StrArg, Option<String>),
        row!("ccm:apk-analyze", ApkAnalyzeReq, ApkResult),
        row!("ccm:apk-compare", ApkCompareReq, ApkCompareResult),
        row!("ccm:capture-get", NoArgs, CaptureStatus),
        row!("ccm:capture-pick", NoArgs, CaptureStatus),
        row!("ccm:capture-set", CaptureSetReq, Option<CaptureStatus>),
        row!("ccm:capture-shot", CaptureShotReq, CaptureShot),
        row!("ccm:capture-open", NoArgs, bool),
        row!("ccm:phone-state", NoArgs, PhoneState),
        row!("ccm:phone-set", PhoneSetReq, PhoneSetResult),
        row!("ccm:phone-test", NoArgs, PhoneTestResult),
    ]
}

fn sizes(c: u64, z: u64) -> Value {
    json!({"compressed": c, "size": z})
}

fn report() -> Value {
    json!({
        "path": "/p/app.apk", "name": "app.apk", "kind": "apk", "fileSize": 100, "mtime": 5, "entries": 2, "compressed": 80, "size": 200,
        "groups": [{"id": "dex", "kind": "dex", "sub": null, "compressed": 50, "size": 120, "files": 1}, {"id": "lib:arm64", "kind": "lib", "sub": "arm64", "compressed": 30, "size": 80, "files": 1}],
        "top": [{"name": "classes.dex", "compressed": 50, "size": 120}],
        "manifest": {"pkg": "com.ex", "versionCode": "1", "versionName": "1.0", "minSdk": "21", "targetSdk": null, "compileSdk": null, "debuggable": false, "permissions": ["android.permission.INTERNET"]},
        "dexMethods": 1200, "dexFiles": 1,
    })
}

fn diff() -> Value {
    let side = json!({"name": "a.apk", "fileSize": 10, "compressed": 8, "size": 20, "versionName": null, "versionCode": "2", "analyzedAt": 9});
    json!({
        "before": side, "after": side,
        "groups": [{"id": "dex", "kind": "dex", "sub": null, "before": sizes(1, 2), "after": null}],
        "added": [{"name": "n", "before": null, "after": sizes(1, 2)}], "removed": [], "changed": [{"name": "c", "before": sizes(1, 2), "after": sizes(2, 3)}],
        "addedCount": 1, "removedCount": 0, "changedCount": 1,
    })
}

fn inline() -> Vec<(&'static str, Value, Value)> {
    let dev = json!({"id": "FAKE", "state": "ready", "transport": "usb", "model": "M", "product": null, "device": null, "transportId": "1", "alias": null, "name": "M", "online": true, "lastSeen": 5});
    let old = json!({"id": "OLD", "state": "offline", "transport": "wifi", "model": null, "product": null, "device": null, "transportId": null, "alias": "x", "name": "x", "online": false, "lastSeen": null});
    let node = json!({"parent": -1, "depth": 0, "cls": "android.widget.FrameLayout", "resId": "", "text": "", "desc": "", "pkg": "com.ex", "bounds": [0, 0, 10, 10], "clickable": false, "focusable": true});
    let ui_state = json!({"sdk": 34, "night": "no", "fontScale": 1.0, "density": {"physical": 420, "override": null}, "animationsOff": false, "locale": {"supported": true, "pkg": null, "current": "en-US"}, "changed": ["night"]});
    let sample = json!({"id": "p1", "at": 5, "pkg": "com.ex", "device": "Pixel", "kind": "measure", "frames": {"total": 10, "janky": 1, "jankyPct": 10.0, "p50": 4, "p90": 8, "p95": null, "p99": null}, "memory": {"totalPss": 100, "javaHeap": 10, "nativeHeap": null, "graphics": null, "totalRss": null}, "coldStart": null, "sinceResetMs": 4});
    let cold = json!({"id": "p2", "at": 6, "pkg": "com.ex", "device": "Pixel", "kind": "cold", "frames": null, "memory": null, "coldStart": {"totalMs": 400, "waitMs": 410, "launchState": "COLD"}});
    let rows = json!({"ok": true, "columns": ["a", "b"], "rows": [[1, "x"], [null, {"blob": 3}]], "total": null, "truncated": false});
    let phone = json!({"enabled": true, "channel": "discord", "idleMinutes": 5, "configured": true, "host": "ntfy.sh", "keychain": true, "lastError": "network"});
    vec![
        ("ccm:dev-snapshot", json!([]), json!({"adb": "/sdk/adb", "devices": [dev, old], "autoConnect": true})),
        ("ccm:dev-snapshot", json!([]), json!({"adb": null, "devices": [], "autoConnect": true, "agentInput": false})),
        ("ccm:dev-tap-node", json!(["a", {"text": "OK"}, true]), json!({"ok": true, "via": "agent", "x": 4, "y": 5})),
        ("ccm:dev-clipboard-get", json!(["a"]), json!({"ok": true, "text": null, "truncated": false})),
        ("ccm:dev-clipboard-set", json!(["a", "x", true]), json!({"ok": false, "error": "needs-agent"})),
        ("ccm:dev-connect", json!(["a:1"]), json!({"ok": true, "detail": "paired"})),
        ("ccm:dev-disconnect", json!([["a"]]), json!([{"id": "a", "result": {"ok": true}}, {"id": "b", "result": {"ok": false, "error": "not-connected"}}])),
        ("ccm:dev-discover", json!([]), json!([{"id": "a", "result": {"ok": true}}])),
        ("ccm:dev-qr-start", json!([]), json!({"id": "orrery-a", "payload": "WIFI:T:ADB;S:x;P:1;;"})),
        ("ccm:dev-screencap", json!(["a"]), json!({"ok": true, "png": "data:image/png;base64,AA==", "width": 2, "height": 3})),
        ("ccm:dev-uidump", json!(["a"]), json!({"ok": true, "nodes": [node], "rotation": 0, "density": 420})),
        ("ccm:dev-ui-read", json!(["a", null]), json!({"ok": true, "state": ui_state})),
        ("ccm:dev-ui-set", json!(["a", {"key": "night", "value": "yes"}, "com.ex"]), json!({"ok": true, "state": ui_state})),
        ("ccm:avd-list", json!([]), json!({"ok": true, "avds": [{"name": "P7", "displayName": "P 7", "api": 34, "abi": "arm64-v8a", "device": "pixel_7", "tag": null, "serial": "emulator-5554"}]})),
        ("ccm:dev-rec-start", json!(["a"]), json!({"ok": true, "startedAt": 5, "limitMs": 180000})),
        ("ccm:dev-rec-stop", json!(["a"]), json!({"ok": true, "token": TRANSFER, "bytes": 9, "durationMs": 100, "frames": ["data:image/png;base64,AA=="], "framesFailed": 0})),
        ("ccm:dev-rec-save", json!([TRANSFER, "x"]), json!({"ok": true, "name": "x.mp4"})),
        ("ccm:devfs-list", json!(["a", {"kind": "sdcard"}, "/sdcard"]), json!({"ok": true, "path": "/sdcard", "entries": [{"name": "a", "kind": "dir", "size": null, "modified": "2024-01-02 10:11"}, {"name": "l", "kind": "link", "size": 4, "modified": null, "target": "/x"}], "skipped": 1})),
        ("ccm:devfs-pull", json!(["a", {"transfer": TRANSFER}]), json!({"ok": true, "local": "/d/a", "name": "a", "inDir": "/d"})),
        ("ccm:devfs-push", json!(["a", {"transfer": TRANSFER}]), json!({"ok": true, "pushed": ["a"], "skipped": []})),
        ("ccm:perf-measure", json!(["a", "com.ex", "Pixel"]), json!({"ok": true, "sample": sample, "samples": [sample]})),
        ("ccm:perf-cold", json!(["a", "com.ex", "Pixel"]), json!({"ok": true, "sample": cold, "samples": [cold, sample]})),
        ("ccm:perf-history", json!(["com.ex"]), json!({"ok": true, "pkg": "com.ex", "samples": [sample]})),
        ("ccm:appdata-list", json!(["a", "com.ex"]), json!({"ok": true, "pkg": "com.ex", "databases": [{"name": "a.db", "size": 100, "wal": true}], "prefs": [{"name": "p.xml", "size": null}], "skipped": 0})),
        ("ccm:appdata-db-open", json!(["a", "com.ex", "a.db"]), json!({"ok": true, "handle": TRANSFER, "name": "a.db", "size": 100, "tables": [{"name": "t", "type": "table", "sql": "create", "rows": 3}, {"name": "v", "type": "view", "sql": "", "rows": null}], "wal": "applied", "walFrames": 2})),
        ("ccm:appdata-db-rows", json!([TRANSFER, "t", 0]), rows.clone()),
        ("ccm:appdata-db-query", json!([TRANSFER, "select 1"]), rows),
        ("ccm:appdata-export", json!(["a", "com.ex"]), json!({"ok": true, "local": "/d/com.ex-appdata-20261221-101112.tar", "name": "com.ex-appdata-20261221-101112.tar", "inDir": "/d", "files": 3, "bytes": 1024, "skipped": 0})),
        ("ccm:appdata-import", json!(["a", "com.ex", "Pixel"]), json!({"ok": true, "pkg": "com.ex", "files": 3, "bytes": 1024})),
        ("ccm:appdata-prefs-read", json!(["a", "com.ex", "p.xml"]), json!({"ok": true, "name": "p.xml", "entries": [{"key": "k", "type": "string", "value": "v"}, {"key": "s", "type": "set", "value": ["a", "b"]}], "hasOriginal": true})),
        ("ccm:dev-pkg-version", json!(["a", "com.ex"]), json!({"ok": true, "installed": false})),
        ("ccm:dev-install", json!(["a", "/a.xapk"]), json!({"ok": true, "skipped": ["maps"]})),
        ("ccm:dev-bundle-info", json!(["/a.xapk"]), json!({"ok": true, "pkg": "com.ex", "versionName": "1", "fileSize": 10.0, "obb": true, "skipped": ["maps"]})),
        ("ccm:dev-bundle-info", json!(["/a.xapk"]), json!({"ok": false, "error": "asset-pack"})),
        ("ccm:dev-built-apk", json!(["/p", ":app", "debug"]), json!({"ok": true, "apk": "/p/app.apk", "appId": null})),
        ("ccm:apk-analyze", json!([{"path": "/p/app.apk", "root": null}]), json!({"ok": true, "report": report(), "previous": null, "diff": null})),
        ("ccm:apk-analyze", json!([{"path": "/p/app.apk", "root": "/p"}]), json!({"ok": true, "report": report(), "previous": diff()["before"], "diff": diff()})),
        ("ccm:apk-compare", json!([{"path": "/p/a.apk", "other": "/p/b.apk"}]), json!({"ok": true, "other": report(), "diff": diff()})),
        ("ccm:capture-get", json!([]), json!({"config": {"dir": "/c", "asFile": true, "keepDays": 7, "maxGb": 2}, "active": "/c", "problem": null})),
        ("ccm:capture-shot", json!([{"png": "x", "device": "d", "frame": 2}]), json!({"ok": true, "path": "/c/a.png"})),
        ("ccm:phone-state", json!([]), phone.clone()),
        ("ccm:phone-set", json!([{"enabled": true}]), json!({"ok": true, "state": phone})),
        ("ccm:phone-test", json!([]), json!({"ok": true})),
    ]
}

#[test]
fn typed_handlers_match_the_old_ones_without_adb() {
    let outs = run_pairs(&missing_adb(), false, ui_api::devices::register);
    assert_same(&outs);
    record(&outs);
}

#[test]
fn typed_handlers_match_the_old_ones_with_a_fake_adb() {
    let outs = run_pairs(&fake_adb(), true, ui_api::devices::register);
    assert_same(&outs);
    record(&outs);
}

#[test]
fn fixtures_roundtrip_through_the_typed_structs() {
    let checked = check_fixtures(&table(), &inline());
    assert!(checked >= 65, "only {checked} fixtures");
}

#[test]
fn every_devices_channel_has_a_typed_row() {
    assert_rows(ui_api::devices::channels(), &table(), 74);
}
