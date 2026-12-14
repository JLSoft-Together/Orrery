#[allow(dead_code)]
mod common;

use common::roundtrip;
use serde_json::{json, Value};
use ui_api::args::FromArgs;
use ui_api::git::branch::*;
use ui_api::git::commit::*;
use ui_api::git::github::*;
use ui_api::wire::ToArgs;

fn pr() -> Value {
    json!({"number": 7, "title": "Add x", "url": "https://github.com/o/r/pull/7", "state": "open", "draft": false, "head": "feature", "headSha": "0123456789abcdef0123456789abcdef01234567", "base": "main", "mergeable": null, "mergeableState": "unknown"})
}

fn ok(rows: &[(&str, Vec<String>)]) {
    for (label, diffs) in rows {
        assert!(diffs.is_empty(), "{label}: {diffs:?}");
    }
}

#[test]
fn github_responses_keep_every_field() {
    let fail = json!({"ok": false, "error": "gh.scope", "detail": "Pull requests (write)", "permission": "pull_requests=write"});
    let run = json!({"name": "build", "state": "success", "url": null, "jobId": 12, "startedAt": "2024-01-01T00:00:00Z", "completedAt": null});
    ok(&[
        ("pr find", roundtrip::<GhPrResp>(&json!({"ok": true, "pr": pr()}))),
        ("pr find none", roundtrip::<GhPrResp>(&json!({"ok": true, "pr": null}))),
        ("pr base", roundtrip::<GhPrResp>(&json!({"ok": true, "default": "main", "branches": ["main", "dev"]}))),
        ("pr create", roundtrip::<GhPrResp>(&json!({"ok": true, "pr": pr(), "watch": "added"}))),
        ("pr create no watch", roundtrip::<GhPrResp>(&json!({"ok": true, "pr": pr(), "watch": null}))),
        ("pr merge", roundtrip::<GhPrResp>(&json!({"ok": true, "merged": true, "sha": "abc", "branchDeleted": true, "watch": "updated"}))),
        ("pr merge no watch", roundtrip::<GhPrResp>(&json!({"ok": true, "merged": false, "sha": null, "branchDeleted": false}))),
        ("pr merge delete error", roundtrip::<GhPrResp>(&json!({"ok": true, "merged": true, "sha": "abc", "branchDeleted": false, "deleteError": {"ok": false, "error": "gh.forkHead"}}))),
        ("pr delete", roundtrip::<GhPrResp>(&json!({"ok": true, "branchDeleted": true}))),
        ("pr fail", roundtrip::<GhPrResp>(&fail)),
        ("ci status", roundtrip::<GhCiResp>(&json!({"ok": true, "state": "success", "runs": [run], "sha": "abc"}))),
        ("ci status none", roundtrip::<GhCiResp>(&json!({"ok": true, "state": "none", "runs": [], "sha": "abc"}))),
        ("ci log", roundtrip::<GhCiResp>(&json!({"ok": true, "lines": ["a", "b"], "cut": true}))),
        ("ci watch", roundtrip::<GhCiResp>(&json!({"ok": true, "watch": "exists"}))),
        ("ci unwatch", roundtrip::<GhCiResp>(&json!({"ok": true, "removed": false}))),
        ("ci list", roundtrip::<GhCiResp>(&json!({"ok": true, "watches": [{"root": "/r", "branch": "b", "sha": "abc", "pr": null, "since": 1700000000000.0}]}))),
        ("ci fail", roundtrip::<GhCiResp>(&fail)),
        ("issues list", roundtrip::<GhIssuesResp>(&json!({"ok": true, "issues": [{"number": 3, "title": "Bug", "labels": ["bug"], "updatedAt": "2024-01-01T00:00:00Z", "author": null, "url": "https://github.com/o/r/issues/3"}]}))),
        ("issues view", roundtrip::<GhIssuesResp>(&json!({"ok": true, "issue": {"number": 3, "title": "Bug", "body": "text", "cut": false, "labels": [], "state": "OPEN", "url": null}}))),
        ("issues fail", roundtrip::<GhIssuesResp>(&json!({"ok": false, "error": "gh.login", "detail": "x"}))),
        ("accounts", roundtrip::<GhAccountsResp>(&json!({"ok": true, "accounts": [{"id": "u1", "login": "me", "name": null, "scopes": ["repo"], "addedAt": 1700000000000i64, "isDefault": true}]}))),
        ("repo account", roundtrip::<RepoAccountResp>(&json!({"github": true, "owner": "o", "repo": "r", "choice": "auto", "account": {"id": "u1", "login": "me"}, "access": "push"}))),
        ("repo account none", roundtrip::<RepoAccountResp>(&json!({"github": true, "owner": "o", "repo": "r", "choice": "system", "account": null, "access": "unknown"}))),
        ("repo account off", roundtrip::<RepoAccountResp>(&json!({"github": false}))),
    ]);
}

#[test]
fn git_responses_keep_every_field() {
    ok(&[
        ("stash list", roundtrip::<StashResp>(&json!({"ok": true, "stashes": [{"hash": "abc", "index": 0, "time": 1700000000, "untracked": true, "branch": "main", "message": "wip"}]}))),
        ("stash push", roundtrip::<StashResp>(&json!({"ok": true, "hash": "abc"}))),
        ("stash drop", roundtrip::<StashResp>(&json!({"ok": true}))),
        ("stash fail", roundtrip::<StashResp>(&json!({"ok": false, "error": "conflict", "detail": "x"}))),
        ("secrets", roundtrip::<CommitResp>(&json!({"ok": false, "error": "secrets", "hits": [{"path": "a", "line": 3, "kind": "aws", "masked": "AKIA••••", "commit": "abc"}], "skipped": ["big.bin"], "truncated": false}))),
        ("secrets scan error", roundtrip::<PushResp>(&json!({"ok": false, "error": "secrets", "hits": [], "scanError": "failed"}))),
        ("push rejected", roundtrip::<PushResp>(&json!({"ok": false, "error": "non-ff", "detail": "rejected"}))),
        ("push ok", roundtrip::<PushResp>(&json!({"ok": true, "detail": "new branch"}))),
    ]);
}

#[test]
fn tagged_requests_survive_the_args_roundtrip() {
    let cases = [
        json!({"op": "find", "root": "/r", "head": "f"}),
        json!({"op": "create", "root": "/r", "remote": "origin", "base": "main", "head": "f", "title": "t", "body": "b"}),
        json!({"op": "merge", "root": "/r", "number": 7, "method": "squash", "sha": "abc", "deleteBranch": true}),
        json!({"op": "deleteBranch", "root": "/r", "branch": "f"}),
    ];
    for c in cases {
        let req = GhPrReq::from_args(std::slice::from_ref(&c)).unwrap();
        assert!(!matches!(req, GhPrReq::Invalid), "{c}");
        assert_eq!(req.to_args(), vec![c]);
    }
    let ci = [json!({"op": "log", "root": "/r", "jobId": 5, "lines": 20}), json!({"op": "watch", "root": "/r", "branch": "b", "sha": "abc", "pr": 7}), json!({"op": "list"})];
    for c in ci {
        let req = GhCiReq::from_args(std::slice::from_ref(&c)).unwrap();
        assert_eq!(req.to_args(), vec![c]);
    }
    assert!(matches!(GhPrReq::from_args(&[json!({"op": "zzz"})]).unwrap(), GhPrReq::Invalid));
    assert!(matches!(GhCiReq::from_args(&[Value::Null]).unwrap(), GhCiReq::Invalid));
}
