use core_vm::diff_comments::model::{parse_comments, CommentSide};
use core_vm::worktree::checklist::{phone_start_decision, shell_step, CheckRunDeps, CheckState, Checks, PhoneRunError, PhoneRunResult, ShellPane, ShellStep};
use core_vm::worktree::checkpoints::{CheckpointEdges, CpPhase, TermStatus};
use core_vm::worktree::flow::{dir_key, is_inside, join_setup};

struct Quick {
    result: Option<i32>,
    reports: Vec<(CheckState, String)>,
}

impl CheckRunDeps for Quick {
    fn head(&mut self) -> String {
        "abc1234".into()
    }

    fn report(&mut self, state: CheckState, head: &str) {
        self.reports.push((state, head.to_string()));
    }

    fn launch(&mut self, _script: &str) -> Result<String, String> {
        Ok("pane".into())
    }

    fn wait(&mut self, _pane_key: &str) -> Option<i32> {
        self.result
    }
}

#[test]
fn checks_refuse_a_second_run_while_one_is_live() {
    let mut c = Checks::new();
    assert!(c.try_begin("/wt/a", "npm run qa"));
    assert!(c.is_live("/wt/a"));
    assert!(!c.try_begin("/wt/a", "npm run qa"));
    let mut d = Quick { result: Some(0), reports: Vec::new() };
    let refused = c.run_check("/wt/a", "x", &mut d);
    assert_eq!(refused.state, CheckState::Idle);
    assert!(d.reports.is_empty());
    assert!(c.finish("/wt/a").is_empty());
    assert!(!c.is_live("/wt/a"));
}

#[test]
fn run_check_notifies_listeners_even_without_head() {
    struct NoHead;
    impl CheckRunDeps for NoHead {
        fn head(&mut self) -> String {
            String::new()
        }
        fn report(&mut self, _: CheckState, _: &str) {}
        fn launch(&mut self, _: &str) -> Result<String, String> {
            Err("never".into())
        }
        fn wait(&mut self, _: &str) -> Option<i32> {
            None
        }
    }
    let mut c = Checks::new();
    let id = c.on_check_done("/wt/h");
    let run = c.run_check("/wt/h", "x", &mut NoHead);
    assert_eq!((run.state, run.notified), (CheckState::Idle, vec![id]));
}

#[test]
fn phone_start_checks_live_first() {
    assert_eq!(phone_start_decision(true, false, None), PhoneRunResult::Refused { ok: false, error: PhoneRunError::Running });
    assert_eq!(phone_start_decision(false, true, Some("x")), PhoneRunResult::Started { ok: true, started: true });
}

#[test]
fn shell_wait_resolves_on_code_exit_or_missing_pane() {
    assert_eq!(shell_step(None), ShellStep::Done(None));
    let running = ShellPane { state: "running".into(), last_code: None };
    assert_eq!(shell_step(Some(&running)), ShellStep::Pending);
    assert_eq!(shell_step(Some(&ShellPane { last_code: Some(3), ..running.clone() })), ShellStep::Done(Some(3)));
    assert_eq!(shell_step(Some(&ShellPane { state: "exited".into(), last_code: None })), ShellStep::Done(None));
}

#[test]
fn checkpoints_fire_on_status_edges_only() {
    let t = |status: &str, cwd: Option<&str>| TermStatus { id: "t1".into(), cwd: cwd.map(String::from), status: status.into() };
    let mut e = CheckpointEdges::new();
    assert!(e.step(&[t("idle", Some("/r"))]).is_empty());
    let before = e.step(&[t("working", Some("/r"))]);
    assert_eq!(before.len(), 1);
    assert_eq!(before[0].phase, CpPhase::Before);
    assert!(e.step(&[t("working", Some("/r"))]).is_empty());
    let after = e.step(&[t("waiting", Some("/r"))]);
    assert_eq!(after[0].phase, CpPhase::After);
    assert!(e.step(&[t("idle", Some("/r"))]).is_empty());
    assert!(e.step(&[t("working", None)]).is_empty());
    assert!(e.step(&[t("error", Some("/r"))]).is_empty());
}

#[test]
fn dirs_compare_by_whole_components_and_slash_style() {
    assert_eq!(dir_key("C:/W/Proj//"), "c:\\w\\proj");
    assert!(is_inside("c:/w/proj/sub", "C:\\W\\Proj"));
    assert!(!is_inside("C:\\w\\proj2", "C:\\w\\proj"));
    assert!(!is_inside("C:\\w", ""));
    assert_eq!(join_setup(&["a".into(), "b".into()], true), "a; if ($?) { b }");
}

#[test]
fn parse_comments_defaults_side_to_new() {
    let list = parse_comments(Some(r#"[{"id":"a","path":"p","text":"t","from":2,"to":1}]"#));
    assert_eq!((list[0].from, list[0].to, list[0].side), (1, 2, CommentSide::New));
}
