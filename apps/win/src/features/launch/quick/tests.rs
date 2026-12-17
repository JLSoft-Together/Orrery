use super::*;
use std::collections::BTreeSet;

fn ctx(local: bool, has_project: bool, repo: bool) -> QuickCtx {
    QuickCtx { local, has_project, repo, browsing: false }
}

fn kinds(c: QuickCtx) -> Vec<QuickKind> {
    rows(c).iter().map(|r| r.kind).collect()
}

#[test]
fn rows_follow_repo_and_machine() {
    assert_eq!(kinds(ctx(true, true, true)), [QuickKind::DevUrl, QuickKind::Browser, QuickKind::OpenFile, QuickKind::Changes, QuickKind::Log, QuickKind::Browse, QuickKind::Home]);
    assert_eq!(kinds(ctx(true, true, false)), [QuickKind::DevUrl, QuickKind::Browser, QuickKind::OpenFile, QuickKind::Browse, QuickKind::Home]);
    assert_eq!(kinds(ctx(true, false, true)), [QuickKind::DevUrl, QuickKind::Browser, QuickKind::OpenFile, QuickKind::Browse, QuickKind::Home]);
    assert_eq!(kinds(ctx(false, true, true)), [QuickKind::DevUrl, QuickKind::Browser, QuickKind::OpenFile, QuickKind::Browse, QuickKind::Home]);
}

#[test]
fn locked_targets_explain_why() {
    let r = rows(ctx(true, true, true));
    let by = |k: QuickKind| r.iter().find(|x| x.kind == k).copied().expect("row");
    assert_eq!(by(QuickKind::DevUrl).reason, Some("launch.q.devUrlLocked"));
    assert_eq!(by(QuickKind::Browser).reason, Some("launch.q.browserLocked"));
    assert!(by(QuickKind::Log).enabled());
    assert!(by(QuickKind::OpenFile).enabled() && by(QuickKind::Changes).enabled() && by(QuickKind::Browse).enabled() && by(QuickKind::Home).enabled());
}

#[test]
fn remote_machine_disables_local_actions() {
    let r = rows(ctx(false, true, true));
    for k in [QuickKind::OpenFile, QuickKind::Browse, QuickKind::Home] {
        assert_eq!(r.iter().find(|x| x.kind == k).and_then(|x| x.reason), Some("launch.q.remote"));
    }
}

#[test]
fn browse_is_busy_while_the_dialog_is_open() {
    let r = rows(QuickCtx { browsing: true, ..ctx(true, false, false) });
    assert_eq!(r.iter().find(|x| x.kind == QuickKind::Browse).and_then(|x| x.reason), Some("launch.q.busy"));
}

#[test]
fn actions_carry_the_project() {
    assert_eq!(action_for(QuickKind::OpenFile, Some("/w/a")), Some(QuickAction::Files { root: Some("/w/a".into()) }));
    assert_eq!(action_for(QuickKind::OpenFile, None), Some(QuickAction::Files { root: None }));
    assert_eq!(action_for(QuickKind::Changes, Some("/w/a")), Some(QuickAction::Changes { repo: "/w/a".into() }));
    assert_eq!(action_for(QuickKind::Changes, None), None);
    assert_eq!(action_for(QuickKind::Log, Some("/w/a")), Some(QuickAction::Log { repo: "/w/a".into() }));
    assert_eq!(action_for(QuickKind::Log, None), None);
    assert_eq!(action_for(QuickKind::Home, Some("/w/a")), None);
}

#[test]
fn repo_check_ignores_separators_case_and_trailing_slash() {
    let repos: BTreeSet<String> = ["/w/a", "D:\\w\\b", "D:/w/x"].iter().map(|p| core_vm::entities::dir_key(p)).collect();
    assert!(is_repo(&repos, "/w/a/"));
    assert!(is_repo(&repos, "D:\\w\\b\\"));
    assert!(is_repo(&repos, "D:\\w\\x"));
    assert!(is_repo(&repos, "d:/W/X/"));
    assert!(is_repo(&repos, "D:/w/b"));
    assert!(!is_repo(&repos, "/w/c"));
}

#[test]
fn arrow_steps_wrap_and_recover() {
    let keys = vec![NavKey::Resume("a".into()), NavKey::More, NavKey::Quick(QuickKind::Home)];
    assert_eq!(step(&keys, None, false), Some(NavKey::Resume("a".into())));
    assert_eq!(step(&keys, None, true), Some(NavKey::Quick(QuickKind::Home)));
    assert_eq!(step(&keys, Some(&NavKey::More), false), Some(NavKey::Quick(QuickKind::Home)));
    assert_eq!(step(&keys, Some(&NavKey::Quick(QuickKind::Home)), false), Some(NavKey::Resume("a".into())));
    assert_eq!(step(&keys, Some(&NavKey::Resume("a".into())), true), Some(NavKey::Quick(QuickKind::Home)));
    assert_eq!(step(&keys, Some(&NavKey::Resume("gone".into())), false), Some(NavKey::Resume("a".into())));
    assert_eq!(step(&[], None, false), None);
}
