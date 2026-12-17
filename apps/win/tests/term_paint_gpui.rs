use gpui::{AppContext, Entity, Hsla, IntoElement, TestAppContext, VisualTestContext, point, px, size};
use orrery_win::boot::args::StartOpts;
use orrery_win::term::TerminalView;
use orrery_win::ui::theme::{hsla, theme};
use orrery_win::window::main_win::install_globals;
use std::time::Instant;

fn setup(cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    cx.add_empty_window()
}

fn draw(view: &Entity<TerminalView>, cx: &mut VisualTestContext) {
    let v = view.clone();
    cx.draw(point(px(0.0), px(0.0)), size(px(900.0), px(600.0)), move |_, _| v.into_any_element());
}

fn quads_of(cx: &mut VisualTestContext, color: Hsla) -> usize {
    cx.update(|window, _| window.painted_quads().iter().filter(|q| q.background.as_solid() == Some(color)).count())
}

#[gpui::test]
fn first_frame_shapes_rows_then_reuses_cache(cx: &mut TestAppContext) {
    let cx = setup(cx);
    let lines: String = (0..20).map(|i| format!("line {i} \x1b[31mred\x1b[0m \x1b[1;32mbold\x1b[0m\r\n")).collect();
    let view = cx.new(|cx| TerminalView::fixture(lines.as_bytes(), 80, 24, true, cx));
    draw(&view, cx);
    let first = view.read_with(cx, |v, _| v.paint_stats());
    assert_eq!(first.hashed, 24);
    assert!(first.shaped >= 20, "{first:?}");
    draw(&view, cx);
    let idle = view.read_with(cx, |v, _| v.paint_stats());
    assert_eq!(idle.shaped, 0, "{idle:?}");
    assert!(idle.hashed <= 2, "only cursor rows rehash when idle: {idle:?}");
    view.update(cx, |v, _| {
        v.session().expect("session").model().feed(b"one more\r\n");
    });
    draw(&view, cx);
    let after = view.read_with(cx, |v, _| v.paint_stats());
    assert!(after.shaped <= 2, "{after:?}");
    assert!(after.cached <= 2000);
}

#[gpui::test]
fn scrolling_back_reuses_shaped_lines(cx: &mut TestAppContext) {
    let cx = setup(cx);
    let lines: String = (0..200).map(|i| format!("row {i:04} some text\r\n")).collect();
    let view = cx.new(|cx| TerminalView::fixture(lines.as_bytes(), 60, 20, false, cx));
    draw(&view, cx);
    view.update(cx, |v, _| v.session().expect("s").model().term_mut().scroll_display(alacritty_terminal::grid::Scroll::Delta(1)));
    draw(&view, cx);
    let st = view.read_with(cx, |v, _| v.paint_stats());
    assert_eq!(st.hashed, 20, "scroll is full damage");
    assert_eq!(st.shaped, 1, "only the new top row is shaped: {st:?}");
}

#[gpui::test]
fn cursor_hidden_by_decset_and_shown_otherwise(cx: &mut TestAppContext) {
    let cx = setup(cx);
    let cursor = cx.update(|_, cx| hsla(theme(cx).term.cursor.opaque()));
    let shown = cx.new(|cx| TerminalView::fixture(b"$ ", 40, 5, true, cx));
    draw(&shown, cx);
    assert!(quads_of(cx, cursor) >= 1, "cursor painted");
    let hidden = cx.new(|cx| TerminalView::fixture(b"$ \x1b[?25l", 40, 5, true, cx));
    draw(&hidden, cx);
    assert_eq!(quads_of(cx, cursor), 0);
}

#[gpui::test]
fn unfocused_cursor_is_hollow_outline(cx: &mut TestAppContext) {
    let cx = setup(cx);
    let cursor = cx.update(|_, cx| hsla(theme(cx).term.cursor.opaque()));
    let view = cx.new(|cx| TerminalView::fixture(b"\x1b[1 q$ ", 40, 5, true, cx));
    draw(&view, cx);
    assert_eq!(quads_of(cx, cursor), 4, "unfocused block is drawn as 4 edges");
}

#[gpui::test]
fn backgrounds_merge_into_runs(cx: &mut TestAppContext) {
    let cx = setup(cx);
    let view = cx.new(|cx| TerminalView::fixture(b"\x1b[44m          \x1b[0m  \x1b[41mab\x1b[42mcd\x1b[0m", 40, 3, false, cx));
    draw(&view, cx);
    let blue = cx.update(|_, cx| {
        let p = theme(cx).term.clone();
        hsla(p.ansi[4])
    });
    let n = cx.update(|window, _| window.painted_quads().iter().filter(|q| q.background.as_solid() == Some(blue)).count());
    assert_eq!(n, 1, "10 blue cells are one quad");
}

#[gpui::test]
fn theme_change_clears_cache_and_reshapes(cx: &mut TestAppContext) {
    let cx = setup(cx);
    let view = cx.new(|cx| TerminalView::fixture(b"\x1b[31mred\x1b[0m\r\nplain", 40, 4, false, cx));
    draw(&view, cx);
    let before = cx.update(|_, cx| theme(cx).term.clone());
    for id in [orrery_win::ui::theme::ThemeId::OrreryLight, orrery_win::ui::theme::ThemeId::Galaxy] {
        cx.update(|_, cx| orrery_win::ui::theme::set_theme(id, cx));
        if cx.update(|_, cx| theme(cx).term.clone()) != before {
            break;
        }
    }
    assert_ne!(cx.update(|_, cx| theme(cx).term.clone()), before);
    draw(&view, cx);
    let st = view.read_with(cx, |v, _| v.paint_stats());
    assert!(st.shaped >= 2, "{st:?}");
}

#[gpui::test]
fn many_frames_stay_cheap(cx: &mut TestAppContext) {
    let cx = setup(cx);
    let lines: String = (0..3000).map(|i| format!("\x1b[3{}m{i:05}\x1b[0m {}\r\n", i % 8, "x".repeat(i % 70))).collect();
    let view = cx.new(|cx| TerminalView::fixture(lines.as_bytes(), 120, 40, true, cx));
    draw(&view, cx);
    let t = Instant::now();
    for _ in 0..60 {
        draw(&view, cx);
    }
    let per = t.elapsed().as_secs_f64() * 1000.0 / 60.0;
    let st = view.read_with(cx, |v, _| v.paint_stats());
    assert_eq!(st.shaped, 0);
    assert!(per < 50.0, "idle frame {per:.2} ms");
    eprintln!("term_paint idle frame {per:.3} ms, cached {}", st.cached);
}

#[gpui::test]
fn scrolled_view_rehashes_everything_when_history_is_full(cx: &mut TestAppContext) {
    let cx = setup(cx);
    let mut model = term_core::TermModel::new(term_core::ModelConfig { scrollback: 5, ..term_core::ModelConfig::new(30, 6) });
    orrery_win::term::session::default_cursor(&mut model, 5);
    let lines: String = (0..3000).map(|i| format!("l{i}\r\n")).collect();
    model.feed(lines.as_bytes());
    let view = cx.new(|cx| TerminalView::with_model(orrery_win::term::TermSession::from_model(model), false, cx));
    view.update(cx, |v, _| v.session().expect("s").model().term_mut().scroll_display(alacritty_terminal::grid::Scroll::Delta(2)));
    draw(&view, cx);
    draw(&view, cx);
    view.update(cx, |v, _| {
        v.session().expect("s").model().feed(b"next\r\n");
    });
    draw(&view, cx);
    let st = view.read_with(cx, |v, _| v.paint_stats());
    assert_eq!(st.hashed, 6, "offset > 0 must rehash all rows: {st:?}");
}

struct NoPty;

impl orrery_win::term::RemotePty for NoPty {
    fn input(&self, _: &[u8]) -> bool {
        true
    }
    fn resize(&self, _: u16, _: u16) {}
    fn close(&self) {}
}

#[gpui::test]
fn two_views_on_one_shared_feed_both_see_new_rows(cx: &mut TestAppContext) {
    let cx = setup(cx);
    let (tx, _rx) = async_channel::bounded(1);
    let feed = orrery_win::term::TermFeed::new(40, 10, tx);
    feed.data(b"a\r\nb\r\n");
    let a = cx.new(|cx| TerminalView::with_model(orrery_win::term::TermSession::remote(&feed, Box::new(NoPty)), false, cx));
    let b = cx.new(|cx| TerminalView::with_model(orrery_win::term::TermSession::remote(&feed, Box::new(NoPty)), false, cx));
    draw(&a, cx);
    draw(&b, cx);
    feed.data(b"c\r\n");
    draw(&a, cx);
    draw(&b, cx);
    let rows = b.read_with(cx, |v, _| v.session().expect("s").model().rows());
    let st = b.read_with(cx, |v, _| v.paint_stats());
    assert_eq!(st.hashed, usize::from(rows), "second view must not trust damage reset by the first: {st:?}");
    assert!(st.shaped >= 1, "{st:?}");
}

#[gpui::test]
fn steady_bar_stays_bar_and_default_is_blinking_block(_cx: &mut TestAppContext) {
    use alacritty_terminal::vte::ansi::CursorShape;
    use orrery_win::term::element::{CursorKind, cursor_kind};
    let s = orrery_win::term::TermSession::bytes(b"$ ", 20, 3);
    let def = s.model().term().cursor_style();
    assert_eq!((def.shape, def.blinking), (CursorShape::Block, true));
    assert_eq!(cursor_kind(def), Some(CursorKind::Block));
    let steady = orrery_win::term::TermSession::bytes(b"\x1b[6 q$ ", 20, 3);
    let st = steady.model().term().cursor_style();
    assert_eq!((st.shape, st.blinking), (CursorShape::Beam, false));
    assert_eq!(cursor_kind(st), Some(CursorKind::Bar));
    let block = orrery_win::term::TermSession::bytes(b"\x1b[2 q$ ", 20, 3);
    assert_eq!(cursor_kind(block.model().term().cursor_style()), Some(CursorKind::Block));
    let reset = orrery_win::term::TermSession::bytes(b"\x1b[6 q\x1b[0 q", 20, 3);
    assert_eq!(cursor_kind(reset.model().term().cursor_style()), Some(CursorKind::Block));
}
