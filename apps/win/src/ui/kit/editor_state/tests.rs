use super::*;

fn typed(s: &mut EditorState, text: &str) {
    for c in text.chars() {
        s.insert(&c.to_string());
    }
}

#[test]
fn typing_run_is_one_undo_group_and_restores_caret() {
    let mut s = EditorState::new("");
    typed(&mut s, "hello");
    assert_eq!(s.buf().text(), "hello");
    assert!(s.undo());
    assert_eq!(s.buf().text(), "");
    assert!(!s.can_undo() && s.can_redo());
    assert!(s.redo());
    assert_eq!(s.buf().text(), "hello");
    assert_eq!(s.sel(), Sel::caret(Pos::new(0, 5)));
}

#[test]
fn moving_caret_splits_groups() {
    let mut s = EditorState::new("");
    typed(&mut s, "ab");
    s.left(false);
    typed(&mut s, "X");
    assert_eq!(s.buf().text(), "aXb");
    s.undo();
    assert_eq!(s.buf().text(), "ab");
    s.undo();
    assert_eq!(s.buf().text(), "");
}

#[test]
fn backspaces_group_and_join_lines() {
    let mut s = EditorState::new("ab\ncd");
    s.doc_end(false);
    for _ in 0..4 {
        assert!(s.backspace());
    }
    assert_eq!(s.buf().text(), "a");
    s.undo();
    assert_eq!(s.buf().text(), "ab\ncd");
    s.doc_start(false);
    assert!(!s.backspace());
}

#[test]
fn enter_keeps_indent_up_to_caret() {
    let mut s = EditorState::new("    foo");
    s.end(false);
    s.newline();
    assert_eq!(s.buf().text(), "    foo\n    ");
    assert_eq!(s.sel().head, Pos::new(1, 4));
    let mut t = EditorState::new("    foo");
    t.move_to(Pos::new(0, 2), false);
    t.newline();
    assert_eq!(t.buf().text(), "  \n    foo");
}

#[test]
fn select_all_cut_and_undo_restores_selection() {
    let mut s = EditorState::new("a\nb");
    s.select_all();
    assert_eq!(s.cut().as_deref(), Some("a\nb"));
    assert_eq!(s.buf().text(), "");
    assert!(s.undo());
    assert_eq!(s.buf().text(), "a\nb");
    assert_eq!(s.selected_text(), "a\nb");
    assert!(s.redo());
    assert_eq!(s.buf().text(), "");
}

#[test]
fn paste_replaces_selection_and_strips_cr() {
    let mut s = EditorState::new("abc");
    s.select_all();
    s.insert("x\r\ny");
    assert_eq!(s.buf().text(), "x\ny");
    assert_eq!(s.sel().head, Pos::new(1, 1));
}

#[test]
fn vertical_keeps_goal_column() {
    let mut s = EditorState::new("abcd\nx\nefgh");
    s.move_to(Pos::new(0, 3), false);
    s.down(false);
    assert_eq!(s.sel().head, Pos::new(1, 1));
    s.down(false);
    assert_eq!(s.sel().head, Pos::new(2, 3));
    s.down(false);
    assert_eq!(s.sel().head, Pos::new(2, 4));
    s.up(true);
    assert_eq!(s.sel().anchor, Pos::new(2, 4));
    assert!(!s.sel().is_empty());
    s.left(false);
    assert_eq!(s.sel(), Sel::caret(Pos::new(1, 1)));
}

#[test]
fn home_toggles_between_indent_and_column_zero() {
    let mut s = EditorState::new("  x");
    s.end(false);
    s.home(false);
    assert_eq!(s.sel().head.col, 2);
    s.home(false);
    assert_eq!(s.sel().head.col, 0);
}

#[test]
fn ime_compose_then_commit_is_one_undo_step() {
    let mut s = EditorState::new("ti");
    s.doc_end(false);
    s.mark(None, "e");
    assert!(s.is_composing());
    assert_eq!(s.marked_utf16(), Some(2..3));
    s.mark(None, "ê");
    assert_eq!(s.buf().text(), "tiê");
    s.commit(None, "ế");
    assert!(!s.is_composing());
    assert_eq!(s.buf().text(), "tiế");
    assert!(s.undo());
    assert_eq!(s.buf().text(), "ti");
    assert!(s.redo());
    assert_eq!(s.buf().text(), "tiế");
}

#[test]
fn ime_mark_replaces_selection_and_unmark_keeps_text() {
    let mut s = EditorState::new("abc");
    s.move_to(Pos::new(0, 0), false);
    s.move_to(Pos::new(0, 2), true);
    s.mark(Some(0..2), "x");
    assert_eq!(s.buf().text(), "xc");
    s.unmark();
    assert_eq!(s.buf().text(), "xc");
    s.undo();
    assert_eq!(s.buf().text(), "abc");
    s.move_to(Pos::new(0, 0), false);
    s.mark(None, "q");
    s.mark(None, "");
    assert!(!s.is_composing());
    assert_eq!(s.buf().text(), "abc");
}

#[test]
fn changes_log_matches_buffer() {
    let mut s = EditorState::new("let x = 1;\nfoo");
    s.move_to(Pos::new(0, 4), false);
    s.insert("y");
    s.newline();
    s.undo();
    let mut text = "let x = 1;\nfoo".to_owned();
    for c in s.take_changes() {
        text.replace_range(c.start..c.start + c.old.len(), &c.new);
    }
    assert_eq!(text, s.buf().text());
    assert!(s.take_changes().is_empty());
}

#[test]
fn utf16_queries() {
    let s = EditorState::new("a😀\nb");
    assert_eq!(s.text_utf16(1..3).0, "😀");
    assert_eq!(s.text_utf16(0..99).1, 0..5);
    assert_eq!(s.selected_utf16().0, 0..0);
}

#[test]
fn word_at_caret_prefers_a_one_line_selection() {
    let mut s = EditorState::new("let foo_bar = 1;\nx");
    s.move_to(Pos::new(0, 6), false);
    assert_eq!(s.word_at_caret().as_deref(), Some("foo_bar"));
    s.move_to(Pos::new(0, 3), false);
    assert_eq!(s.word_at_caret().as_deref(), Some("let"));
    s.move_to(Pos::new(0, 14), false);
    s.move_to(Pos::new(0, 15), true);
    assert_eq!(s.word_at_caret().as_deref(), Some("1"));
    s.move_to(Pos::new(0, 0), false);
    s.move_to(Pos::new(1, 1), true);
    assert_eq!(s.word_at_caret(), None);
    s.move_to(Pos::new(0, 12), false);
    assert_eq!(s.word_at_caret(), None);
}
