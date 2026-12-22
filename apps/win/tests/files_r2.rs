use super::files_w5_kit;

use files_w5_kit::*;
use gpui::TestAppContext;
use orrery_win::features::files::EditNote;
use orrery_win::vm::explorer_tabs::ExplorerTab;
use orrery_win::vm::prefs_store;
use std::sync::Arc;
use std::time::Duration;

#[gpui::test]
fn f12_searches_the_declaration_and_shift_f12_the_whole_word(cx: &mut TestAppContext) {
    let (_disk, view, cx) = world(cx);
    start_edit(&view, cx);
    cx.simulate_keystrokes("f12");
    cx.run_until_parked();
    let (tab, text, regex, word) = view.read_with(cx, |v, _| (v.tab(), v.search_model().text.clone(), v.search_model().opts.regex, v.search_model().opts.word));
    assert_eq!(tab, ExplorerTab::Search);
    assert_eq!(text, core_vm::editor::outline::declaration_query("pub"));
    assert!(regex && !word);
    cx.simulate_keystrokes("shift-f12");
    cx.run_until_parked();
    let (text, regex, word) = view.read_with(cx, |v, _| (v.search_model().text.clone(), v.search_model().opts.regex, v.search_model().opts.word));
    assert_eq!(text, "pub");
    assert!(!regex && word);
    assert!(view.read_with(cx, |v, _| v.is_editing()));
}

#[gpui::test]
fn f12_without_a_word_under_the_caret_shows_a_note(cx: &mut TestAppContext) {
    let (_disk, view, cx) = world(cx);
    start_edit(&view, cx);
    cx.simulate_keystrokes("end f12");
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.edit_note().cloned()), Some(EditNote::Failed("files.goto.noWord")));
    assert_eq!(view.read_with(cx, |v, _| v.tab()), ExplorerTab::Files);
}

#[gpui::test]
fn markdown_split_preview_follows_the_buffer(cx: &mut TestAppContext) {
    let disk = Arc::new(Disk::default());
    disk.put("/r/n.md", "# a\n");
    let (view, cx) = setup(&disk, cx);
    view.update(cx, |v, cx| v.open_file("/r/n.md", None, cx));
    cx.run_until_parked();
    assert!(!view.read_with(cx, |v, _| v.split_supported()));
    start_edit(&view, cx);
    assert!(view.read_with(cx, |v, _| v.split_supported() && !v.split_open()));
    view.update(cx, |v, cx| v.toggle_split(cx));
    paint(cx);
    assert!(view.read_with(cx, |v, _| v.split_open()));
    assert_eq!(view.read_with(cx, |v, _| v.md_block_count()), 1);
    type_text(&view, "para\n\n", cx);
    cx.executor().advance_clock(Duration::from_millis(500));
    paint(cx);
    assert_eq!(view.read_with(cx, |v, _| v.md_block_count()), 2);
    assert_eq!(disk.text("/r/n.md").as_deref(), Some("# a\n"));
}

#[gpui::test]
fn http_env_is_remembered_per_folder(cx: &mut TestAppContext) {
    let disk = Arc::new(Disk::default());
    disk.put("/r/api/a.http", "### one\nGET http://a\n\n### two\nGET http://b\n");
    disk.put("/r/api/b.http", "GET http://c\n");
    disk.put("/r/api/http-client.env.json", "{\"dev\": {}, \"prod\": {}}");
    disk.put("/r/other/c.http", "GET http://d\n");
    disk.put("/r/other/http-client.env.json", "{\"dev\": {}, \"prod\": {}}");
    let (view, cx) = setup(&disk, cx);
    view.update(cx, |v, cx| v.open_file("/r/api/a.http", None, cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.toggle_http(cx));
    paint(cx);
    assert_eq!(view.read_with(cx, |v, _| v.http_env().map(str::to_owned)), Some("dev".to_owned()));
    view.update(cx, |v, cx| v.set_http_env(Some("prod".into()), cx));
    assert!(cx.update(|_, cx| prefs_store::get(cx).ccm.values().any(|v| v == "prod")));
    view.update(cx, |v, cx| v.open_file("/r/api/b.http", None, cx));
    paint(cx);
    assert_eq!(view.read_with(cx, |v, _| v.http_env().map(str::to_owned)), Some("prod".to_owned()));
    view.update(cx, |v, cx| v.open_file("/r/other/c.http", None, cx));
    paint(cx);
    assert_eq!(view.read_with(cx, |v, _| v.http_env().map(str::to_owned)), Some("dev".to_owned()));
}

#[gpui::test]
fn http_panel_marks_the_request_under_the_caret(cx: &mut TestAppContext) {
    let disk = Arc::new(Disk::default());
    disk.put("/r/a.http", "### one\nGET http://a\n\n### two\nGET http://b\n");
    let (view, cx) = setup(&disk, cx);
    view.update(cx, |v, cx| v.open_file("/r/a.http", None, cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| v.toggle_http(cx));
    start_edit(&view, cx);
    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.http_at()), Some(0));
    cx.simulate_keystrokes("down down");
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |v, _| v.http_at()), Some(1));
    paint(cx);
}

#[gpui::test]
fn problem_bar_counts_this_files_problems_and_steps_with_f8(cx: &mut TestAppContext) {
    let (_disk, view, cx) = world(cx);
    start_edit(&view, cx);
    let runs: Vec<core_vm::editor::problems::ProblemRun> = serde_json::from_value(serde_json::json!([
        { "label": "cargo", "at": 1.0, "errors": [
            { "file": "/r/a.rs", "line": 2.0, "col": 1.0, "message": "bad", "severity": "error" },
            { "file": "/r/a.rs", "line": 1.0, "col": 1.0, "message": "meh", "severity": "warning" },
            { "file": "/r/b.txt", "line": 1.0, "col": 1.0, "message": "other", "severity": "error" }
        ] }
    ]))
    .unwrap();
    assert_eq!(view.read_with(cx, |v, _| v.problem_summary()), None);
    view.update(cx, |v, cx| v.set_problem_runs(runs, cx));
    paint(cx);
    assert_eq!(view.read_with(cx, |v, _| v.problem_summary()), Some((1, 1)));
    assert!(cx.debug_bounds("files-problems").is_some());
    cx.simulate_keystrokes("f8");
    cx.simulate_keystrokes("shift-f8");
    paint(cx);
    assert!(view.read_with(cx, |v, _| v.is_editing()));
    view.update(cx, |v, cx| v.set_problem_runs(Vec::new(), cx));
    paint(cx);
    assert_eq!(view.read_with(cx, |v, _| v.problem_summary()), None);
    assert!(cx.debug_bounds("files-problems").is_none());
}
