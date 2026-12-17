use super::channels::FakeChannels;
use serde_json::{Value, json};

const GB: f64 = 1_073_741_824.0;

pub fn sample() -> FakeChannels {
    let mut f = FakeChannels::default()
        .with("ccm:sys-sample", json!({ "cpu": 23.4, "ram": 61.0, "totalBytes": 34359738368u64, "usedBytes": 20959267635u64, "threads": 1840 }))
        .with("ccm:login-item", json!(false))
        .with("ccm:awake-state", json!({ "mode": "plugged", "active": true }))
        .with("ccm:awake-mode", json!({ "mode": "running", "active": true }));
    for (k, v) in settings().into_iter().chain(tools()).chain(super::fixture_r10::round10()) {
        f = f.with(k, v);
    }
    f
}

fn settings() -> Vec<(&'static str, Value)> {
    vec![
        ("ccm:telegram-state", json!({ "configured": true, "enabled": true, "receiving": false, "owner": { "id": 1, "name": "Demo" }, "lastError": null })),
        ("ccm:phone-state", json!({ "enabled": false, "channel": "telegram", "idleMinutes": 10, "configured": true, "keychain": true, "lastError": null })),
        (
            "ccm:remote-status",
            json!({ "enabled": true, "listening": true, "running": true, "addresses": ["192.168.1.20"], "port": 4437, "relay": "online",
                "devices": [{ "deviceId": "p1", "name": "Pixel 8", "platform": "android", "state": "connected", "role": "full" },
                            { "deviceId": "m2", "name": "Studio Mac", "platform": "macos", "state": "idle", "role": "view" }] }),
        ),
        (
            "ccm:prompts-get",
            json!({ "items": [
            { "id": "a", "title": "Review branch", "body": "Review the diff on {branch} and list risks.", "scope": "all", "updatedAt": 1 },
            { "id": "b", "title": "Write tests", "body": "Add unit tests for the last change in {project}.", "scope": "all", "updatedAt": 2 }] }),
        ),
        (
            "ccm:accounts-list",
            json!({ "claude": { "pick": "auto", "list": [{ "id": "c1", "email": "dev@example.com", "plan": "max", "loggedIn": true }, { "id": "c2", "email": "team@example.com", "plan": "pro", "loggedIn": false }] },
            "codex": { "pick": "auto", "list": [{ "id": "x1", "email": "dev@example.com", "plan": "plus", "loggedIn": true }] } }),
        ),
        ("ccm:gh-accounts", json!({ "ok": true, "accounts": [{ "id": "g1", "login": "demo-dev", "name": "Demo", "isDefault": true }] })),
        ("ccm:deepseek-status", json!({ "installed": true, "version": "0.4.2", "loggedIn": true })),
        ("ccm:capture-get", json!({ "config": { "enabled": false }, "active": false, "problem": null })),
        ("ccm:agentdata-state", json!({ "places": [{ "agent": "claude", "root": "~/.claude", "exists": true }, { "agent": "codex", "root": "~/.codex", "exists": true }] })),
        ("ccm:full-access", json!(false)),
        ("ccm:forget-grants", json!(true)),
        ("ccm:update-state", json!({ "current": "0.120.0", "phase": "idle", "release": null, "checkedAt": 1765800000000u64 })),
    ]
}

fn entry(path: &str, size: f64, dir: bool) -> Value {
    let name = path.rsplit('/').next().unwrap_or(path);
    json!({ "path": path, "name": name, "size": size, "dir": dir, "mtime": 1765800000000u64, "cloud": false })
}

fn tools() -> Vec<(&'static str, Value)> {
    let items = vec![
        entry("/Users/demo/Library", 182.0 * GB, true),
        entry("/Users/demo/work", 96.0 * GB, true),
        entry("/Users/demo/Movies", 41.0 * GB, true),
        entry("/Users/demo/Downloads", 23.5 * GB, true),
        entry("/Users/demo/.gradle", 14.2 * GB, true),
        entry("/Users/demo/Pictures", 9.1 * GB, true),
        entry("/Users/demo/backup.zip", 6.4 * GB, false),
        entry("/Users/demo/Documents", 3.3 * GB, true),
        entry("/Users/demo/demo.mov", 1.2 * GB, false),
    ];
    let total: f64 = items.iter().filter_map(|e| e["size"].as_f64()).sum();
    vec![
        (
            "ccm:diskmap-volumes",
            json!([{ "mount": "/", "label": "Macintosh HD", "fs": "apfs", "kind": "ssd", "network": false, "total": 994.0 * GB, "free": 312.0 * GB },
            { "mount": "/Volumes/Data", "label": "Data", "fs": "exfat", "kind": "usb", "network": false, "total": 1863.0 * GB, "free": 120.0 * GB }]),
        ),
        ("ccm:diskmap-status", json!({ "scanning": false, "paused": false, "indexed": true, "roots": ["/Users/demo"], "entries": 1_284_220 })),
        ("ccm:diskmap-children", json!({ "path": "/Users/demo", "size": total, "total": total, "items": items })),
        (
            "ccm:diskmap-search",
            json!({ "total": 2, "ms": 4, "items": [entry("/Users/demo/backup.zip", 6.4 * GB, false), entry("/Users/demo/work/old-backup.zip", 2.1 * GB, false)] }),
        ),
        (
            "ccm:run-detect",
            json!({ "root": "/Users/demo/work/app", "projects": [{ "kind": "flutter", "dir": "/Users/demo/work/app", "name": "app", "type": "app", "platforms": ["android", "ios"] }], "at": 1 }),
        ),
        ("ccm:run-configs", json!([{ "id": "debug", "name": "app (debug)", "type": "flutter" }, { "id": "profile", "name": "app (profile)", "type": "flutter" }])),
        (
            "ccm:run-devices",
            json!([{ "id": "emulator-5554", "name": "Pixel 8 API 35", "platform": "android", "emulator": true, "state": "ready" }, { "id": "R58M", "name": "Galaxy S23", "platform": "android", "emulator": false, "state": "ready" }]),
        ),
        (
            "ccm:run-history-list",
            json!([{ "id": "h1", "project": "app", "config": "app (debug)", "device": "Pixel 8 API 35", "start": 1, "exitCode": 0, "lines": 1320 }, { "id": "h2", "project": "app", "config": "app (debug)", "device": "Galaxy S23", "start": 2, "exitCode": 1, "lines": 410, "pinned": true }]),
        ),
        (
            "ccm:dev-snapshot",
            json!({ "adb": "35.0.2", "autoConnect": true, "devices": [
            { "id": "emulator-5554", "state": "ready", "transport": "usb", "model": "sdk_gphone64", "name": "Pixel 8 API 35", "online": true },
            { "id": "192.168.1.31:5555", "state": "ready", "transport": "wifi", "model": "SM-S911B", "name": "Galaxy S23", "online": true }] }),
        ),
        (
            "ccm:avd-list",
            json!({ "ok": true, "avds": [{ "name": "Pixel_8_API_35", "displayName": "Pixel 8 API 35", "api": 35, "serial": "emulator-5554" }, { "name": "Tablet_API_34", "displayName": "Tablet API 34", "api": 34, "serial": null }] }),
        ),
    ]
}
