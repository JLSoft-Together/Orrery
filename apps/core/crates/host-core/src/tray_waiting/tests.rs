use super::*;
use serde_json::json;

fn rows(n: usize) -> Value {
    let list: Vec<Value> = (0..n).map(|i| json!({ "id": format!("t{i}"), "agent": "Claude", "project": "alpha", "question": "Run it?" })).collect();
    json!({ "total": n, "rows": list })
}

#[test]
fn keeps_at_most_eight_rows_and_the_real_total() {
    let w = parse(&rows(11));
    assert_eq!(w.rows.len(), MAX_ROWS);
    assert_eq!(w.total, 11);
    assert_eq!(w.rows[0].id, "t0");
}

#[test]
fn cuts_long_text_to_sixty_chars_and_joins_lines() {
    let w = parse(&json!({ "rows": [{ "id": "a", "question": format!("{}\nmore", "x".repeat(100)) }] }));
    assert_eq!(w.rows[0].question.chars().count(), MAX_TEXT);
    assert!(w.rows[0].question.ends_with('…'));
    assert!(!w.rows[0].question.contains('\n'));
    assert_eq!(clip("short  text", MAX_TEXT), "short text");
}

#[test]
fn counts_characters_not_bytes() {
    let w = parse(&json!({ "rows": [{ "id": "a", "question": "ế".repeat(80) }] }));
    assert_eq!(w.rows[0].question.chars().count(), MAX_TEXT);
}

#[test]
fn drops_rows_without_id_and_duplicates_and_junk_input() {
    let w = parse(&json!({ "rows": [{ "agent": "x" }, { "id": "" }, { "id": "a" }, { "id": "a" }, 5, null] }));
    assert_eq!(w.rows.len(), 1);
    assert_eq!(w.total, 1);
    assert_eq!(parse(&Value::Null), Waiting::default());
    assert_eq!(parse(&json!({ "rows": "no" })), Waiting::default());
}

#[test]
fn labels_join_what_is_present() {
    let full = Row { id: "a".into(), agent: "Claude".into(), project: "alpha".into(), question: "Run it?".into() };
    assert_eq!(row_label(&full), "Claude - alpha: Run it?");
    assert_eq!(row_label(&Row { question: String::new(), ..full.clone() }), "Claude - alpha");
    assert_eq!(row_label(&Row { agent: String::new(), project: String::new(), ..full.clone() }), "Run it?");
    assert_eq!(row_label(&Row { id: "a".into(), ..Row::default() }), "");
}

#[test]
fn menu_ids_round_trip_to_the_terminal() {
    let r = Row { id: "term-9".into(), ..Row::default() };
    assert_eq!(item_id(&r), "wait:term-9");
    assert_eq!(terminal_of(&item_id(&r)), Some("term-9"));
    assert_eq!(terminal_of("open"), None);
    assert_eq!(terminal_of("wait:"), None);
}

#[test]
fn header_carries_the_count() {
    assert_eq!(header("Waiting for you ({n})", 3), "Waiting for you (3)");
}

#[test]
fn running_and_error_counts_are_read_and_capped() {
    let w = parse(&json!({ "rows": [], "running": 3, "errors": 1 }));
    assert_eq!((w.running, w.errors), (3, 1));
    let big = parse(&json!({ "running": 1_000_000, "errors": -2 }));
    assert_eq!((big.running, big.errors), (9999, 0));
    assert_eq!((parse(&Value::Null).running, parse(&Value::Null).errors), (0, 0));
}

#[test]
fn menu_entries_are_a_header_then_the_rows_and_empty_when_nobody_waits() {
    assert!(entries(&Waiting::default(), "Waiting ({n})").is_empty());
    let w = parse(&rows(11));
    let e = entries(&w, "Waiting for you ({n})");
    assert_eq!(e.len(), 1 + MAX_ROWS);
    assert_eq!(e[0], Entry { id: HEAD_ID.into(), label: "Waiting for you (11)".into(), enabled: false });
    assert!(e[1..].iter().all(|x| x.enabled && terminal_of(&x.id).is_some()));
    assert_eq!(e[1].label, "Claude - alpha: Run it?");
}

#[test]
fn set_reports_a_change_only_once() {
    let w = TrayWaiting::default();
    let raw = rows(2);
    assert!(w.set(&raw));
    assert!(!w.set(&raw));
    assert_eq!(w.current().rows.len(), 2);
    assert!(w.set(&rows(3)));
    assert!(w.set(&Value::Null));
    assert_eq!(w.current(), Waiting::default());
}

#[test]
fn opening_a_row_focuses_the_terminal_or_selects_it_on_the_page() {
    use crate::core::ShellKind;
    use crate::testing::{lock, temp_core, FakeUi, FakeWorkspace};
    use std::sync::atomic::Ordering;
    use std::sync::Arc;
    let (core, dir) = temp_core("tray-open");
    let ui = Arc::new(FakeUi::new().with_main(false));
    let workspace = Arc::new(FakeWorkspace::new().online());
    core.attach(ui.clone(), ShellKind::Page(workspace.clone()));
    open(&core, "t9".into());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while ui.emitted().is_empty() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(*lock(&workspace.focused), vec!["t9".to_owned()]);
    assert_eq!(ui.emitted(), vec![(Target::Main, "ccm:select".to_owned(), json!("t9"))]);
    assert_eq!(ui.shown.load(Ordering::SeqCst), 1);
    let _ = std::fs::remove_dir_all(dir);
}
