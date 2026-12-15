use std::fs;

use term_core::bookmarks::{BookmarkJump, TermBookmarks, Toggle};
use term_core::history::finish_plan;
use term_core::marks::{FinishedCommand, JumpTo, RunBlock, ShellMarks};
use term_core::{ModelConfig, Platform, TermModel};

fn model(cols: u16, rows: u16, scrollback: usize) -> TermModel {
    TermModel::new(ModelConfig { cols, rows, scrollback, platform: Platform::Windows })
}

fn fixture(name: &str) -> Vec<u8> {
    fs::read(format!("{}/tests/fixtures/bytes/{name}.bin", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn feed(m: &mut TermModel, marks: &mut ShellMarks, bytes: &[u8], now: u64) -> Vec<FinishedCommand> {
    let at = m.feed(bytes);
    marks.feed(m, &at, now)
}

fn cmd(nonce: &str, prompt: &str, line: &str, out: &str, code: i32) -> String {
    format!(
        "\x1b]633;A\x07{prompt}\x1b]633;B\x07\x1b]633;E;{line};{nonce}\x07{line}\r\n\x1b]633;C\x07{out}\x1b]633;D;{code}\x07"
    )
}

#[test]
fn zsh_fixture_records_one_untrusted_command_with_output() {
    let mut m = model(80, 24, 3000);
    let mut marks = ShellMarks::new();
    marks.attach(Some("n0"), false, 0);
    let done = feed(&mut m, &mut marks, &fixture("zsh-osc633"), 10);
    assert_eq!(done.len(), 1);
    let d = &done[0];
    assert_eq!((d.command.as_str(), d.exit_code, d.trusted, d.line), ("ls -la", 0, false, 0));
    assert_eq!(marks.output_of(&m, d.id), "total 8\ndrwxr-xr-x  3 jin  staff   96 Dec  9 10:00 .");
    assert!(marks.at_prompt());
    assert_eq!(marks.run_block(d.id, true), Some(RunBlock::Untrusted));
    let prompt = marks.agent_prompt(&m, d.id, "~/work").unwrap();
    assert!(prompt.starts_with("Output of `ls -la` (exit 0, 0ms) in ~/work:\n```\ntotal 8\n"), "{prompt}");
}

#[test]
fn inactive_without_nonce_and_in_alt_screen() {
    let mut m = model(80, 24, 3000);
    let mut marks = ShellMarks::new();
    assert!(feed(&mut m, &mut marks, &fixture("cmd-error-exit2"), 0).is_empty());
    assert!(marks.tracker().is_empty());
    marks.attach(Some("n"), false, 0);
    let alt = format!("\x1b[?1049h{}\x1b[?1049l", cmd("n", "$ ", "vim", "", 0));
    assert!(feed(&mut m, &mut marks, alt.as_bytes(), 0).is_empty());
    assert!(marks.tracker().is_empty());
}

#[test]
fn error_fixture_plans_an_error_bookmark() {
    let mut m = model(80, 24, 3000);
    let mut marks = ShellMarks::new();
    marks.attach(Some("n"), false, 0);
    let done = feed(&mut m, &mut marks, &fixture("cmd-error-exit2"), 5);
    assert_eq!(done.len(), 1);
    assert_eq!((done[0].command.as_str(), done[0].exit_code), ("npx tsc", 2));
    let plan = finish_plan(&done[0], true, true);
    assert_eq!(plan.error_bookmark, Some((0, 2)));
    assert!(plan.history.is_none());
    let mut bm = TermBookmarks::new();
    let (line, code) = plan.error_bookmark.unwrap();
    assert!(bm.add_error(line, code).is_some());
    assert_eq!(bm.list().at(0).unwrap().detail, "2");
}

#[test]
fn nonce_makes_a_command_trusted_and_runnable() {
    let mut m = model(80, 24, 3000);
    let mut marks = ShellMarks::new();
    marks.attach(Some("si1"), false, 0);
    feed(&mut m, &mut marks, b"\x1b]633;A\x07$ \x1b]633;B\x07\x1b]633;E;make;si1\x07make\r\n\x1b]633;C\x07", 1000);
    assert!(marks.running_id().is_some());
    let done = feed(&mut m, &mut marks, b"ok\r\n\x1b]633;D;0\x07\x1b]633;A\x07$ \x1b]633;B\x07", 3500);
    assert_eq!((done[0].trusted, done[0].elapsed_ms, done[0].ended_at), (true, 2500, 3500));
    assert_eq!(marks.running_id(), None);
    assert_eq!(marks.run_again(done[0].id, true), Ok(b"make\r".to_vec()));
    assert_eq!(marks.run_again(done[0].id, false), Err(RunBlock::Busy));
    let plan = finish_plan(&done[0], true, true);
    assert_eq!(plan.error_bookmark, None);
    assert_eq!(plan.history.unwrap().cmd, "make");
    let other = b"\x1b]633;E;rm x;bad\x07rm x\r\n\x1b]633;C\x07\x1b]633;D;0\x07";
    let done = feed(&mut m, &mut marks, other, 4000);
    assert!(!done[0].trusted);
}

#[test]
fn typed_text_is_the_fallback_without_e_mark() {
    let mut m = model(20, 10, 3000);
    let mut marks = ShellMarks::new();
    marks.attach(Some("n"), false, 0);
    let long = "echo aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let bytes = format!("\x1b]633;A\x07$ \x1b]633;B\x07{long}\r\n\x1b]633;C\x07out\r\n\x1b]633;D;1\x07");
    let done = feed(&mut m, &mut marks, bytes.as_bytes(), 0);
    assert_eq!(done[0].command, long);
    assert!(!done[0].trusted);
    assert_eq!(marks.output_of(&m, done[0].id), "out");
}

#[test]
fn replay_window_reports_nothing_and_has_no_duration() {
    let mut m = model(80, 24, 3000);
    let mut marks = ShellMarks::new();
    marks.attach(Some("n"), true, 10_000);
    let done = feed(&mut m, &mut marks, cmd("n", "$ ", "ls", "a\r\n", 0).as_bytes(), 11_000);
    assert!(done.is_empty());
    let c = marks.tracker().done().next().unwrap();
    assert_eq!(c.elapsed_ms, None);
    let done = feed(&mut m, &mut marks, cmd("n", "$ ", "ls", "a\r\n", 0).as_bytes(), 11_500);
    assert_eq!(done.len(), 1);
}

#[test]
fn chunking_does_not_change_anchors() {
    let bytes: String = (0..30).map(|i| cmd("n", "$ ", &format!("c{i}"), &format!("o{i}\r\nx\r\n"), i % 3)).collect();
    let mut whole = model(40, 8, 3000);
    let mut a = ShellMarks::new();
    a.attach(Some("n"), false, 0);
    feed(&mut whole, &mut a, bytes.as_bytes(), 0);
    let mut cut = model(40, 8, 3000);
    let mut b = ShellMarks::new();
    b.attach(Some("n"), false, 0);
    for chunk in bytes.as_bytes().chunks(7) {
        feed(&mut cut, &mut b, chunk, 0);
    }
    let lines = |s: &ShellMarks| s.tracker().done().map(|c| (c.prompt, c.start, c.output, c.end, c.command.clone())).collect::<Vec<_>>();
    assert_eq!(lines(&a), lines(&b));
    assert_eq!(a.tracker().len(), 30);
    let last = a.tracker().done().last().unwrap();
    assert_eq!(last.prompt, Some(29 * 3));
    assert_eq!(a.output_of(&whole, last.id), "o29\nx");
}

#[test]
fn anchors_survive_scrollback_cut_and_lost_ones_drop() {
    let mut m = model(40, 5, 80);
    let mut marks = ShellMarks::new();
    let mut bm = TermBookmarks::new();
    marks.attach(Some("n"), false, 0);
    let first = feed(&mut m, &mut marks, cmd("n", "$ ", "one", "1\r\n", 0).as_bytes(), 0);
    assert_eq!(bm.toggle(first[0].line), Toggle::Added(1));
    let filler: String = (0..40).map(|i| format!("f{i}\r\n")).collect();
    m.feed(filler.as_bytes());
    let second = feed(&mut m, &mut marks, cmd("n", "$ ", "two", "2\r\n", 1).as_bytes(), 0);
    assert_eq!(marks.prune(&m), 0);
    assert_eq!(bm.prune(m.oldest_abs()), 0);
    let two = marks.get(second[0].id).unwrap();
    assert_eq!(m.line_text(two.prompt.unwrap()).as_deref(), Some("$ two"));
    assert_eq!(marks.output_of(&m, second[0].id), "2");
    let more: String = (0..60).map(|i| format!("g{i}\r\n")).collect();
    m.feed(more.as_bytes());
    assert!(m.is_lost(first[0].line));
    assert_eq!(marks.prune(&m), 1);
    assert_eq!(marks.take_dropped(), vec![first[0].id]);
    assert_eq!(bm.prune(m.oldest_abs()), 1);
    let two = marks.get(second[0].id).unwrap();
    assert_eq!(m.line_text(two.prompt.unwrap()).as_deref(), Some("$ two"));
}

#[test]
fn jumps_follow_commands_and_bookmarks() {
    let mut m = model(40, 5, 3000);
    let mut marks = ShellMarks::new();
    marks.attach(Some("n"), false, 0);
    assert_eq!(marks.jump(&m, 0, -1), None);
    let bytes: String = (0..3).map(|i| cmd("n", "$ ", &format!("c{i}"), "a\r\nb\r\nc\r\n", 0)).collect();
    feed(&mut m, &mut marks, bytes.as_bytes(), 0);
    let lines: Vec<i64> = marks.tracker().done().map(|c| c.prompt.unwrap()).collect();
    assert_eq!(lines, vec![0, 4, 8]);
    assert_eq!(marks.jump(&m, 6, -1), Some(JumpTo::Line(4)));
    assert_eq!(marks.jump(&m, 6, 1), Some(JumpTo::Line(8)));
    assert_eq!(marks.jump(&m, 8, 1), Some(JumpTo::Bottom));
    assert_eq!(marks.jump(&m, 0, -1), Some(JumpTo::Stay));
    m.feed(b"\x1b[?1049h");
    assert_eq!(marks.jump(&m, 7, -1), None);

    let mut bm = TermBookmarks::new();
    bm.add_server(12, "localhost:5173");
    bm.toggle(3);
    assert_eq!(bm.jump(20, -1, false), Some(BookmarkJump::To { id: 1, line: 12 }));
    bm.note_jump(1, 8);
    assert_eq!(bm.jump(8, -1, false), Some(BookmarkJump::To { id: 2, line: 3 }));
    assert_eq!(bm.jump(0, -1, false), Some(BookmarkJump::NoPrev));
    assert_eq!(bm.jump(20, 1, false), Some(BookmarkJump::NoNext));
    assert_eq!(bm.jump(20, 1, true), None);
    assert_eq!(bm.toggle(3), Toggle::Removed(2));
    bm.clear();
    assert!(bm.list().is_empty());
}

#[test]
fn reset_clears_and_deactivates() {
    let mut m = model(80, 24, 3000);
    let mut marks = ShellMarks::with_max(2);
    marks.attach(Some("n"), false, 0);
    let bytes: String = (0..3).map(|i| cmd("n", "$ ", &format!("c{i}"), "", 0)).collect();
    feed(&mut m, &mut marks, bytes.as_bytes(), 0);
    assert_eq!(marks.tracker().len(), 2);
    assert_eq!(marks.take_dropped(), vec![1]);
    marks.reset();
    assert!(!marks.is_active() && marks.tracker().is_empty() && !marks.at_prompt());
    assert_eq!(marks.take_dropped(), vec![2, 3]);
}
