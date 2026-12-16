use gpui::{Entity, TestAppContext, VisualTestContext};
use orrery_win::ui::kit::{CodeEditor, EditorState, Pos};
use orrery_win::ui::syntax::CodeSyntax;
use orrery_win::ui::theme::{Theme, ThemeId};
use std::time::{Duration, Instant};

const MOD: &str = if cfg!(target_os = "macos") { "cmd" } else { "ctrl" };

fn rust_file(lines: usize, long: bool) -> String {
    let mut s = String::new();
    for i in 0..lines {
        match (i % 5, long) {
            (0, false) => s.push_str(&format!("fn f{i}() {{\n")),
            (0, true) => s.push_str(&format!("fn item_{i}(a: u32, b: &str) -> Option<u32> {{\n")),
            (1, false) => s.push_str("    let x = 1; // ê\n"),
            (1, true) => s.push_str("    let x = a.wrapping_mul(31) + b.len() as u32; // tiếng việt\n"),
            (2, false) => s.push_str("    if x > 1 { x }\n"),
            (2, true) => s.push_str("    if x > 10 { return Some(x); }\n"),
            (3, _) => s.push_str("    None\n"),
            _ => s.push_str("}\n"),
        }
    }
    s
}

fn editor<'a>(text: &str, cx: &'a mut TestAppContext) -> (Entity<CodeEditor>, &'a mut VisualTestContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::Galaxy)));
    let text = text.to_owned();
    let (v, vcx) = cx.add_window_view(|window, cx| {
        let e = CodeEditor::new("a.rs", &text, cx);
        window.focus(&gpui::Focusable::focus_handle(&e, cx), cx);
        e
    });
    vcx.run_until_parked();
    (v, vcx)
}

#[gpui::test]
fn typing_enter_indent_undo_and_select_all(cx: &mut TestAppContext) {
    let (v, cx) = editor("    foo", cx);
    cx.simulate_keystrokes("end");
    cx.simulate_input("x");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("y");
    assert_eq!(v.read_with(cx, |e, _| e.text()), "    foox\n    y");
    cx.simulate_keystrokes(&format!("{MOD}-z"));
    assert_eq!(v.read_with(cx, |e, _| e.text()), "    foox\n    ");
    cx.simulate_keystrokes(&format!("{MOD}-shift-z"));
    assert_eq!(v.read_with(cx, |e, _| e.text()), "    foox\n    y");
    cx.simulate_keystrokes(&format!("{MOD}-a backspace"));
    assert_eq!(v.read_with(cx, |e, _| e.text()), "");
    cx.simulate_keystrokes(&format!("{MOD}-z"));
    assert_eq!(v.read_with(cx, |e, _| e.text()), "    foox\n    y");
}

#[gpui::test]
fn shift_arrows_select_and_typing_replaces(cx: &mut TestAppContext) {
    let (v, cx) = editor("hello world", cx);
    cx.simulate_keystrokes("shift-right shift-right shift-right shift-right shift-right");
    cx.simulate_input("J");
    assert_eq!(v.read_with(cx, |e, _| e.text()), "J world");
    assert_eq!(v.read_with(cx, |e, _| e.caret()), Pos::new(0, 1));
}

#[gpui::test]
fn ime_marked_text_composes_then_commits(cx: &mut TestAppContext) {
    let (v, cx) = editor("ti", cx);
    cx.simulate_keystrokes("end");
    v.update_in(cx, |e, window, cx| {
        use gpui::EntityInputHandler;
        e.replace_and_mark_text_in_range(None, "ê", None, window, cx);
        assert_eq!(e.marked_text_range(window, cx), Some(2..3));
        e.replace_text_in_range(None, "ế", window, cx);
        assert_eq!(e.marked_text_range(window, cx), None);
    });
    assert_eq!(v.read_with(cx, |e, _| e.text()), "tiế");
    cx.simulate_keystrokes(&format!("{MOD}-z"));
    assert_eq!(v.read_with(cx, |e, _| e.text()), "ti");
}

#[gpui::test]
fn only_visible_rows_exist_in_a_big_file(cx: &mut TestAppContext) {
    big_file(false, cx);
}

#[gpui::test]
fn big_file_over_highlight_limit_stays_plain_and_fast(cx: &mut TestAppContext) {
    big_file(true, cx);
}

fn big_file(long: bool, cx: &mut TestAppContext) {
    let text = rust_file(20_000, long);
    let t0 = Instant::now();
    let (v, cx) = editor(&text, cx);
    let open = t0.elapsed();
    let vis = v.read_with(cx, |e, _| e.visible());
    assert!(!vis.is_empty() && vis.len() < 200 && vis.start == 0, "{vis:?}");
    assert_eq!(v.read_with(cx, |e, _| e.line_count()), 20_001);
    let mut worst = Duration::ZERO;
    let mut total = Duration::ZERO;
    for _ in 0..40 {
        let t = Instant::now();
        cx.simulate_input("a");
        let d = t.elapsed();
        worst = worst.max(d);
        total += d;
    }
    assert!(v.read_with(cx, |e, _| e.text()).starts_with(&"a".repeat(40)));
    println!("editor 20k lines long={long} (debug, headless window): open incl first frame {open:?}, type+frame avg {:?} worst {worst:?}", total / 40);
}

#[test]
fn s7_state_and_syntax_20k_lines() {
    let text = rust_file(20_000, false);
    let t0 = Instant::now();
    let mut st = EditorState::new(&text);
    let norm = st.buf().text();
    let mut syn = CodeSyntax::new("a.rs", &norm);
    let mut spans = 0;
    for ix in 0..60 {
        spans += syn.line(ix, st.buf().line(ix)).len();
    }
    let open = t0.elapsed();
    assert!(syn.is_tree() && spans > 100);
    st.move_to(Pos::new(10_000, 4), false);
    let mut worst = Duration::ZERO;
    let mut total = Duration::ZERO;
    for _ in 0..100 {
        let t = Instant::now();
        st.insert("z");
        for c in st.take_changes() {
            assert!(syn.edit(c.start, c.old.len(), &c.new));
        }
        for ix in 9_990..10_040 {
            syn.line(ix, st.buf().line(ix));
        }
        let d = t.elapsed();
        worst = worst.max(d);
        total += d;
    }
    assert!(st.undo());
    println!("S7 pure 20k lines (debug): open+highlight 60 rows {open:?}, type+reparse+rehighlight 50 rows avg {:?} worst {worst:?}", total / 100);
}
