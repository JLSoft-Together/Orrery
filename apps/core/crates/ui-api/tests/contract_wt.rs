#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod repo;

use common::same;
use repo::git;
use repo::script::{act, call, fixture_path, pair, record, Step};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use ui_api::args::FromArgs;
use ui_api::wire::ToArgs;
use ui_api::worktree::checkpoint::*;
use ui_api::worktree::overlap::*;
use ui_api::worktree::wt::*;

fn steps() -> Vec<Step> {
    vec![
        call("ccm:wt-compare", |p| json!([{"dir": p.r(), "branch": "feature"}])),
        call("ccm:wt-compare", |p| json!([{"dir": p.r(), "branch": "nope"}])),
        call("ccm:wt-diff", |p| json!([{"dir": p.r(), "a": "main", "b": "feature"}])),
        call("ccm:wt-file-diff", |p| json!([{"dir": p.r(), "a": "main", "b": "feature", "path": "f.txt"}])),
        call("ccm:overlap-files", |p| json!([p.w()])),
        call("ccm:overlap-dryrun", |p| json!([{"dir": p.r(), "a": "main", "b": "feature"}])),
        call("ccm:wt-config", |p| json!([{"dir": p.r()}])),
        act(|p| {
            std::fs::create_dir_all(p.root.join(".orrery")).unwrap();
            p.write(".orrery/worktree.json", r#"{"setup":["echo hi"],"cleanup":["echo bye"],"copy":[".env"]}"#);
        }),
        call("ccm:wt-config", |p| json!([{"dir": p.r()}])),
        call("ccm:wt-approve", |p| json!([{"dir": p.r(), "kind": "setup"}])),
        call("ccm:wt-approve", |p| json!([{"dir": p.r(), "kind": "bogus"}])),
        call("ccm:wt-suggest", |p| json!([{"dir": p.r()}])),
        call("ccm:wt-cleanup", |p| json!([{"dir": p.r(), "branch": "feature", "phase": "check"}])),
        call("ccm:wt-cleanup", |p| json!([{"dir": p.r(), "branch": "feature", "phase": "run"}])),
        call("ccm:wt-cleanup", |p| json!([{"dir": p.r(), "branch": "main", "phase": "run"}])),
        call("ccm:checklist", |p| json!([{"dir": p.r(), "op": "list"}])),
        call("ccm:checklist", |p| json!([{"dir": p.r(), "op": "add", "text": "ship it"}])),
        call("ccm:checklist", |p| json!([{"dir": p.r(), "op": "add", "text": ""}])),
        call("ccm:checklist", |p| json!([{"dir": p.r(), "op": "toggle", "id": "t1", "done": true}])),
        call("ccm:checklist", |p| json!([{"dir": p.r(), "op": "setScript", "script": "npm test"}])),
        call("ccm:checklist", |p| json!([{"dir": p.r(), "op": "setCheck", "state": "pass", "head": p.head()}])),
        call("ccm:checklist", |p| json!([{"dir": p.r(), "wt": p.w(), "op": "list"}])),
        call("ccm:checklist", |p| json!([{"dir": p.r(), "op": "remove", "id": "t1"}])),
        call("ccm:cp-state", |p| json!([p.r()])),
        call("ccm:cp-set", |p| json!([{"root": p.r(), "on": true}])),
        call("ccm:cp-take", |p| json!([{"root": p.r(), "label": "turn"}])),
        act(|p| p.write("a.txt", "one\ntwo\nchanged for cp\n")),
        call("ccm:cp-take", |p| json!([{"root": p.r(), "label": "turn 2"}])),
        call("ccm:cp-state", |p| json!([p.r()])),
        call("ccm:cp-diff", |p| json!([{"root": p.r(), "id": p.id(0), "to": p.id(1)}])),
        call("ccm:cp-diff", |p| json!([{"root": p.r(), "id": p.id(0)}])),
        call("ccm:cp-diff", |p| json!([{"root": p.r(), "id": "0000000000000000000000000000000000000000"}])),
        call("ccm:cp-file-diff", |p| json!([{"root": p.r(), "from": p.id(0), "to": p.id(1), "path": "a.txt"}])),
        call("ccm:cp-file-diff", |p| json!([{"root": p.r(), "from": p.id(0), "to": "worktree", "path": "a.txt"}])),
        act(|p| p.write("a.txt", "one\ntwo\nchanged for cp\nand on disk\n")),
        call("ccm:cp-file-diff", |p| json!([{"root": p.r(), "from": p.id(0), "to": "worktree", "path": "a.txt"}])),
        call("ccm:cp-file-diff", |p| json!([{"root": p.r(), "from": "0000000000000000000000000000000000000000", "to": "worktree", "path": "a.txt"}])),
        call("ccm:cp-file-diff", |p| json!([{"root": p.r(), "from": p.id(0), "to": "worktree", "path": "../a.txt"}])),
        call("ccm:cp-revert-hunk", |p| json!([{"root": p.r(), "path": "a.txt", "patch": "@@ -1 +1 @@\n-x\n+y\n", "expectHash": "deadbeef"}])),
        call("ccm:cp-revert-hunk", |p| json!([{"root": p.r(), "path": "a.txt", "patch": "@@ -1 +1 @@\n-x\n+y\n", "expectHash": 5}])),
        call("ccm:cp-revert-hunk", |p| json!([{"root": p.r(), "path": "a.txt", "patch": "@@ -1 +1 @@\n-x\n+y\n"}])),
        call("ccm:cp-restore", |p| json!([{"root": p.r(), "id": p.id(0), "paths": ["a.txt", "u.txt"]}])),
        call("ccm:cp-set", |p| json!([{"root": p.r(), "on": false}])),
        call("ccm:wt-take", |p| json!([{"dir": p.r(), "from": "feature", "path": "f.txt"}])),
        act(|p| {
            git(&p.root, &["reset", "-q", "--hard"]);
            git(&p.root, &["clean", "-fdq"]);
        }),
        call("ccm:wt-take", |p| json!([{"dir": p.r(), "from": "feature", "path": "f.txt"}])),
        call("ccm:wt-take-undo", |p| json!([{"dir": p.r(), "token": p.token(1)}])),
        call("ccm:wt-take-undo", |p| json!([{"dir": p.r(), "token": p.token(1)}])),
        call("ccm:wt-take", |p| json!([{"dir": p.r(), "from": "feature", "path": "f.txt", "delete": true}])),
        act(|p| p.write("f.txt", "edited after take\n")),
        call("ccm:wt-take-undo", |p| json!([{"dir": p.r(), "token": p.token(2)}])),
        act(|p| {
            git(&p.root, &["reset", "-q", "--hard"]);
            git(&p.root, &["clean", "-fdq"]);
        }),
        call("ccm:wt-merge", |p| json!([{"dir": p.r(), "branch": "feature", "mode": "weird"}])),
        call("ccm:wt-merge", |p| json!([{"dir": p.r(), "branch": "feature", "mode": "ff", "keep": true}])),
        call("ccm:wt-merge", |p| json!([{"dir": p.r(), "branch": "nope", "mode": "squash"}])),
        call("ccm:wt-sweep", |p| json!([{"op": "scan", "roots": [p.r()], "sessions": [{"cwd": p.w(), "at": 1700000000000.0}], "busy": []}])),
        call("ccm:wt-sweep", |p| json!([{"op": "remove", "paths": [p.w()], "sessions": [], "busy": []}])),
        call("ccm:wt-sweep", |p| json!([{"op": "remove", "paths": [p.w()], "sessions": [], "busy": []}])),
        call("ccm:wt-sweep", |_| json!([{"op": "other", "sessions": [], "busy": []}])),
    ]
}

fn old_reg(d: &mut core_desk::Desk, env: &core_desk::DeskEnv) {
    core_desk::preview::register(d, env);
}

fn new_reg(d: &mut core_desk::Desk, env: &core_desk::DeskEnv) {
    ui_api::worktree::register(d, env);
}

#[test]
fn typed_handlers_match_the_old_ones() {
    let (old, new) = pair("wt", old_reg, new_reg, &steps, true, false);
    assert_eq!(old.len(), new.len());
    if std::env::var("UI_API_VERBOSE").is_ok() {
        for o in &old {
            eprintln!("{} -> {}", o.channel, o.out.to_string().chars().take(160).collect::<String>());
        }
    }
    let mut bad = Vec::new();
    for (a, b) in old.iter().zip(&new) {
        let mut diffs = Vec::new();
        same(&a.out, &b.out, "$", &mut diffs);
        if !diffs.is_empty() {
            bad.push(format!("{} {}: {diffs:?}", a.channel, a.args));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
    record(&old);
}

#[test]
fn confirm_declined_matches_the_old_handlers() {
    let declined: &dyn Fn() -> Vec<Step> = &|| {
        vec![
            call("ccm:wt-approve", |p| json!([{"dir": p.r(), "kind": "setup"}])),
            call("ccm:wt-merge", |p| json!([{"dir": p.r(), "branch": "feature", "mode": "ff"}])),
            call("ccm:wt-suggest", |p| json!([{"dir": p.r()}])),
            call("ccm:wt-take", |p| json!([{"dir": p.r(), "from": "feature", "path": "f.txt"}])),
            call("ccm:wt-take-undo", |p| json!([{"dir": p.r(), "token": "take-1"}])),
            call("ccm:cp-restore", |p| json!([{"root": p.r(), "id": p.id(0), "paths": ["a.txt"]}])),
            call("ccm:cp-revert-hunk", |p| json!([{"root": p.r(), "path": "a.txt", "patch": "@@ -1 +1 @@\n-x\n+y\n"}])),
            call("ccm:wt-sweep", |p| json!([{"op": "remove", "paths": [p.w()], "sessions": [], "busy": []}])),
        ]
    };
    let (old, new) = pair("wtno", old_reg, new_reg, declined, false, false);
    for (a, b) in old.iter().zip(&new) {
        let mut diffs = Vec::new();
        same(&a.out, &b.out, "$", &mut diffs);
        assert!(diffs.is_empty(), "{}: {diffs:?}", a.channel);
    }
    record(&old);
}

fn req_rt<R: FromArgs + ToArgs>(args: &Value) -> Vec<String> {
    let list = args.as_array().cloned().unwrap_or_default();
    let req = R::from_args(&list).unwrap();
    let mut out = Vec::new();
    same(args, &Value::Array(req.to_args()), "$", &mut out);
    out
}

fn resp_rt<T: DeserializeOwned + Serialize>(output: &Value) -> Vec<String> {
    common::roundtrip::<T>(output)
}

struct Row {
    channel: &'static str,
    req: fn(&Value) -> Vec<String>,
    resp: fn(&Value) -> Vec<String>,
}

macro_rules! row {
    ($c:literal, $q:ty, $p:ty) => {
        Row { channel: $c, req: req_rt::<$q>, resp: resp_rt::<$p> }
    };
}

fn table() -> Vec<Row> {
    vec![
        row!("ccm:wt-compare", WtCompareReq, WtCompareResp),
        row!("ccm:wt-diff", WtDiffReq, WtDiffResp),
        row!("ccm:wt-file-diff", WtFileDiffReq, WtFileDiffResp),
        row!("ccm:wt-take", WtTakeReq, WtTakeResp),
        row!("ccm:wt-take-undo", WtTakeUndoReq, WtTakeUndoResp),
        row!("ccm:wt-merge", WtMergeReq, WtMergeResp),
        row!("ccm:wt-config", WtDirReq, WtConfigResp),
        row!("ccm:wt-approve", WtApproveReq, WtApproveResp),
        row!("ccm:wt-suggest", WtDirReq, WtSuggestResp),
        row!("ccm:wt-cleanup", WtCleanupReq, WtCleanupResp),
        row!("ccm:overlap-files", OverlapFilesReq, OverlapFilesResp),
        row!("ccm:overlap-dryrun", OverlapDryRunReq, DryMergeResp),
        row!("ccm:wt-sweep", SweepReq, SweepResp),
        row!("ccm:checklist", ChecklistReq, ChecklistResp),
        row!("ccm:cp-state", CpStateReq, CpStateResp),
        row!("ccm:cp-set", CpSetReq, bool),
        row!("ccm:cp-take", CpTakeReq, CpTakeResp),
        row!("ccm:cp-diff", CpDiffReq, CpDiffResp),
        row!("ccm:cp-file-diff", CpFileDiffReq, CpFileDiffResp),
        row!("ccm:cp-revert-hunk", CpRevertHunkReq, CpOkResp),
        row!("ccm:cp-restore", CpRestoreReq, CpOkResp),
    ]
}

#[test]
fn fixtures_roundtrip_through_the_typed_structs() {
    let mut checked = 0;
    for row in table() {
        let base = row.channel.replace(':', "_");
        for name in [format!("{base}.json"), format!("{base}.fail.json")] {
            let Ok(bytes) = std::fs::read(fixture_path(&name)) else { continue };
            let v: Value = serde_json::from_slice(&bytes).unwrap();
            assert!((row.req)(&v["args"]).is_empty(), "{name} args: {:?}", (row.req)(&v["args"]));
            assert!((row.resp)(&v["output"]).is_empty(), "{name} output: {:?}", (row.resp)(&v["output"]));
            checked += 1;
        }
    }
    assert!(checked >= 20, "only {checked} fixtures");
}

#[test]
fn every_worktree_channel_has_a_typed_row() {
    let declared: std::collections::BTreeSet<&str> = ui_api::worktree::channels().into_iter().collect();
    let rows: std::collections::BTreeSet<&str> = table().iter().map(|r| r.channel).collect();
    assert_eq!(declared, rows);
    assert_eq!(declared.len(), 21);
}

#[test]
fn worktree_form_roundtrips_and_the_checkpoint_pair_form_is_unchanged() {
    let pair_req = json!([{"root": "/r", "from": "a", "to": "b", "path": "x.txt"}]);
    assert!(req_rt::<CpFileDiffReq>(&pair_req).is_empty());
    let wt_req = json!([{"root": "/r", "from": "a", "to": CP_WORKTREE, "path": "x.txt"}]);
    assert!(req_rt::<CpFileDiffReq>(&wt_req).is_empty());
    let pair_out = json!({"ok": true, "text": "t", "tooLarge": false});
    assert!(resp_rt::<CpFileDiffResp>(&pair_out).is_empty());
    let wt_out = json!({"ok": true, "text": "t", "tooLarge": false, "hash": "abc"});
    assert!(resp_rt::<CpFileDiffResp>(&wt_out).is_empty());
    let absent = json!({"ok": true, "text": "", "tooLarge": false, "hash": CP_ABSENT_HASH});
    assert!(resp_rt::<CpFileDiffResp>(&absent).is_empty());
    let old_revert = json!([{"root": "/r", "path": "x.txt", "patch": "@@ -1 +1 @@\n-x\n+y\n"}]);
    assert!(req_rt::<CpRevertHunkReq>(&old_revert).is_empty());
    let new_revert = json!([{"root": "/r", "path": "x.txt", "patch": "@@ -1 +1 @@\n-x\n+y\n", "expectHash": "abc"}]);
    assert!(req_rt::<CpRevertHunkReq>(&new_revert).is_empty());
    assert!(resp_rt::<CpOkResp>(&json!({"ok": false, "error": "changed"})).is_empty());
}

#[test]
fn take_old_form_is_unchanged_and_undo_fields_are_optional() {
    let old_req = json!([{"dir": "/r", "from": "feature", "path": "f.txt"}]);
    assert!(req_rt::<WtTakeReq>(&old_req).is_empty());
    let delete_req = json!([{"dir": "/r", "from": "feature", "path": "f.txt", "delete": true}]);
    assert!(req_rt::<WtTakeReq>(&delete_req).is_empty());
    assert!(resp_rt::<WtTakeResp>(&json!({"ok": true})).is_empty());
    assert!(resp_rt::<WtTakeResp>(&json!({"ok": true, "undo": "take-1"})).is_empty());
    for code in [WT_TAKE_SKIP_WORKTREE, WT_TAKE_ASSUME_UNCHANGED, "dirty", "stale", "cancelled"] {
        assert!(resp_rt::<WtTakeResp>(&json!({"ok": false, "error": code})).is_empty());
    }
    assert!(req_rt::<WtTakeUndoReq>(&json!([{"dir": "/r", "token": "take-1"}])).is_empty());
    for code in [WT_UNDO_CHANGED, WT_UNDO_EXPIRED, "stale", "denied"] {
        assert!(resp_rt::<WtTakeUndoResp>(&json!({"ok": false, "error": code})).is_empty());
    }
    assert!(resp_rt::<WtTakeUndoResp>(&json!({"ok": true})).is_empty());
}
