#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod rd;

use common::same;
use host_core::facade::config_from;
use host_core::ipc::CallerPage;
use host_core::testing::{lock, FakeUi, FakeWorkspace};
use host_core::{HostCore, ShellKind};
use rd::{check_fixtures, Row};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use ui_api::chat::*;
use ui_api::disk_host::*;
use ui_api::git::fwd::NoArgs;
use ui_api::remote::*;
use ui_api::shell_files::*;
use ui_api::wire::StrArg;

fn table() -> Vec<Row> {
    vec![
        row!("ccm:preview-url", PreviewUrlReq, Option<PreviewTarget>),
        row!("ccm:open-path", StrArg, String),
        row!("ccm:reveal", StrArg, bool),
        row!("ccm:pick-file", PickFileReq, Option<String>),
        row!("ccm:pick-files", NoArgs, Vec<String>),
        row!("ccm:logs", LogsReq, Option<LogsOutcome>),
        row!("ccm:bug-report-preview", NoArgs, BugReportPreview),
        row!("ccm:bug-report-save", BugReportSaveReq, BugReportSaved),
        row!("ccm:grant-folder", NoArgs, Option<String>),
        row!("ccm:request-access", StrArg, bool),
        row!("ccm:forget-grants", NoArgs, bool),
        row!("ccm:full-access", FullAccessReq, bool),
        row!("ccm:list-files", StrArg, Option<PreviewFileList>),
        row!("ccm:watch", StrArg, bool),
        row!("ccm:unwatch", StrArg, bool),
        row!("ccm:changes-watch", StrArg, bool),
        row!("ccm:changes-unwatch", StrArg, bool),
        row!("ccm:project-root", ProjectRootReq, Option<ProjectRootFacts>),
        row!("ccm:chat", ChatReq, ChatReply),
        row!("ccm:remote-status", NoArgs, RemoteStatus),
        row!("ccm:remote-enable", RemoteEnableReq, RemoteStatus),
        row!("ccm:remote-pair-start", RemotePairReq, Option<RemotePairStart>),
        row!("ccm:remote-pair-cancel", NoArgs, bool),
        row!("ccm:remote-revoke", RemoteTargetReq, bool),
        row!("ccm:remote-revoke-undo", RemoteTargetReq, bool),
        row!("ccm:remote-revoke-all", NoArgs, bool),
        row!("ccm:remote-check", RemoteTargetReq, Option<RemoteCheck>),
        row!("ccm:remote-device-rename", RemoteRenameReq, bool),
        row!("ccm:remote-device-role", RemoteRoleReq, bool),
        row!("ccm:remote-publish", RemoteSummaryReq, bool),
        row!("ccm:remote-keep-awake", RemoteKeepAwakeReq, RemoteStatus),
        row!("ccm:remote-relay-status", NoArgs, RemoteRelayStatus),
        row!("ccm:remote-relay-token", RemoteTokenReq, RemoteRelayOutcome),
        row!("ccm:remote-relay-deploy", RemoteAccountReq, RemoteRelayOutcome),
        row!("ccm:remote-relay-remove", RemoteRelayRemoveReq, RemoteRelayOutcome),
        row!("ccm:remote-relay-quick", RemoteAccountReq, RemoteRelayOutcome),
        row!("ccm:remote-relay-cancel", NoArgs, RemoteOutcome),
        row!("ccm:remote-relay-clipboard", NoArgs, RemoteRelayOutcome),
        row!("ccm:remote-push-status", NoArgs, RemotePushStatus),
        row!("ccm:remote-push-setup", RemotePushSetupReq, RemoteOutcome),
        row!("ccm:remote-push-test", RemotePushTestReq, RemoteOutcome),
        row!("ccm:remote-push-remove", NoArgs, RemoteOutcome),
        row!("ccm:remote-push-device", RemotePushDeviceReq, RemoteOutcome),
        row!("ccm:remote-push-clash", RemotePushClashReq, RemoteOutcome),
        row!("ccm:remote-guard", RemoteGuardReq, RemoteGuardOutcome),
        row!("ccm:remote-guest", RemoteGuestReq, RemoteGuestOutcome),
        row!("ccm:remote-install", RemoteInstallReq, RemoteInstall),
        row!("ccm:remote-send-pane", RemoteTargetReq, RemoteOutcome),
        row!("ccm:remote-offer-apk", RemoteTargetReq, RemoteOutcome),
        row!("ccm:remote-clip-send", NoArgs, RemoteOutcome),
        row!("ccm:diskmap-volumes", NoArgs, Vec<DiskVolume>),
        row!("ccm:diskmap-status", NoArgs, DiskMapStatus),
        row!("ccm:diskmap-scan", DiskMapScanReq, DiskStarted),
        row!("ccm:diskmap-pause", NoArgs, bool),
        row!("ccm:diskmap-resume", NoArgs, bool),
        row!("ccm:diskmap-cancel", NoArgs, bool),
        row!("ccm:diskmap-children", DiskMapChildrenReq, Option<DiskChildren>),
        row!("ccm:diskmap-search", DiskMapSearchReq, DiskSearch),
        row!("ccm:diskmap-delete", DiskMapDeleteReq, DiskDeleteOutcome),
        row!("ccm:diskmap-reveal", StrArg, ()),
        row!("ccm:diskmap-history", DiskMapHistoryReq, Vec<DiskHistoryEntry>),
        row!("ccm:diskmap-fastscan", DiskMapFastScanReq, DiskStarted),
        row!("ccm:diskmap-sizes", DiskMapSizesReq, Option<DiskSizes>),
        row!("ccm:diskmap-dupes", DiskMapDupesReq, DiskStarted),
        row!("ccm:diskmap-dupes-cancel", NoArgs, bool),
        row!("ccm:diskmap-snap-list", NoArgs, Vec<DiskSnapMeta>),
        row!("ccm:diskmap-snap-compare", DiskMapSnapCompareReq, Option<DiskSnapCompare>),
        row!("ccm:diskmap-schedule-get", NoArgs, DiskSchedule),
        row!("ccm:diskmap-schedule-set", DiskMapScheduleSetReq, DiskSchedule),
        row!("ccm:diskmove-list", NoArgs, Vec<DiskMoveCandidate>),
        row!("ccm:diskmove-pick", NoArgs, Option<DiskMoveCandidate>),
        row!("ccm:diskmove-from-clean", DiskMoveFromCleanReq, Option<DiskMoveCandidate>),
        row!("ccm:diskmove-volumes", DiskMoveVolumesReq, Vec<DiskMoveVolume>),
        row!("ccm:diskmove-plan", DiskMovePlanReq, DiskMovePlanOutcome),
        row!("ccm:diskmove-run", DiskMoveRunReq, DiskMoveOutcome),
        row!("ccm:diskmove-back", DiskMoveBackReq, DiskMoveOutcome),
        row!("ccm:diskmove-cancel", NoArgs, bool),
        row!("ccm:diskmove-state", NoArgs, DiskMoveState),
        row!("ccm:diskmove-recover", DiskMoveRecoverReq, DiskMoveOutcome),
        row!("ccm:diskclean-categories", NoArgs, Vec<DiskCleanCategory>),
        row!("ccm:diskclean-scan", DiskCleanScanReq, DiskCleanScan),
        row!("ccm:diskclean-cancel", NoArgs, bool),
        row!("ccm:diskclean-delete", DiskCleanDeleteReq, DiskDeleteOutcome),
        row!("ccm:diskclean-empty-bin", NoArgs, DiskCleanCommandOutcome),
        row!("ccm:diskclean-command", DiskCleanCommandReq, DiskCleanCommandOutcome),
        row!("ccm:organize-state", NoArgs, OrganizeState),
        row!("ccm:organize-settings", OrganizeSettingsReq, OrganizeState),
        row!("ccm:organize-add-source", OrganizeSourceReq, OrganizeAddSource),
        row!("ccm:organize-remove-source", OrganizeSourceReq, OrganizeState),
        row!("ccm:organize-plan", OrganizePlanReq, OrganizePlan),
        row!("ccm:organize-run", OrganizeRunReq, OrganizeRunOutcome),
        row!("ccm:organize-undo", OrganizeUndoReq, OrganizeUndoOutcome),
        row!("ccm:organize-junk", NoArgs, OrganizeJunk),
        row!("ccm:diskapps-list", NoArgs, DiskAppsList),
        row!("ccm:diskapps-uninstall", DiskAppsIdReq, DiskAppsOutcome),
        row!("ccm:diskapps-leftovers", DiskAppsIdReq, Option<DiskAppLeftovers>),
        row!("ccm:diskapps-delete", DiskAppsDeleteReq, DiskDeleteOutcome),
        row!("ccm:diskapps-settings", NoArgs, bool),
        row!("ccm:diskram-snapshot", NoArgs, DiskRamSnapshot),
        row!("ccm:diskram-kill", DiskRamKillReq, DiskRamKill),
        row!("ccm:sys-sample", NoArgs, SysSample),
    ]
}

fn device() -> Value {
    json!({
        "deviceId": "d1", "name": "Pixel", "originalName": "Pixel 8", "alias": "Pixel", "platform": "android", "pairedAt": 1700000000, "lastSeen": 1700000100,
        "state": "connected", "push": "fcm", "pushOn": true, "pushContent": true, "pushContentPhone": true, "pushContentBlocked": false, "pushContentReady": false, "role": "full", "appVersion": "1.2.3", "appBuild": "45", "model": "Pixel 8", "os": "Android 15",
        "pairedVia": "usb", "adbSerialHash": "abcd", "via": "lan", "revoking": true
    })
}

fn status(ctx: bool) -> Value {
    let mut v = json!({
        "enabled": true, "listening": true, "running": true, "addresses": ["192.168.1.5"], "port": 4560, "relay": "online", "relayDetail": "online",
        "relayUrl": "https://r.example.workers.dev", "relayRegistered": true, "keepAwake": false, "machine": "m1", "name": "Mac",
        "pairing": {"exp": 1700000300, "relay": true}, "pairEnded": null, "devices": [device()], "error": null
    });
    if ctx {
        v["guardRev"] = json!(3);
        v["guestRev"] = json!(2);
        v["installFetched"] = json!({"ip": "192.168.1.9", "at": 1700000050});
    }
    v
}

fn idle_status() -> Value {
    json!({
        "enabled": false, "listening": false, "running": false, "addresses": [], "port": 4560, "relay": "off", "relayDetail": "off", "relayUrl": "", "relayRegistered": false,
        "keepAwake": false, "machine": "m1", "name": "Mac", "pairing": null, "pairEnded": "expired", "devices": [], "error": "lan"
    })
}

fn guard_state() -> Value {
    json!({
        "blocked": [
            {"key": "1.2.3.0/24", "source": "manual", "why": "manual", "count": 0, "at": 1700000000, "until": null, "level": 0},
            {"key": "5.6.7.8", "source": "lan", "why": "pair", "count": 3, "at": 1700000000, "until": 1700003600, "level": 1}
        ],
        "trusted": ["10.0.0.0/8"], "log": [{"at": 1700000000, "ip": "5.6.7.8", "result": "denied"}], "rev": 4
    })
}

fn guest_link() -> Value {
    json!({"id": "g_abc", "panes": ["p1", "p2"], "exp": 1700003600, "created": 1700000000, "used": false, "live": true})
}

fn apk() -> Value {
    json!({"path": "/x/orrery.apk", "name": "orrery.apk", "size": 1234567})
}

fn entry() -> Value {
    json!({"path": "/p/a.png", "name": "a.png", "size": 2048, "dir": false, "mtime": 1700000000000u64, "cloud": true, "kind": "image"})
}

fn deleted() -> Value {
    json!({"done": [{"path": "/p/a", "size": 10}], "failed": [{"path": "/p/b", "reason": "locked:node"}], "freed": 10, "permanent": false, "cancelled": true})
}

fn snap_row() -> Value {
    json!({"path": "/p/a", "name": "a", "before": 10, "after": 30, "delta": 20, "state": "changed"})
}

fn organize_state() -> Value {
    json!({
        "settings": {"sources": ["/h/Downloads"], "source": "/h/Downloads", "mode": "type", "kinds": ["image", "doc"], "rules": [{"kind": "ext", "value": "png", "folder": "Pics"}], "auto": false},
        "sources": [{"path": "/h/Downloads", "label": "Downloads", "ok": true}, {"path": "/h/Gone", "label": "Gone", "ok": false, "reason": "missing"}],
        "runs": [{"id": "r1", "at": 1700000000000u64, "source": "/h/Downloads", "mode": "type", "auto": true, "moved": 3, "bytes": 3000, "undone": true, "undoneAt": 1700000100000u64, "restored": 3, "conflicts": 0}],
        "watching": ["/h/Downloads"], "stableMs": 30000
    })
}

fn app() -> Value {
    json!({
        "id": "com.x.app", "name": "X", "publisher": "Xco", "version": "1.0", "installedAt": 1700000000000u64, "size": 5000, "sizeFrom": "index", "location": "/Applications/X.app",
        "source": "mac", "scope": "machine", "arch": "arm64", "bundleId": "com.x.app", "lastUsed": null, "uninstall": null, "blocked": null
    })
}

fn inline() -> Vec<(&'static str, Value, Value)> {
    vec![
        ("ccm:preview-url", json!(["/p/a.html"]), json!({"url": "http://127.0.0.1:1/t/a.html", "root": "/p", "token": "tok", "origin": "http://127.0.0.1:1"})),
        ("ccm:preview-url", json!(["/nope"]), Value::Null),
        ("ccm:preview-url", json!(["/p/sub/a.html", "/p"]), Value::Null),
        ("ccm:open-path", json!(["/p/a.png"]), json!("ok")),
        ("ccm:reveal", json!(["/p"]), json!(false)),
        ("ccm:pick-file", json!(["html", "/p"]), json!("/p/a.html")),
        ("ccm:pick-file", json!([null, null]), Value::Null),
        ("ccm:pick-files", json!([]), json!(["/a", "/b"])),
        ("ccm:logs", json!(["save", "page"]), json!({"ok": true, "path": "/x/log.txt"})),
        ("ccm:logs", json!(["copy", null]), json!({"ok": true})),
        ("ccm:logs", json!(["bogus", null]), Value::Null),
        ("ccm:bug-report-preview", json!([]), json!({"ok": true, "items": [{"name": "report.txt", "bytes": 120, "kind": "report"}], "limit": 52428800})),
        ("ccm:bug-report-save", json!([{"page": "x", "errors": "e", "dumps": true}]), json!({"ok": true, "path": "/x/b.zip", "bytes": 900, "files": 4, "cut": ["pty.log"], "skipped": ["big.dmp"]})),
        ("ccm:bug-report-save", json!([{}]), json!({"ok": false, "code": "cancel"})),
        ("ccm:grant-folder", json!([]), json!("/p")),
        ("ccm:request-access", json!(["/p"]), json!(true)),
        ("ccm:forget-grants", json!([]), json!(true)),
        ("ccm:full-access", json!(["first"]), json!(false)),
        ("ccm:list-files", json!(["/p"]), json!({"root": "/p", "files": ["a", "b/c"], "truncated": false, "source": "git"})),
        ("ccm:list-files", json!(["/nope"]), Value::Null),
        ("ccm:watch", json!(["/p"]), json!(true)),
        ("ccm:unwatch", json!(["/p"]), json!(true)),
        ("ccm:changes-watch", json!(["/p"]), json!(true)),
        ("ccm:changes-unwatch", json!(["/p"]), json!(true)),
        ("ccm:project-root", json!(["/p", true]), json!({"root": "/p", "repo": true, "common": "/p/.git"})),
        ("ccm:project-root", json!(["/p", null]), json!({"root": "/p", "repo": false})),
        ("ccm:chat", json!([{"op": "export", "key": "k", "agent": "claude", "session": "s", "cwd": "/p", "form": "full", "dest": "save", "limit": 50, "turn": 3}]), json!({"ok": true, "saved": true, "path": "/x.md", "cut": false})),
        ("ccm:chat", json!([{"op": "export", "key": "k", "agent": "claude", "session": "s"}]), json!({"ok": true, "text": "# t", "cut": false, "name": "s.md", "label": "Claude", "project": "p"})),
        ("ccm:chat", json!([{"op": "commits", "root": "/p", "commits": [{"hash": "abc1234", "time": 1700000000}]}]), json!({"ok": true, "commits": {"abc1234": {"chips": [], "more": 0}}})),
        ("ccm:chat", json!([{"op": "poll"}]), json!({"ok": false, "code": "invalid"})),
        ("ccm:remote-status", json!([]), status(true)),
        ("ccm:remote-status", json!([]), idle_status()),
        ("ccm:remote-enable", json!([true]), status(true)),
        ("ccm:remote-pair-start", json!([{"via": "usb", "adbSerialHash": "ab12", "extraLan": ["127.0.0.1"]}]), json!({"qr": "data:image/svg+xml;base64,AA", "exp": 1700000300, "relay": true, "lan": 2, "via": "usb"})),
        ("ccm:remote-pair-start", json!([{}]), Value::Null),
        ("ccm:remote-pair-cancel", json!([]), json!(true)),
        ("ccm:remote-revoke", json!([{"id": "d1", "grace": 10}]), json!(true)),
        ("ccm:remote-revoke-undo", json!(["d1"]), json!(true)),
        ("ccm:remote-revoke-all", json!([]), json!(true)),
        ("ccm:remote-check", json!([{"deviceId": "d1"}]), json!({"lan": {"ok": true, "ms": 12}, "relay": {"state": "online", "ms": 80}, "push": {"ok": false, "error": "rate"}})),
        ("ccm:remote-check", json!(["d1"]), json!({"lan": {"ok": false}, "relay": {"state": "off"}, "push": {"ok": true}})),
        ("ccm:remote-check", json!([null]), Value::Null),
        ("ccm:remote-device-rename", json!([{"deviceId": "d1", "name": "Mine"}]), json!(true)),
        ("ccm:remote-device-role", json!([{"deviceId": "d1", "role": "view"}]), json!(true)),
        ("ccm:remote-publish", json!([{"panes": []}]), json!(true)),
        ("ccm:remote-keep-awake", json!([true]), status(false)),
        ("ccm:remote-relay-status", json!([]), json!({"state": "ready", "updateAvailable": false, "hasToken": true, "url": "https://r.x.workers.dev", "via": "token", "account": "Acme", "error": "offline", "warning": "subdomain"})),
        ("ccm:remote-relay-status", json!([]), json!({"state": "none", "updateAvailable": false, "hasToken": false})),
        ("ccm:remote-relay-token", json!(["tok"]), json!({"ok": true, "accounts": [{"id": "a1", "name": "Acme"}]})),
        ("ccm:remote-relay-token", json!([5]), json!({"ok": false, "error": "token_invalid"})),
        ("ccm:remote-relay-deploy", json!(["a1"]), json!({"ok": true, "url": "https://r.x.workers.dev", "warning": "subdomain"})),
        ("ccm:remote-relay-deploy", json!([null]), json!({"ok": false, "error": "pick_account", "accounts": [{"id": "a1", "name": "A"}, {"id": "a2", "name": "B"}]})),
        ("ccm:remote-relay-remove", json!([{"deleteWorker": true}]), json!({"ok": true, "workerDeleted": true})),
        ("ccm:remote-relay-quick", json!(["a1"]), json!({"ok": false, "error": "subdomain_missing", "link": "https://dash.cloudflare.com/a1/workers/onboarding"})),
        ("ccm:remote-relay-cancel", json!([]), json!({"ok": false})),
        ("ccm:remote-relay-clipboard", json!([]), json!({"ok": false, "error": "none"})),
        ("ccm:remote-push-status", json!([]), json!({"configured": true, "tokens": 2, "projectId": "proj", "error": "fcm"})),
        ("ccm:remote-push-status", json!([]), json!({"configured": false, "tokens": 0})),
        ("ccm:remote-push-setup", json!([{"googleServices": "{}", "serviceAccount": "{}"}]), json!({"ok": true, "projectId": "proj"})),
        ("ccm:remote-push-setup", json!([{}]), json!({"ok": false, "error": "bad_json"})),
        ("ccm:remote-push-test", json!([{"deviceId": "d1"}]), json!({"ok": true, "sent": 1})),
        ("ccm:remote-push-remove", json!([]), json!({"ok": true})),
        ("ccm:remote-push-device", json!([{"deviceId": "d1", "on": false}]), json!({"ok": true, "on": false})),
        ("ccm:remote-push-device", json!([{"deviceId": "d1", "content": true}]), json!({"ok": true, "content": true})),
        ("ccm:remote-push-clash", json!([{"file": "a.rs", "projects": ["p1", "p2"], "terminalId": "t1"}]), json!({"ok": true, "sent": 1})),
        ("ccm:remote-guard", json!([{"op": "block", "cidr": "1.2.3.0/24", "ttl": 3600}]), json!({"ok": true, "state": guard_state()})),
        ("ccm:remote-guard", json!([{"op": "bogus"}]), json!({"ok": false, "error": "invalid", "state": guard_state()})),
        ("ccm:remote-guard", json!([{"op": "get"}]), json!({"ok": false, "error": "off"})),
        ("ccm:remote-guest", json!([{"op": "create", "panes": ["p1"], "ttl": 3600}]), json!({"ok": true, "links": [guest_link()], "id": "g_abc", "url": "https://r/app/g#code", "exp": 1700003600})),
        ("ccm:remote-guest", json!([{"op": "revoke", "id": "g_abc"}]), json!({"ok": false, "error": "invalid", "links": []})),
        ("ccm:remote-install", json!([{"op": "get"}]), json!({"ok": true, "apk": apk(), "source": "bundled", "version": "1.2.3", "missing": false, "suggested": apk(), "url": "", "running": true, "fetching": false})),
        ("ccm:remote-install", json!([{"op": "start"}]), json!({"ok": true, "path": "/i/tok.apk", "page": "/i/tok", "exp": 1700000300, "port": 4560, "addresses": ["192.168.1.5"]})),
        ("ccm:remote-install", json!([{"op": "arm"}]), json!({"ok": true, "armed": true})),
        ("ccm:remote-install", json!([{"op": "save"}]), json!({"ok": false, "error": "cancel"})),
        ("ccm:remote-send-pane", json!(["pane-1"]), json!({"ok": true, "sent": 1})),
        ("ccm:remote-offer-apk", json!([{"sessionId": "s1"}]), json!({"ok": false, "error": "off"})),
        ("ccm:remote-clip-send", json!([]), json!({"ok": true, "sent": 1})),
        ("ccm:diskmap-volumes", json!([]), json!([{"mount": "/", "label": "Mac", "fs": "apfs", "kind": "ssd", "network": false, "total": 1000000, "free": 500000}])),
        ("ccm:diskmap-status", json!([]), json!({"scanning": false, "paused": false, "indexed": true, "roots": ["/"], "scannedAt": 1700000000000u64, "entries": 12345})),
        ("ccm:diskmap-status", json!([]), json!({"scanning": false, "paused": false, "indexed": false, "roots": []})),
        ("ccm:diskmap-scan", json!([{"roots": ["/"], "level": "balanced", "excludes": ["/proc"]}]), json!({"started": true})),
        ("ccm:diskmap-pause", json!([]), json!(true)),
        ("ccm:diskmap-resume", json!([]), json!(false)),
        ("ccm:diskmap-cancel", json!([]), json!(true)),
        ("ccm:diskmap-children", json!([{"path": "/p", "sort": "size", "limit": 100}]), json!({"path": "/p", "size": 100, "total": 3, "items": [entry()]})),
        ("ccm:diskmap-children", json!([{}]), Value::Null),
        ("ccm:diskmap-search", json!([{"query": "png", "minSize": 10, "kind": "image", "only": "file", "under": "/p", "sort": "size", "limit": 50}]), json!({"total": 1, "ms": 4, "items": [entry()]})),
        ("ccm:diskmap-delete", json!([{"paths": ["/p/a"], "permanent": false}]), deleted()),
        ("ccm:diskmap-reveal", json!(["/p/a"]), Value::Null),
        ("ccm:diskmap-history", json!([{"limit": 10}]), json!([{"at": 1700000000000u64, "action": "trash", "count": 1, "freed": 10, "paths": ["/p/a"], "failed": 0}])),
        ("ccm:diskmap-fastscan", json!([{"drive": "C"}]), json!({"started": false, "error": "unsupported"})),
        ("ccm:diskmap-sizes", json!([{"paths": ["/p/a", "/p/b"]}]), json!({"version": "v1", "sizes": {"/p/a": 10, "/p/b": null}})),
        ("ccm:diskmap-dupes", json!([{"under": ["/p"], "minSize": 2048, "excludes": [], "level": "light"}]), json!({"started": true})),
        ("ccm:diskmap-dupes-cancel", json!([]), json!(true)),
        ("ccm:diskmap-snap-list", json!([]), json!([{"id": "20240101-1", "at": 1700000000000u64, "bytes": 4096, "roots": ["/"]}])),
        ("ccm:diskmap-snap-compare", json!([{"id": "20240101-1", "path": "/p"}]), json!({"base": {"id": "20240101-1", "at": 1700000000000u64, "bytes": 4096, "roots": ["/"]}, "path": "/p", "covered": true, "rows": [snap_row()], "top": [snap_row()]})),
        ("ccm:diskmap-snap-compare", json!([{}]), Value::Null),
        ("ccm:diskmap-schedule-get", json!([]), json!({"freq": "daily", "telegram": true, "last": {"at": 1700000000000u64, "ok": true}, "running": false, "paused": false})),
        ("ccm:diskmap-schedule-set", json!([{"freq": "weekly", "telegram": false}]), json!({"freq": "weekly", "telegram": false, "last": null, "running": true, "paused": true})),
        ("ccm:diskmove-list", json!([]), json!([{"id": "gradle", "path": "/h/.gradle", "kind": "gradle", "size": 9000}, {"id": "docker", "path": "/d", "kind": "docker", "guide": true}, {"id": "sdk", "path": "/s", "kind": "sdk", "block": "running"}])),
        ("ccm:diskmove-pick", json!([]), Value::Null),
        ("ccm:diskmove-from-clean", json!([{"path": "/p/a", "open": true}]), json!({"id": "clean-1", "path": "/p/a", "kind": "clean"})),
        ("ccm:diskmove-volumes", json!([{"candidate": "gradle"}]), json!([{"mount": "/Volumes/X", "label": "X", "free": 10, "total": 20, "ok": false, "reason": "space"}, {"mount": "/Volumes/Y", "label": "Y", "free": 100, "total": 200, "ok": true}])),
        ("ccm:diskmove-plan", json!([{"candidate": "gradle", "volume": "/Volumes/Y"}]), json!({"plan": {"id": "pl1", "candidate": "gradle", "source": "/h/.gradle", "target": "/Volumes/Y/Orrery/.gradle", "bytes": 9000, "files": 12, "volume": "/Volumes/Y", "need": 9900, "free": 100000}})),
        ("ccm:diskmove-plan", json!([{}]), json!({"error": "locked", "holder": "java"})),
        ("ccm:diskmove-run", json!([{"plan": "pl1"}]), json!({"ok": true, "leftover": "/h/.gradle.old"})),
        ("ccm:diskmove-run", json!([{"plan": "pl1"}]), json!({"ok": false, "error": "io", "rolledBack": true, "cancelled": true})),
        ("ccm:diskmove-back", json!([{"move": "m1"}]), json!({"ok": false, "error": "locked", "holder": "java"})),
        ("ccm:diskmove-cancel", json!([]), json!(false)),
        ("ccm:diskmove-state", json!([]), json!({"moves": [{"id": "m1", "source": "/a", "target": "/b", "at": 1700000000000u64, "bytes": 10, "files": 2, "state": "moved", "leftover": "/a.old"}], "pending": [{"id": "m2", "kind": "move", "source": "/c", "target": "/d", "stage": "copying"}], "running": null})),
        ("ccm:diskmove-state", json!([]), json!({"moves": [], "pending": [], "running": "m3"})),
        ("ccm:diskmove-recover", json!([{"pending": "m2", "action": "restore"}]), json!({"ok": true, "rolledBack": true})),
        ("ccm:diskclean-categories", json!([]), json!([{"id": "node_modules", "group": "dev", "preselect": true, "titleKey": "diskClean.cat.node_modules.title", "hintKey": "diskClean.cat.node_modules.hint"}])),
        ("ccm:diskclean-scan", json!([{"ids": ["node_modules"], "roots": ["/p"], "open": []}]), json!({"items": [{"path": "/p/node_modules", "size": 5000, "group": "dev", "category": "node_modules", "kind": "js", "project": "p", "lastTouched": 1700000000000u64, "restore": "npm i", "locked": "open", "action": "files", "file": true, "files": 12, "detail": "d", "unknown": true, "hold": true, "warn": true}, {"path": "/c", "size": 1, "group": "sys", "category": "cache"}], "notes": {"node_modules": "partial"}})),
        ("ccm:diskclean-scan", json!([{}]), json!({"items": [], "busy": true, "cancelled": true})),
        ("ccm:diskclean-cancel", json!([]), json!(true)),
        ("ccm:diskclean-delete", json!([{"paths": ["/p/node_modules"], "permanent": true, "open": ["/p"], "oneTap": true}]), deleted()),
        ("ccm:diskclean-empty-bin", json!([]), json!({"done": true, "freed": 100})),
        ("ccm:diskclean-command", json!([{"path": "docker:images"}]), json!({"done": false, "freed": 0, "error": "invalid", "cancelled": true})),
        ("ccm:organize-state", json!([]), organize_state()),
        ("ccm:organize-settings", json!([{"mode": "date", "kinds": ["image"], "rules": [], "auto": true, "source": "/h/Downloads"}]), organize_state()),
        ("ccm:organize-add-source", json!(["downloads"]), json!({"state": organize_state(), "reason": "limit"})),
        ("ccm:organize-remove-source", json!(["/h/Gone"]), organize_state()),
        ("ccm:organize-plan", json!([{"source": "/h/Downloads"}]), json!({"id": "ab12", "source": "/h/Downloads", "mode": "type", "items": [{"id": "0", "name": "a.png", "folder": "Images", "target": "/h/Downloads/Images/a.png", "size": 10, "mtime": 1700000000000u64, "kind": "image", "rule": 0}], "skipped": [{"name": "b.part", "reason": "recent"}]})),
        ("ccm:organize-plan", json!([{}]), json!({"id": "ab12", "source": "", "mode": "type", "items": [], "skipped": [], "error": "unknown"})),
        ("ccm:organize-run", json!([{"plan": "ab12", "exclude": ["1"]}]), json!({"run": "r1", "moved": 2, "bytes": 20, "failed": [{"name": "c", "reason": "EBUSY"}]})),
        ("ccm:organize-run", json!([{}]), json!({"run": null, "moved": 0, "bytes": 0, "failed": [], "error": "unknown"})),
        ("ccm:organize-undo", json!([{"run": "r1"}]), json!({"restored": 2, "conflicts": [{"name": "c", "reason": "exists"}], "dirs": 1})),
        ("ccm:organize-junk", json!([]), json!({"indexed": true, "items": [{"path": "/h/e", "name": "e", "kind": "empty", "state": "empty"}, {"path": "/h/l.lnk", "name": "l.lnk", "kind": "shortcut", "state": "broken", "target": "/gone"}], "truncated": true})),
        ("ccm:diskapps-list", json!([]), json!({"apps": [app()], "ms": 120, "ok": true, "storeApps": "none", "removed": []})),
        ("ccm:diskapps-uninstall", json!([{"id": "com.x.app"}]), json!({"ok": true, "mode": "trashed"})),
        ("ccm:diskapps-uninstall", json!([{"id": "nope"}]), json!({"ok": false, "error": "unknown"})),
        ("ccm:diskapps-leftovers", json!([{"id": "com.x.app"}]), json!({"id": "com.x.app", "installed": false, "items": [{"path": "/h/Library/X", "base": "X", "match": "exact", "size": 100, "file": false}, {"path": "/h/Library/y", "base": "y", "match": "loose", "size": null, "file": true}]})),
        ("ccm:diskapps-leftovers", json!([{"id": "nope"}]), Value::Null),
        ("ccm:diskapps-delete", json!([{"id": "com.x.app", "paths": ["/h/Library/X"], "permanent": false}]), deleted()),
        ("ccm:diskapps-settings", json!([]), json!(true)),
        ("ccm:diskram-snapshot", json!([]), json!({"at": 1700000000000u64, "ok": true, "totalMem": 16000000000u64, "freeMem": 4000000000u64, "cpus": 8, "procs": [{"pid": 1, "ppid": null, "start": "t", "name": "x", "ramBytes": 1000, "cpu": 1.5, "tag": "dev", "lock": "system"}, {"pid": 2, "ppid": 1, "start": "t2", "name": "y", "ramBytes": null, "cpu": null, "tag": null, "lock": null}]})),
        ("ccm:diskram-snapshot", json!([]), json!({"at": 0, "ok": false, "totalMem": 0, "freeMem": 0, "cpus": 1, "procs": []})),
        ("ccm:diskram-kill", json!([{"targets": [{"pid": 2, "start": "t2"}]}]), json!({"ok": false, "killed": 0, "error": "locked", "lock": "system"})),
        ("ccm:diskram-kill", json!([{"targets": []}]), json!({"ok": true, "killed": 1})),
        ("ccm:sys-sample", json!([]), json!({"cpu": 12.5, "ram": 60.1, "totalBytes": 16000000000u64, "usedBytes": 9000000000u64, "threads": 8})),
        ("ccm:sys-sample", json!([]), json!({"cpu": null, "ram": null, "totalBytes": 0, "usedBytes": 0, "threads": 1})),
    ]
}

#[test]
fn every_host_channel_has_a_row_and_a_sample() {
    let rows = table();
    let samples = inline();
    let mut missing = Vec::new();
    for c in ui_api::shell_files::channels().into_iter().chain(ui_api::chat::channels()).chain(ui_api::remote::channels()).chain(ui_api::disk_host::channels()) {
        if !rows.iter().any(|r| r.channel == c) {
            missing.push(format!("{c}: row"));
        }
        if !samples.iter().any(|s| s.0 == c) {
            missing.push(format!("{c}: sample"));
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
    assert_eq!(rows.len(), 101);
}

#[test]
fn samples_roundtrip_through_the_typed_structs() {
    let checked = check_fixtures(&table(), &inline());
    assert!(checked >= 130, "only {checked} samples");
}

struct Rig {
    core: Arc<HostCore>,
    dir: PathBuf,
}

fn rig(tag: &str) -> Rig {
    let dir = std::env::temp_dir().join(format!("ui-api-host-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let data = dir.to_string_lossy().into_owned();
    let get = move |k: &str| match k {
        "CCM_DATA_DIR" => Some(data.clone()),
        "CCM_PORT" => Some("0".to_owned()),
        _ => None,
    };
    let cfg = config_from("9.9.9", &[], &get).expect("config");
    let core = HostCore::prepare(cfg).expect("prepare");
    let ui = Arc::new(FakeUi::new().with_main(true));
    core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
    *lock(&ui.pick_answer) = Some(vec![dir.clone()]);
    Rig { core, dir }
}

fn dispatch_typed(core: &HostCore, channel: &str, args: &Value) -> Result<Value, ui_api::UiError> {
    let list = args.as_array().cloned().unwrap_or_default();
    let page = CallerPage::Main;
    if ui_api::shell_files::channels().contains(&channel) {
        ui_api::shell_files::dispatch(core, page, channel, &list)
    } else if ui_api::chat::channels().contains(&channel) {
        ui_api::chat::dispatch(core, page, channel, &list)
    } else if ui_api::remote::channels().contains(&channel) {
        ui_api::remote::dispatch(core, page, channel, &list)
    } else {
        ui_api::disk_host::dispatch(core, page, channel, &list)
    }
}

fn steady_free(v: &mut Value) {
    match v {
        Value::Array(list) => list.iter_mut().for_each(steady_free),
        Value::Object(map) => {
            for (k, x) in map.iter_mut() {
                if k == "free" && x.is_number() {
                    *x = json!(0);
                } else {
                    steady_free(x);
                }
            }
        }
        _ => {}
    }
}

fn same_as_host(r: &Rig, channel: &str, args: Value) {
    let list = args.as_array().cloned().unwrap_or_default();
    let raw = host_core::ipc::dispatch(&r.core, CallerPage::Main, channel, &list);
    let typed = dispatch_typed(&r.core, channel, &args);
    match (raw, typed) {
        (Ok(mut a), Ok(mut b)) => {
            if channel.ends_with("-volumes") {
                steady_free(&mut a);
                steady_free(&mut b);
            }
            let mut diffs = Vec::new();
            same(&a, &b, "$", &mut diffs);
            assert!(diffs.is_empty(), "{channel} {args}: {diffs:?}");
        }
        (Err(_), Err(_)) => {}
        (a, b) => panic!("{channel} {args}: host {a:?} typed {b:?}"),
    }
}

#[test]
fn files_preview_and_chat_match_the_host() {
    let r = rig("files");
    host_core::preview::ipc::install(&r.core);
    let dir = r.dir.to_string_lossy().into_owned();
    for (c, a) in [
        ("ccm:preview-url", json!(["/definitely/not/here"])),
        ("ccm:open-path", json!(["/definitely/not/here"])),
        ("ccm:reveal", json!(["/definitely/not/here"])),
        ("ccm:pick-file", json!(["html", dir.clone()])),
        ("ccm:pick-files", json!([])),
        ("ccm:logs", json!(["bogus", null])),
        ("ccm:logs", json!(["copy", "page text"])),
        ("ccm:bug-report-save", json!([{"page": "x"}])),
        ("ccm:grant-folder", json!([])),
        ("ccm:request-access", json!(["relative"])),
        ("ccm:forget-grants", json!([])),
        ("ccm:full-access", json!([false])),
        ("ccm:list-files", json!(["/definitely/not/here"])),
        ("ccm:watch", json!(["/definitely/not/here"])),
        ("ccm:unwatch", json!(["/definitely/not/here"])),
        ("ccm:changes-watch", json!(["/definitely/not/here"])),
        ("ccm:changes-unwatch", json!(["/definitely/not/here"])),
        ("ccm:project-root", json!(["/definitely/not/here", false])),
        ("ccm:project-root", json!([dir.clone(), true])),
        ("ccm:chat", json!([{"op": "bogus"}])),
        ("ccm:chat", json!([{"op": "commits", "root": "relative", "commits": []}])),
        ("ccm:chat", json!([{"op": "poll", "key": "k", "agent": "claude", "session": "s", "cwd": "/definitely/not/here"}])),
    ] {
        same_as_host(&r, c, a);
    }
    let _ = std::fs::remove_dir_all(&r.dir);
}

#[test]
fn remote_without_a_service_fails_like_the_host() {
    let r = rig("remote");
    for c in ui_api::remote::channels() {
        let typed = dispatch_typed(&r.core, c, &json!([]));
        assert!(typed.is_err(), "{c}");
        assert!(host_core::ipc::dispatch(&r.core, CallerPage::Main, c, &[]).is_err(), "{c}");
    }
    let _ = std::fs::remove_dir_all(&r.dir);
}

#[test]
fn disk_channels_match_the_host() {
    let r = rig("disk");
    host_core::disk::start(&r.core);
    for (c, a) in [
        ("ccm:diskmap-volumes", json!([])),
        ("ccm:diskmap-status", json!([])),
        ("ccm:diskmap-scan", json!([{}])),
        ("ccm:diskmap-pause", json!([])),
        ("ccm:diskmap-resume", json!([])),
        ("ccm:diskmap-cancel", json!([])),
        ("ccm:diskmap-children", json!([{}])),
        ("ccm:diskmap-search", json!([{}])),
        ("ccm:diskmap-history", json!([{"limit": 5}])),
        ("ccm:diskmap-fastscan", json!([{"drive": if cfg!(windows) { "1" } else { "C" }}])),
        ("ccm:diskmap-sizes", json!([{"paths": ["/definitely/not/here"]}])),
        ("ccm:diskmap-dupes", json!([{"under": "bad"}])),
        ("ccm:diskmap-dupes-cancel", json!([])),
        ("ccm:diskmap-snap-list", json!([])),
        ("ccm:diskmap-snap-compare", json!([{}])),
        ("ccm:diskmap-schedule-get", json!([])),
        ("ccm:diskmove-state", json!([])),
        ("ccm:diskmove-cancel", json!([])),
        ("ccm:diskmove-volumes", json!([{"candidate": "nope"}])),
        ("ccm:diskmove-plan", json!([{}])),
        ("ccm:diskmove-run", json!([{}])),
        ("ccm:diskmove-back", json!([{}])),
        ("ccm:diskmove-recover", json!([{}])),
        ("ccm:diskmove-from-clean", json!([{"path": "relative"}])),
        ("ccm:diskclean-categories", json!([])),
        ("ccm:diskclean-scan", json!([{}])),
        ("ccm:diskclean-cancel", json!([])),
        ("ccm:diskclean-delete", json!([{}])),
        ("ccm:diskclean-command", json!([{}])),
        ("ccm:organize-state", json!([])),
        ("ccm:organize-settings", json!([{}])),
        ("ccm:organize-add-source", json!([null])),
        ("ccm:organize-remove-source", json!(["/definitely/not/here"])),
        ("ccm:organize-run", json!([{}])),
        ("ccm:organize-undo", json!([{}])),
        ("ccm:diskapps-uninstall", json!([{"id": "nope"}])),
        ("ccm:diskapps-leftovers", json!([{"id": "nope"}])),
        ("ccm:diskapps-delete", json!([{}])),
        ("ccm:diskram-kill", json!([{}])),
    ] {
        same_as_host(&r, c, a);
    }
    host_core::disk::stop(&r.core);
    let _ = std::fs::remove_dir_all(&r.dir);
}

#[test]
fn unknown_channel_is_not_found() {
    let r = rig("unknown");
    let err = ui_api::disk_host::dispatch(&r.core, CallerPage::Main, "ccm:nope", &[]).unwrap_err();
    assert_eq!(err.code, ui_api::ErrorCode::NotFound);
    let _ = std::fs::remove_dir_all(&r.dir);
}
