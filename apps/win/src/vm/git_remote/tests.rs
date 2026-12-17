use super::*;
use crate::vm::channels::FakeChannels;
use parking_lot::Mutex;

struct Gate {
    open: Mutex<bool>,
    allow: bool,
    grant: bool,
    calls: Mutex<Vec<String>>,
}

impl Gate {
    fn new(allow: bool, grant: bool) -> Gate {
        Gate { open: Mutex::new(false), allow, grant, calls: Mutex::new(Vec::new()) }
    }
}

impl Channels for Gate {
    fn call(&self, channel: &str, _: &[Value]) -> Reply {
        self.calls.lock().push(channel.to_owned());
        let granted = self.calls.lock().iter().any(|c| c == REQUEST_ACCESS) && self.grant;
        Ok(match channel {
            REGISTER if self.allow || granted => {
                *self.open.lock() = true;
                json!({ "ok": true })
            }
            REQUEST_ACCESS => json!(self.grant),
            _ if *self.open.lock() => json!({ "ok": true }),
            _ => json!({ "ok": false, "error": "denied" }),
        })
    }
}

#[test]
fn a_repo_the_core_does_not_know_is_registered_once_then_the_command_runs() {
    let g = Gate::new(true, false);
    assert_eq!(op_result(call_repo(&g, "/r", FETCH, &[], Access::Quiet)), Ok(()));
    assert_eq!(*g.calls.lock(), [FETCH, REGISTER, FETCH]);
}

#[test]
fn only_a_user_action_asks_for_access_and_a_no_stays_denied() {
    let quiet = Gate::new(false, true);
    assert_eq!(op_result(call_repo(&quiet, "/r", STASH, &[], Access::Quiet)), Err(OpError::new("denied")));
    assert!(!quiet.calls.lock().iter().any(|c| c == REQUEST_ACCESS));
    let yes = Gate::new(false, true);
    assert_eq!(op_result(call_repo(&yes, "/r", FETCH, &[], Access::Ask)), Ok(()));
    let no = Gate::new(false, false);
    assert_eq!(op_result(call_repo(&no, "/r", PUSH, &[], Access::Ask)), Err(OpError::new("denied")));
    assert_eq!(no.calls.lock().iter().filter(|c| *c == PUSH).count(), 1);
}

#[test]
fn a_known_repo_that_still_refuses_a_ref_means_the_ref_is_gone() {
    let f = FakeChannels::default().with(PUSH, json!({ "ok": false, "error": "denied" })).with(REGISTER, json!({ "ok": true }));
    let with_ref = [json!({ "root": "/r", "ref": "refs/heads/gone" })];
    assert_eq!(op_result(call_repo(&f, "/r", PUSH, &with_ref, Access::Ask)), Err(OpError::new("gone")));
    let bare = [json!({ "root": "/r" })];
    assert_eq!(op_result(call_repo(&f, "/r", PUSH, &bare, Access::Ask)), Err(OpError::new("denied")));
}

#[test]
fn a_refused_push_is_never_sent_again() {
    let f = FakeChannels::default().with(PUSH, json!({ "ok": false, "error": "non-ff", "detail": "[rejected]" }));
    let out = push_outcome(call_repo(&f, "/r", PUSH, &[], Access::Ask));
    assert_eq!(out, PushOutcome::Failed(OpError { code: "non-ff".into(), detail: Some("[rejected]".into()) }));
    assert_eq!(f.calls().len(), 1);
}

#[test]
fn push_request_has_the_core_field_names_and_no_force() {
    let r = PushReq { root: "/r".into(), reference: "refs/heads/a".into(), remote: "origin".into(), branch: "b".into(), set_upstream: true, scan: true, head: None };
    assert_eq!(r.args(), [json!({ "root": "/r", "ref": "refs/heads/a", "remote": "origin", "branch": "b", "setUpstream": true, "scan": true })]);
    let pinned = PushReq { head: Some("abc".into()), ..r };
    assert_eq!(pinned.args()[0]["head"], "abc");
}

#[test]
fn a_push_whose_upstream_was_not_written_is_still_a_push() {
    assert_eq!(push_outcome(Ok(json!({ "ok": true, "detail": "could not lock config file" }))), PushOutcome::NoUpstream("could not lock config file".into()));
    assert_eq!(push_outcome(Ok(json!({ "ok": true }))), PushOutcome::Done);
}

#[test]
fn a_secret_stop_keeps_the_places_and_tells_a_failed_scan_apart() {
    let v = json!({ "ok": false, "error": "secrets", "hits": [{ "path": "a.env", "line": 3, "kind": "aws", "masked": "AKIA****" }], "truncated": true });
    let PushOutcome::Blocked(stop) = push_outcome(Ok(v)) else { panic!("not blocked") };
    assert_eq!(stop.spots, [SecretSpot { path: "a.env".into(), line: 3, kind: "aws".into() }]);
    assert!(stop.truncated && !stop.scan_failed);
    let failed = push_outcome(Ok(json!({ "ok": false, "error": "secrets", "hits": [], "scanError": "timeout" })));
    assert!(matches!(failed, PushOutcome::Blocked(s) if s.scan_failed));
}

#[test]
fn replies_parse_and_channel_errors_turn_into_unavailable() {
    let p = preview_result(Ok(json!({ "ok": true, "local": "a", "remotes": ["origin"], "remote": "origin", "branch": "a", "upstream": false, "hasUpstream": false, "exists": false,
        "commits": [{ "hash": "abc", "subject": "one" }], "more": false })));
    assert!(p.is_ok_and(|p| p.commits.len() == 1 && !p.has_upstream && !p.exists && p.head.is_empty()));
    assert_eq!(op_result(Err(ChannelError::Offline)), Err(OpError::new("unavailable")));
    assert_eq!(stash_list(Ok(json!({ "ok": true, "stashes": [{ "hash": "h", "index": 0, "time": 1, "untracked": true, "branch": "main", "message": "wip" }] }))).map(|l| l.len()), Ok(1));
    let gh = gh_state(
        Ok(json!({ "github": true, "owner": "o", "repo": "r", "choice": "auto", "account": { "id": "1", "login": "me" }, "access": "read" })),
        Ok(json!({ "ok": true, "accounts": [{ "id": "1", "login": "me", "name": "x" }] })),
    );
    assert!(gh.repo.is_some_and(|r| r.account.is_some_and(|a| a.label() == "me")) && gh.accounts.len() == 1);
    assert_eq!(gh_state(Ok(json!({ "github": false })), Err(ChannelError::Offline)), GhState::default());
}

#[test]
fn every_error_has_text_in_both_languages() {
    use crate::ui::i18n::I18n;
    use ui_base::i18n::{Args, Locale};
    for l in [Locale::En, Locale::Vi] {
        let i = I18n::new(l);
        for code in ["denied", "gone", "stale", "account", "invalid", "exists", "not-merged", "current", "conflict", "no-upstream", "non-ff", "remote-rejected", "no-remote", "auth", "timeout", "unavailable", "other"] {
            assert_ne!(i.text(error_key(code), &Args::new()), error_key(code), "{code}");
        }
        for kind in ["aws", "nope"] {
            assert_ne!(i.text(&secret_kind_key(kind), &Args::new()), secret_kind_key(kind));
        }
    }
}
