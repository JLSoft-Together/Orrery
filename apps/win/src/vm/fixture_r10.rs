use serde_json::{Value, json};

pub fn round10() -> Vec<(&'static str, Value)> {
    vec![
        ("ccm:cp-state", json!({ "ok": true, "on": true, "list": [{ "id": "cp2", "at": 5, "label": "after:turn" }] })),
        (
            "ccm:cp-diff",
            json!({ "ok": true, "files": [{ "path": "src/auth/login.rs", "status": "M", "added": 42, "removed": 7 }, { "path": "src/auth/token.rs", "status": "A", "added": 88, "removed": 0 }, { "path": "README.md", "status": "M", "added": 3, "removed": 1 }] }),
        ),
        (
            "ccm:release-build-plan",
            json!({ "ok": true, "root": "/Users/demo/app", "apps": [{ "kind": "flutter", "dir": "/Users/demo/app", "name": "Demo Notes", "version": "2.4.0", "variants": ["release", "noAds"], "green": true, "rows": [
                { "id": "keystore", "status": "ok", "detail": "upload-keystore.jks found" },
                { "id": "googleServices", "status": "ok", "detail": "google-services.json matches applicationId" },
                { "id": "admobTest", "status": "warn", "detail": "1 test ad unit id in debug config" },
                { "id": "version", "status": "ok", "detail": "2.4.0 (240) is newer than store 2.3.2" }] }] }),
        ),
        (
            "ccm:release-board",
            json!({ "ok": true, "apps": [{ "dir": "/Users/demo/app", "lastBuild": { "name": "app-release.apk", "path": "/Users/demo/app/build/app-release.apk", "kind": "apk", "fileSize": 28311552, "versionName": "2.4.0" } }] }),
        ),
        (
            "ccm:diskclean-categories",
            json!([{ "id": "node-modules", "group": "dev", "preselect": true }, { "id": "gradle-cache", "group": "dev", "preselect": true }, { "id": "xcode-derived", "group": "dev", "preselect": false }, { "id": "logs", "group": "system", "preselect": false }]),
        ),
        (
            "ccm:diskram-snapshot",
            json!({ "ok": true, "totalMem": 34359738368u64, "procs": [
                { "pid": 4211, "start": "a", "name": "java (Gradle daemon)", "ramBytes": 3221225472u64, "cpu": 2.1, "tag": "gradle" },
                { "pid": 3120, "start": "b", "name": "qemu-system (Pixel 8)", "ramBytes": 2684354560u64, "cpu": 11.4, "tag": "emulator" },
                { "pid": 2001, "start": "c", "name": "node (vite)", "ramBytes": 734003200u64, "cpu": 0.4 },
                { "pid": 1001, "start": "d", "name": "Orrery", "ramBytes": 402653184u64, "cpu": 1.2, "lock": "self" }] }),
        ),
        (
            "ccm:remote-pair-start",
            json!({ "qr": "ORRERY1:demo-machine:192.168.1.20:4320:relay:ticket-7f3a:mkey-91c2:code-482915", "exp": jiff::Timestamp::now().as_second() + 600, "relay": true, "lan": 4320, "via": "qr" }),
        ),
        ("ccm:dev-qr-start", json!({ "id": "q1", "payload": "WIFI:T:ADB;S:ADB_WIFI_demo;P:482915;;" })),
    ]
}
