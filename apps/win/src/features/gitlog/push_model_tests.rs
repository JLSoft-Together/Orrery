use super::*;
use crate::vm::git_remote::{GhAccount, GhRepo};
use core_vm::git_refs::LogCommit;

fn preview(remote: &str, branch: &str, commits: usize, exists: bool) -> PushPreview {
    let one = |i: usize| LogCommit { hash: format!("h{i}"), parents: vec![], author: "a".into(), email: String::new(), time: 0, refs: String::new(), subject: "s".into() };
    PushPreview { head: "h0".into(), local: "feat".into(), remotes: vec!["origin".into(), "fork".into()], remote: remote.into(), branch: branch.into(), has_upstream: false, exists, commits: (0..commits).map(one).collect(), more: false }
}

fn ready() -> PushForm {
    let mut f = PushForm::open("/r", "refs/heads/feat", 1);
    assert!(!f.can_push());
    let ask = f.first_ask(2);
    assert!(!f.can_push());
    assert!(f.on_preview(&ask, Ok(preview("origin", "feat", 2, false))));
    f
}

#[test]
fn push_is_locked_from_the_first_typed_letter_until_its_preview_is_back() {
    let mut f = ready();
    assert!(f.can_push());
    assert!(f.type_branch("feat2", 3));
    assert!(!f.can_push() && f.submit(true).is_none());
    let ask = f.again(4);
    assert!(!f.can_push());
    assert!(f.on_preview(&ask, Ok(preview("origin", "feat2", 2, false))));
    let req = f.submit(true).expect("req");
    assert_eq!((req.reference.as_str(), req.remote.as_str(), req.branch.as_str(), req.scan), ("refs/heads/feat", "origin", "feat2", true));
    assert!(f.submit(true).is_none());
}

#[test]
fn a_late_reply_for_an_older_name_is_dropped() {
    let mut f = ready();
    f.type_branch("one", 3);
    let old = f.again(4);
    f.type_branch("two", 5);
    let new = f.again(6);
    assert!(!f.on_preview(&old, Ok(preview("origin", "one", 9, false))));
    assert!(!f.can_push() && f.loading);
    assert!(f.on_preview(&new, Ok(preview("origin", "two", 1, false))));
    assert!(!f.on_preview(&old, Ok(preview("origin", "one", 9, false))));
    assert_eq!(f.current().map(|p| p.branch.as_str()), Some("two"));
}

#[test]
fn a_bad_name_is_reported_and_asks_nothing() {
    let mut f = ready();
    assert!(!f.type_branch("a b", 3));
    assert_eq!(f.problem(), Some(BranchNameProblem::Space));
    assert!(!f.can_push() && f.command().is_none());
}

#[test]
fn nothing_to_push_keeps_the_button_locked_but_a_new_branch_may_go() {
    let mut f = PushForm::open("/r", "refs/heads/feat", 1);
    let ask = f.first_ask(2);
    f.on_preview(&ask, Ok(preview("origin", "feat", 0, true)));
    assert!(!f.can_push());
    let ask = f.again(3);
    f.on_preview(&ask, Ok(preview("origin", "feat", 0, false)));
    assert!(f.can_push());
    let ask = f.again(4);
    f.on_preview(&ask, Err(OpError::new("no-remote")));
    assert!(!f.can_push() && f.submit(false).is_none());
}

#[test]
fn upstream_follows_the_preview_until_the_user_touches_it() {
    let mut f = ready();
    assert!(f.set_upstream);
    f.toggle_upstream();
    let ask = f.again(3);
    f.on_preview(&ask, Ok(PushPreview { head: "0123abcdef".into(), ..preview("origin", "feat", 2, false) }));
    assert!(!f.set_upstream);
    assert_eq!(f.command().as_deref(), Some("git push --porcelain origin 0123abcd:refs/heads/feat"));
    f.toggle_upstream();
    assert_eq!(f.command().as_deref(), Some("git push --porcelain origin 0123abcd:refs/heads/feat"));
}

#[test]
fn another_remote_needs_its_own_preview() {
    let mut f = ready();
    let ask = f.pick_remote("fork", 3);
    assert_eq!((ask.remote.as_deref(), ask.branch.as_deref()), (Some("fork"), Some("feat")));
    assert!(!f.can_push());
    f.on_preview(&ask, Ok(preview("fork", "feat", 1, true)));
    assert_eq!(f.submit(false).map(|r| r.remote), Some("fork".into()));
}

#[test]
fn a_secret_stop_locks_push_and_only_push_anyway_skips_the_scan() {
    let mut f = ready();
    assert!(f.submit(true).is_some_and(|r| r.scan));
    assert!(!f.on_push(PushOutcome::Blocked(SecretStop { scan_failed: true, ..Default::default() })));
    assert!(!f.can_push() && f.submit(true).is_none());
    assert!(f.submit_anyway().is_some_and(|r| !r.scan && r.head.as_deref() == Some("h0")));
    assert!(f.submit_anyway().is_none());
}

#[test]
fn push_anyway_needs_a_head_and_keeps_the_warning_without_one() {
    let mut f = PushForm::open("/r", "refs/heads/feat", 1);
    let ask = f.first_ask(2);
    f.on_preview(&ask, Ok(PushPreview { head: String::new(), ..preview("origin", "feat", 2, false) }));
    assert!(f.submit(true).is_some_and(|r| r.head.is_none()));
    f.on_push(PushOutcome::Blocked(SecretStop::default()));
    assert!(!f.can_push_anyway() && f.submit_anyway().is_none());
    assert!(f.blocked.is_some() && !f.busy);
}

#[test]
fn an_account_being_saved_locks_push() {
    let mut f = ready();
    f.saving = true;
    assert!(!f.can_push() && f.submit(true).is_none());
    f.saving = false;
    assert!(f.can_push());
}

#[test]
fn a_refused_push_leaves_the_form_open_with_the_error() {
    let mut f = ready();
    f.submit(true);
    assert!(!f.on_push(PushOutcome::Failed(OpError::new("non-ff"))));
    assert_eq!(f.failure.as_ref().map(|e| e.code.as_str()), Some("non-ff"));
    assert!(!f.busy);
    f.submit(true);
    assert!(!f.on_push(PushOutcome::Failed(OpError::new("cancelled"))));
    assert!(f.failure.is_none());
    f.submit(true);
    assert!(f.on_push(PushOutcome::Done));
    assert!(f.on_push(PushOutcome::NoUpstream("x".into())));
}

#[test]
fn account_notes_name_who_cannot_push() {
    let gh = |choice: &str, account: Option<&str>, access: &str| GhState {
        repo: Some(GhRepo { owner: "o".into(), repo: "r".into(), choice: choice.into(), account: account.map(|l| GhAccount { id: "1".into(), login: Some(l.into()) }), access: access.into() }),
        accounts: vec![],
    };
    assert_eq!(account_note(&gh("auto", Some("me"), "read")).map(|n| (n.key, n.repo)), Some(("log.push.noteRead", "o/r".into())));
    assert_eq!(account_note(&gh("auto", None, "none")).map(|n| n.key), Some("log.push.noteNobody"));
    assert_eq!(account_note(&gh("system", None, "none")), None);
    assert_eq!(account_note(&gh("auto", Some("me"), "write")), None);
    assert_eq!(account_note(&GhState::default()), None);
}
