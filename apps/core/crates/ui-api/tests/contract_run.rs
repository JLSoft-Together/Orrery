#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod rd;

use rd::{assert_rows, assert_same, check_fixtures, record, run_pairs, s, sd, sn, Row, Step};
use serde_json::{json, Value};
use ui_api::run::*;

fn flutter_cfg() -> Value {
    json!({"id": "c1", "name": "Demo", "type": "flutter", "cwd": "<BASE>/proj", "entrypoint": "lib/main.dart", "device": "selected", "mode": "debug", "flavor": "", "args": "", "attachArgs": "", "shared": false, "env": {"A": "1"}, "beforeLaunch": []})
}

fn android_cfg() -> Value {
    json!({"id": "c2", "name": "App", "type": "android", "cwd": "<BASE>/droid", "module": ":app", "variant": "debug", "device": "selected", "args": "", "shared": false, "env": {}, "beforeLaunch": ["echo hi"]})
}

fn custom_cfg() -> Value {
    json!({"id": "c3", "name": "Cmd", "type": "custom", "cwd": "<BASE>/proj", "command": "echo hi", "shared": false, "env": {}, "beforeLaunch": []})
}

fn steps() -> Vec<Step> {
    vec![
        s("ccm:run-settings", json!([])),
        s("ccm:run-settings-set", json!([{"layoutAutoCompile": false}])),
        s("ccm:run-settings-set", json!(["x"])),
        s("ccm:run-settings", json!([])),
        s("ccm:run-templates", json!([])),
        s("ccm:run-templates-set", json!([{"flutter": {"mode": "release", "flavor": "dev", "args": "--x"}, "android": {"variant": "release", "args": ""}}])),
        s("ccm:run-templates-set", json!([null])),
        s("ccm:run-project-sdk-set", json!(["<BASE>/proj", "<BASE>/sdk"])),
        s("ccm:run-project-sdk-set", json!(["<BASE>/proj", null])),
        s("ccm:run-project-sdk-set", json!(["/outside", null])),
        s("ccm:run-detect", json!(["<BASE>/proj"])),
        s("ccm:run-detect", json!(["<BASE>/droid"])),
        s("ccm:run-detect", json!(["/outside"])),
        s("ccm:run-env", json!(["<BASE>/proj", "flutter"])),
        sn("ccm:run-env", json!(["<BASE>/droid", "android"])),
        s("ccm:run-env", json!(["<BASE>/proj", "bogus"])),
        s("ccm:run-toolchain", json!(["<BASE>/proj", "flutter"])),
        sn("ccm:run-toolchain", json!(["<BASE>/droid", "android"])),
        s("ccm:run-config-save", json!(["<BASE>/proj", flutter_cfg()])),
        s("ccm:run-config-save", json!(["<BASE>/droid", android_cfg()])),
        s("ccm:run-config-save", json!(["<BASE>/proj", custom_cfg()])),
        s("ccm:run-config-save", json!(["<BASE>/proj", {"id": "bad id"}])),
        s("ccm:run-configs", json!(["<BASE>/proj"])),
        s("ccm:run-configs", json!(["<BASE>/droid"])),
        s("ccm:run-preview", json!(["<BASE>/proj", flutter_cfg(), null])),
        s("ccm:run-preview", json!(["<BASE>/droid", android_cfg(), "emulator-5554"])),
        s("ccm:run-preview", json!(["<BASE>/proj", {"id": "bad id"}, null])),
        s("ccm:run-config-import", json!(["<BASE>/proj"])),
        s("ccm:run-config-auto-import", json!(["<BASE>/proj"])),
        s("ccm:run-config-delete", json!(["<BASE>/proj", "c3"])),
        s("ccm:run-config-delete", json!(["<BASE>/proj", "missing"])),
        s("ccm:run-devices", json!([])),
        s("ccm:run-emulators", json!([])),
        s("ccm:run-launch-emulator", json!(["Pixel_7", "adb"])),
        s("ccm:run-launch-emulator", json!(["bad id", "adb"])),
        s("ccm:run-start", json!([{"root": "<BASE>/proj", "configId": "missing", "deviceId": null}])),
        s("ccm:run-start", json!([{"root": "/outside", "configId": "c1", "deviceId": null}])),
        s("ccm:run-stop", json!(["nope"])),
        s("ccm:run-stop", json!(["bad id"])),
        s("ccm:run-reload", json!(["nope", false])),
        s("ccm:run-pub-get", json!(["<BASE>/proj"])),
        s("ccm:run-pub-get", json!(["/outside"])),
        s("ccm:run-sessions", json!([])),
        s("ccm:run-history-list", json!(["<BASE>/proj"])),
        s("ccm:run-history-read", json!(["<BASE>/proj", "nope", 0, 10])),
        s("ccm:run-history-pin", json!(["<BASE>/proj", "nope", true])),
        s("ccm:run-history-delete", json!(["<BASE>/proj", "nope"])),
        s("ccm:run-hold", json!(["<BASE>/proj", "view", true])),
        s("ccm:run-hold", json!(["<BASE>/proj", "view", false])),
        s("ccm:run-hold", json!(["/outside", "view", true])),
        sd("ccm:run-config-delete", json!(["<BASE>/droid", "c2"])),
    ]
}

fn table() -> Vec<Row> {
    vec![
        row!("ccm:run-hold", RunHoldReq, bool),
        row!("ccm:run-config-auto-import", ui_api::wire::StrArg, Vec<RunConfig>),
        row!("ccm:run-templates", ui_api::git::fwd::NoArgs, RunTemplates),
        row!("ccm:run-templates-set", RunValueReq, Option<RunTemplates>),
        row!("ccm:run-project-sdk-set", RunSdkSetReq, Option<RunSettings>),
        row!("ccm:run-configs", ui_api::wire::StrArg, Vec<RunConfig>),
        row!("ccm:run-config-save", RunConfigSaveReq, Option<RunConfig>),
        row!("ccm:run-config-delete", RunConfigDeleteReq, bool),
        row!("ccm:run-config-import", ui_api::wire::StrArg, Vec<RunConfig>),
        row!("ccm:run-preview", RunPreviewReq, Option<RunCommandPreview>),
        row!("ccm:run-settings", ui_api::git::fwd::NoArgs, RunSettings),
        row!("ccm:run-settings-set", RunValueReq, Option<RunSettings>),
        row!("ccm:run-detect", ui_api::wire::StrArg, Option<RunDetectResult>),
        row!("ccm:run-env", RunKindReq, Option<RunEnv>),
        row!("ccm:run-toolchain", RunKindReq, Option<ToolchainReport>),
        row!("ccm:run-devices", ui_api::git::fwd::NoArgs, Vec<RunDevice>),
        row!("ccm:run-emulators", ui_api::git::fwd::NoArgs, Vec<RunEmulator>),
        row!("ccm:run-launch-emulator", RunLaunchEmulatorReq, RunResult),
        row!("ccm:run-start", RunStartReq, RunResult),
        row!("ccm:run-stop", ui_api::wire::StrArg, RunResult),
        row!("ccm:run-reload", RunReloadReq, RunResult),
        row!("ccm:run-pub-get", ui_api::wire::StrArg, RunResult),
        row!("ccm:run-sessions", ui_api::git::fwd::NoArgs, Vec<RunSession>),
        row!("ccm:run-history-list", ui_api::wire::StrArg, Vec<RunHistoryEntry>),
        row!("ccm:run-history-read", RunHistoryReadReq, Option<RunHistoryPage>),
        row!("ccm:run-history-pin", RunHistoryPinReq, bool),
        row!("ccm:run-history-delete", RunConfigDeleteReq, bool),
    ]
}

fn inline() -> Vec<(&'static str, Value, Value)> {
    let session = json!({"id": "s1", "configId": "c1", "configName": "Demo", "type": "flutter", "cwd": "/p", "deviceId": "emulator-5554", "deviceName": "Pixel", "mode": "debug", "state": "running", "startedAt": 1700000000000.0, "endedAt": null, "appId": "com.ex", "vmServiceUri": "http://127.0.0.1:1/", "devtoolsUri": null, "failure": null, "progress": null, "apk": {"path": "/p/app.apk", "size": 12, "applicationId": "com.ex", "variant": "debug"}});
    let failed = json!({"id": "s2", "configId": "c2", "configName": "App", "type": "android", "cwd": "/p", "deviceId": null, "deviceName": null, "mode": null, "state": "failed", "startedAt": 1, "endedAt": 2, "appId": null, "vmServiceUri": null, "devtoolsUri": null, "failure": {"code": "gradle", "detail": "x"}, "progress": "Building"});
    let entry = json!({"id": "h1", "project": "/p", "target": "flutter", "config": "Demo", "device": null, "start": 1, "end": null, "exitCode": null, "lines": 3, "bytes": 90, "pinned": false, "truncated": false, "interrupted": true});
    let page = json!({"id": "h1", "offset": 0, "total": 2, "lines": [{"stream": "app", "text": "hi", "at": 1}, {"stream": "logcat", "text": "x", "level": "W", "tag": "T", "at": 2}]});
    let flutter_env = json!({"kind": "flutter", "sdk": "/sdk", "source": "setting", "version": "3.24.0", "dart": "3.5.0", "channel": "stable", "fvm": false, "issues": [{"code": "x", "detail": "d"}]});
    let android_env = json!({"kind": "android", "sdk": "/sdk", "adb": "/sdk/adb", "emulator": null, "jdk": "/jdk", "jdkVersion": 17, "gradlew": true, "issues": [], "jdkNote": "JDK 17"});
    let tool = json!({"kind": "android", "checks": [{"name": "jdk", "status": "ok", "summary": "17", "messages": [{"status": "ok", "text": "/jdk"}, {"status": "error", "text": "sdk-missing", "issue": {"code": "sdk-missing"}}]}], "error": null, "at": 5});
    vec![
        ("ccm:run-sessions", json!([]), json!([session, failed])),
        ("ccm:run-history-list", json!(["/p"]), json!([entry])),
        ("ccm:run-history-read", json!(["/p", "h1", 0, 10]), page),
        ("ccm:run-devices", json!([]), json!([{"id": "e", "name": "Pixel", "platform": "android", "emulator": true, "state": "ready", "source": "adb"}])),
        ("ccm:run-emulators", json!([]), json!([{"id": "Pixel_7", "name": "Pixel 7", "source": "flutter"}])),
        ("ccm:run-start", json!([{"root": "/p", "configId": "c1", "deviceId": "e"}]), json!({"ok": true, "sessionId": "s1"})),
        ("ccm:run-stop", json!(["s1"]), json!({"ok": true})),
        ("ccm:run-env", json!(["/p", "flutter"]), flutter_env),
        ("ccm:run-env", json!(["/p", "android"]), android_env),
        ("ccm:run-toolchain", json!(["/p", "android"]), tool),
        ("ccm:run-detect", json!(["/p"]), json!({"root": "/p", "projects": [{"kind": "flutter", "dir": "/p", "name": "d", "type": "app", "entrypoints": ["lib/main.dart"], "platforms": ["android"], "flavors": ["dev"], "needsPubGet": false, "fvm": "3.0.0", "example": "/p/example"}], "at": 1})),
    ]
}

#[test]
fn typed_handlers_match_the_old_ones() {
    let outs = run_pairs(&steps(), false, ui_api::run::register);
    assert_same(&outs);
    record(&outs);
}

#[test]
fn fixtures_roundtrip_through_the_typed_structs() {
    let checked = check_fixtures(&table(), &inline());
    assert!(checked >= 27, "only {checked} fixtures");
}

#[test]
fn every_run_channel_has_a_typed_row() {
    assert_rows(ui_api::run::channels(), &table(), 27);
}
