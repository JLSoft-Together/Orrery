use core_vm::run::crash::LogLine;
use core_vm::run::mcp::{clamp_lines, is_error_line, is_mcp_log_cursor, is_run_live, last_error, log_select, run_phase, BuildError, Failure, LogQuery};

fn line(text: &str, level: Option<&str>) -> LogLine {
    LogLine { stream: "app".into(), text: text.into(), level: level.map(String::from), tag: None, at: 1 }
}

fn lines(n: usize) -> Vec<LogLine> {
    (0..n).map(|i| line(&format!("l{i}"), None)).collect()
}

fn all(_: &str) -> bool {
    true
}

#[test]
fn error_lines_by_level_or_word() {
    assert!(is_error_line(&line("ok", Some("E"))));
    assert!(is_error_line(&line("Build FAILED in 2s", None)));
    assert!(!is_error_line(&line("errors none, failedness", None)));
    assert!(is_error_line(&line("x.error!", None)));
}

#[test]
fn phase_and_live() {
    assert_eq!(run_phase("reloading"), "running");
    assert_eq!(run_phase("failed"), "crashed");
    assert_eq!(run_phase("building"), "starting");
    assert!(is_run_live("stopping"));
    assert!(!is_run_live("failed"));
}

#[test]
fn cursor_shape() {
    assert!(is_mcp_log_cursor("s-1.2.30"));
    assert!(!is_mcp_log_cursor("s1.2"));
    assert!(!is_mcp_log_cursor("s1.2.x"));
    assert!(!is_mcp_log_cursor("s_1.2.3"));
}

#[test]
fn last_error_order() {
    let err = BuildError { file: "a.kt".into(), line: 3, col: 4, message: "bad".into(), severity: "error".into() };
    let fail = Failure { code: "build".into(), detail: Some("exit 1".into()) };
    let l = vec![line("fine", None), line("boom failed", None)];
    assert_eq!(last_error("failed", Some(&fail), std::slice::from_ref(&err), &l).as_deref(), Some("build: exit 1"));
    assert_eq!(last_error("failed", None, &[err], &l).as_deref(), Some("a.kt:3:4 bad"));
    assert_eq!(last_error("failed", None, &[], &l).as_deref(), Some("boom failed"));
    assert_eq!(last_error("running", None, &[], &l), None);
}

#[test]
fn clamps_requested_lines() {
    assert_eq!(clamp_lines(0.0), 1);
    assert_eq!(clamp_lines(f64::NAN), 1);
    assert_eq!(clamp_lines(5.9), 5);
    assert_eq!(clamp_lines(9999.0), 200);
}

#[test]
fn tail_without_cursor() {
    let l = lines(10);
    let q = LogQuery { session_id: "s", epoch: 0, total: 10, since: None, n: 3, errors_only: false };
    let sel = log_select(&l, &q, &all);
    assert_eq!(sel.lines.iter().map(|x| x.text.as_str()).collect::<Vec<_>>(), ["l7", "l8", "l9"]);
    assert_eq!((sel.cursor, sel.reset, sel.truncated), (10, false, false));
}

#[test]
fn pages_from_cursor_and_flags_reset_or_truncated() {
    let l = lines(6);
    let q = |since: &'static str, n| LogQuery { session_id: "s", epoch: 1, total: 106, since: Some(since), n, errors_only: false };
    let sel = log_select(&l, &q("s.1.102", 2), &all);
    assert_eq!(sel.lines.iter().map(|x| x.text.as_str()).collect::<Vec<_>>(), ["l2", "l3"]);
    assert_eq!((sel.cursor, sel.reset, sel.truncated), (104, false, false));
    let sel = log_select(&l, &q("s.1.50", 2), &all);
    assert_eq!((sel.lines[0].text.as_str(), sel.cursor, sel.truncated), ("l0", 102, true));
    let sel = log_select(&l, &q("s.2.104", 10), &all);
    assert!(sel.reset);
    assert_eq!(sel.lines.len(), 6);
    assert_eq!(sel.cursor, 106);
    let sel = log_select(&l, &q("garbage", 10), &all);
    assert!(sel.reset);
    let sel = log_select(&l, &q("s.1.999", 10), &all);
    assert!(sel.reset);
}
