#[allow(dead_code)]
mod common;
#[allow(dead_code)]
mod repo;

use common::same;
use repo::script::{act, call, fixture_path, pair, record, Step};
use repo::{git, SECRET};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use ui_api::args::FromArgs;
use ui_api::git::branch::*;
use ui_api::git::changes::*;
use ui_api::git::commit::*;
use ui_api::git::github::*;
use ui_api::git::log::*;
use ui_api::wire::ToArgs;

fn file(rp: &repo::Repo, rel: &str) -> Value {
    json!(format!("{}/{rel}", rp.r()))
}

fn steps() -> Vec<Step> {
    vec![
        call("ccm:changes-status", |p| json!([p.r()])),
        call("ccm:changes-diff", |p| json!([{"root": p.r(), "path": "a.txt"}])),
        call("ccm:changes-diff", |p| json!([{"root": p.r(), "path": "a.txt", "opts": {"context": "full", "whitespace": "all"}}])),
        call("ccm:changes-diff", |p| json!([{"root": p.r(), "path": "u.txt", "opts": {"context": 3}}])),
        call("ccm:changes-file", |p| json!([file(p, "a.txt")])),
        call("ccm:git-show-image", |p| json!([{"root": p.r(), "path": "a.txt"}])),
        call("ccm:git-stage", |p| json!([{"root": p.r(), "paths": ["a.txt"]}])),
        call("ccm:git-unstage", |p| json!([{"root": p.r(), "paths": ["a.txt"]}])),
        call("ccm:git-stage", |p| json!([{"root": p.r(), "paths": "u.txt"}])),
        call("ccm:git-unstage", |p| json!([{"root": p.r(), "paths": ["u.txt"]}])),
        call("ccm:git-can-amend", |p| json!([p.r()])),
        call("ccm:git-commit", |p| json!([{"root": p.r(), "message": "x", "amend": false, "scan": false}])),
        act(|p| p.write("s.ts", &format!("const k = '{SECRET}';\n"))),
        call("ccm:git-stage", |p| json!([{"root": p.r(), "paths": ["s.ts"]}])),
        call("ccm:git-commit", |p| json!([{"root": p.r(), "message": "secret", "amend": false, "scan": true}])),
        call("ccm:git-unstage", |p| json!([{"root": p.r(), "paths": ["s.ts"]}])),
        act(|p| std::fs::remove_file(p.root.join("s.ts")).unwrap()),
        call("ccm:git-stage", |p| json!([{"root": p.r(), "paths": ["a.txt"]}])),
        call("ccm:git-commit", |p| json!([{"root": p.r(), "message": "second", "amend": false, "scan": true}])),
        call("ccm:git-can-amend", |p| json!([p.r()])),
        call("ccm:git-commit", |p| json!([{"root": p.r(), "message": "second amended", "amend": true, "scan": false}])),
        call("ccm:git-commit-cancel", |p| json!([p.r()])),
        call("ccm:log-refs", |p| json!([p.r()])),
        call("ccm:log-page", |p| json!([{"root": p.r(), "query": {"branch": null, "notRef": null, "author": null, "since": null, "until": null, "text": null, "regex": false, "matchCase": false, "paths": [], "skip": 0}}])),
        call("ccm:log-commit", |p| json!([{"root": p.r(), "hash": p.head()}])),
        call("ccm:log-contains", |p| json!([{"root": p.r(), "hash": p.head()}])),
        call("ccm:log-diff", |p| json!([{"root": p.r(), "hash": p.head(), "path": "a.txt", "opts": {"context": 3}}])),
        call("ccm:log-image", |p| json!([{"root": p.r(), "hash": p.head(), "path": "a.txt", "side": "new"}])),
        call("ccm:git-blame", |p| json!([file(p, "a.txt")])),
        call("ccm:git-undo-commit", |p| json!([{"root": p.r(), "hash": p.head()}])),
        act(|p| {
            git(&p.root, &["add", "-A"]);
            git(&p.root, &["commit", "-q", "-m", "third"]);
        }),
        call("ccm:git-push-preview", |p| json!([{"root": p.r(), "ref": "refs/heads/main"}])),
        call("ccm:git-push", |p| json!([{"root": p.r(), "ref": "refs/heads/main", "remote": "origin", "branch": "main", "setUpstream": false, "scan": true}])),
        call("ccm:git-push", |p| json!([{"root": p.r(), "ref": "refs/heads/nope", "remote": "origin", "branch": "main", "setUpstream": false, "scan": false}])),
        act(|p| p.write("a.txt", "stash me\n")),
        call("ccm:git-stash", |p| json!([{"op": "list", "root": p.r()}])),
        call("ccm:git-stash", |p| json!([{"op": "push", "name": "wip", "untracked": true, "root": p.r()}])),
        call("ccm:git-stash", |p| json!([{"op": "apply", "hash": git(&p.root, &["rev-parse", "stash@{0}"]), "root": p.r()}])),
        call("ccm:git-stash", |p| json!([{"op": "drop", "hash": git(&p.root, &["rev-parse", "stash@{0}"]), "root": p.r()}])),
        call("ccm:git-branch-create", |p| json!([{"root": p.r(), "name": "topic", "base": "refs/heads/main", "checkout": false}])),
        call("ccm:git-branch-create", |p| json!([{"root": p.r(), "name": "topic", "base": "refs/heads/main", "checkout": false}])),
        call("ccm:git-branch-delete", |p| json!([{"root": p.r(), "ref": "refs/heads/topic"}])),
        call("ccm:git-branch-update", |p| json!([{"root": p.r(), "ref": "refs/heads/main"}])),
        call("ccm:git-fetch", |p| json!([p.r()])),
        call("ccm:git-merge-state", |p| json!([p.r()])),
        call("ccm:git-merge-abort", |p| json!([p.r()])),
        act(|p| p.write("a.txt", "dirty again\n")),
        call("ccm:changes-discard", |p| json!([{"root": p.r(), "path": "a.txt"}])),
        call("ccm:gh-repo-account", |p| json!([{"root": p.r(), "remote": "origin"}])),
        call("ccm:gh-repo-account-set", |p| json!([{"root": p.r(), "choice": "system"}])),
        call("ccm:gh-accounts", |_| json!([])),
        call("ccm:gh-account-add", |_| json!(["short"])),
        call("ccm:gh-account-remove", |_| json!(["missing"])),
        call("ccm:gh-account-default", |_| json!(["missing"])),
        call("ccm:gh-pr", |p| json!([{"op": "find", "root": p.r(), "head": "feature"}])),
        call("ccm:gh-pr", |p| json!([{"op": "bogus", "root": p.r()}])),
        call("ccm:gh-ci", |_| json!([{"op": "list"}])),
        call("ccm:gh-ci", |p| json!([{"op": "status", "root": p.r(), "sha": "abc"}])),
        call("ccm:gh-issues", |p| json!([{"op": "list", "root": p.r()}])),
    ]
}

fn gh_steps() -> Vec<Step> {
    vec![
        call("ccm:gh-repo-account", |p| json!([{"root": p.r(), "remote": "origin"}])),
        call("ccm:gh-pr", |p| json!([{"op": "find", "root": p.r(), "head": "feature"}])),
        call("ccm:gh-pr", |p| json!([{"op": "merge", "root": p.r(), "number": 1, "method": "squash", "sha": "0123456789abcdef0123456789abcdef01234567"}])),
        call("ccm:gh-ci", |p| json!([{"op": "status", "root": p.r(), "sha": "0123456789abcdef0123456789abcdef01234567"}])),
        call("ccm:gh-ci", |p| json!([{"op": "unwatch", "root": p.r(), "branch": "feature"}])),
        call("ccm:gh-issues", |p| json!([{"op": "view", "root": p.r(), "number": 3}])),
    ]
}

fn old_reg(d: &mut core_desk::Desk, env: &core_desk::DeskEnv) {
    core_desk::github::register(d, env);
    core_desk::preview::register(d, env);
}

fn new_reg(d: &mut core_desk::Desk, env: &core_desk::DeskEnv) {
    ui_api::git::register(d, env);
}

#[test]
fn typed_handlers_match_the_old_ones() {
    let (old, new) = pair("git", old_reg, new_reg, &steps, true, false);
    assert_eq!(old.len(), new.len());
    if std::env::var("UI_API_VERBOSE").is_ok() {
        for o in &old {
            eprintln!("{} -> {}", o.channel, o.out.to_string().chars().take(160).collect::<String>());
        }
    }
    let mut bad = Vec::new();
    for (a, b) in old.iter().zip(&new) {
        assert_eq!(a.channel, b.channel);
        let mut diffs = Vec::new();
        same(&a.out, &b.out, "$", &mut diffs);
        if !diffs.is_empty() {
            bad.push(format!("{} {}: {diffs:?}", a.channel, a.args));
        }
        assert!(b.out.get("__err").is_none() || a.out.get("__err").is_some(), "{}: typed errored: {}", b.channel, b.out);
    }
    assert!(bad.is_empty(), "{bad:#?}");
    record(&old);
}

#[test]
fn github_channels_with_the_capability_on() {
    let (old, new) = pair("gh", old_reg, new_reg, &gh_steps, true, true);
    for (a, b) in old.iter().zip(&new) {
        let mut diffs = Vec::new();
        same(&a.out, &b.out, "$", &mut diffs);
        assert!(diffs.is_empty(), "{} {}: {diffs:?}", a.channel, a.args);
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
        row!("ccm:changes-status", ChangesStatusReq, ChangesStatusResp),
        row!("ccm:changes-diff", ChangesDiffReq, ChangesDiffResp),
        row!("ccm:changes-file", ChangesFileReq, ChangesFileResp),
        row!("ccm:changes-discard", ChangesDiscardReq, ChangesDiscardResp),
        row!("ccm:git-show-image", ShowImageReq, ShowImageResp),
        row!("ccm:git-stage", StageReq, StageResp),
        row!("ccm:git-unstage", UnstageReq, UnstageResp),
        row!("ccm:git-can-amend", CanAmendReq, bool),
        row!("ccm:git-commit", CommitReq, CommitResp),
        row!("ccm:git-commit-cancel", CommitCancelReq, bool),
        row!("ccm:git-stash", StashReq, StashResp),
        row!("ccm:git-undo-commit", UndoCommitReq, UndoCommitResp),
        row!("ccm:git-merge-state", MergeStateReq, MergeStateResp),
        row!("ccm:git-merge-abort", MergeAbortReq, MergeAbortResp),
        row!("ccm:log-refs", LogRefsReq, LogRefsResp),
        row!("ccm:log-page", LogPageReq, LogPageResp),
        row!("ccm:log-commit", LogCommitReq, LogCommitResp),
        row!("ccm:log-contains", LogCommitReq, LogContainsResp),
        row!("ccm:log-diff", LogDiffReq, LogDiffResp),
        row!("ccm:log-image", LogImageReq, LogImageResp),
        row!("ccm:git-blame", BlameReq, BlameResp),
        row!("ccm:git-branch-create", BranchCreateReq, BranchResp),
        row!("ccm:git-branch-delete", BranchRefReq, BranchResp),
        row!("ccm:git-branch-update", BranchRefReq, BranchResp),
        row!("ccm:git-fetch", FetchReq, BranchResp),
        row!("ccm:git-push-preview", PushPreviewReq, PushPreviewResp),
        row!("ccm:git-push", PushReq, PushResp),
        row!("ccm:gh-repo-account", RepoAccountReq, RepoAccountResp),
        row!("ccm:gh-repo-account-set", RepoAccountSetReq, bool),
        row!("ccm:gh-pr", GhPrReq, GhPrResp),
        row!("ccm:gh-ci", GhCiReq, GhCiResp),
        row!("ccm:gh-issues", GhIssuesReq, GhIssuesResp),
        row!("ccm:gh-accounts", ui_api::git::fwd::NoArgs, GhAccountsResp),
        row!("ccm:gh-account-add", AccountAddReq, GhAccountsResp),
        row!("ccm:gh-account-remove", AccountRemoveReq, GhAccountsResp),
        row!("ccm:gh-account-default", AccountDefaultReq, GhAccountsResp),
    ]
}

#[test]
fn fixtures_roundtrip_through_the_typed_structs() {
    let mut checked = 0;
    for row in table() {
        let base = row.channel.replace(':', "_");
        for name in [format!("{base}.json"), format!("{base}.fail.json")] {
            let path = fixture_path(&name);
            let Ok(bytes) = std::fs::read(&path) else { continue };
            let v: Value = serde_json::from_slice(&bytes).unwrap();
            let (args, output) = (&v["args"], &v["output"]);
            assert!((row.req)(args).is_empty(), "{name} args: {:?}", (row.req)(args));
            assert!((row.resp)(output).is_empty(), "{name} output: {:?}", (row.resp)(output));
            checked += 1;
        }
    }
    assert!(checked >= 36, "only {checked} fixtures");
}

#[test]
fn every_git_channel_has_a_typed_row() {
    let declared: std::collections::BTreeSet<&str> = ui_api::git::channels().into_iter().collect();
    let rows: std::collections::BTreeSet<&str> = table().iter().map(|r| r.channel).collect();
    assert_eq!(declared, rows);
    assert_eq!(declared.len(), 36);
}
