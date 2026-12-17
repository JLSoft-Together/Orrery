use gpui::{AppContext, Entity, IntoElement, TestAppContext, VisualTestContext, point, px, size};
use orrery_win::boot::args::StartOpts;
use orrery_win::term::TerminalView;
use orrery_win::window::main_win::install_globals;
use std::time::Instant;

fn setup(cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    cx.add_empty_window()
}

fn draw(view: &Entity<TerminalView>, cx: &mut VisualTestContext) {
    let v = view.clone();
    cx.draw(point(px(0.0), px(0.0)), size(px(1200.0), px(800.0)), move |_, _| v.into_any_element());
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2]
}

#[gpui::test]
fn typing_frames_stay_cheap(cx: &mut TestAppContext) {
    let cx = setup(cx);
    let lines: String = (0..3000).map(|i| format!("\x1b[3{}m{i:05}\x1b[0m {} Đường dẫn ổ ắ ữ\r\n", i % 8, "x".repeat(i % 60))).collect();
    let view = cx.new(|cx| TerminalView::fixture(lines.as_bytes(), 120, 40, true, cx));
    draw(&view, cx);
    let mut typed = Vec::with_capacity(200);
    for i in 0..200 {
        let ch = [b'a' + (i % 26) as u8];
        view.update(cx, |v, _| {
            v.session().expect("session").model().feed(&ch);
        });
        let t = Instant::now();
        draw(&view, cx);
        typed.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    let mut scrolled = Vec::with_capacity(60);
    for i in 0..60 {
        view.update(cx, |v, _| {
            v.session().expect("session").model().feed(format!("\r\nnew line {i} ắ ợ ữ Đ\r\n").as_bytes());
        });
        let t = Instant::now();
        draw(&view, cx);
        scrolled.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    let (ty, sc) = (median(typed), median(scrolled));
    eprintln!("op5 term typing frame median {ty:.3} ms, new line frame median {sc:.3} ms");
    assert!(ty < 50.0 && sc < 50.0, "{ty:.2} {sc:.2}");
}

#[test]
fn saved_terminal_size_survives_and_new_files_get_14() {
    use orrery_win::vm::prefs::{FONT_DEFAULT, Prefs};
    let saved: Prefs = serde_json::from_str(r#"{"term_font":13,"theme":"galaxy"}"#).expect("prefs");
    assert_eq!(saved.term_font, 13);
    let fresh: Prefs = serde_json::from_str("{}").expect("prefs");
    assert_eq!((fresh.term_font, FONT_DEFAULT), (14, 14));
    assert_eq!(Prefs::default().term_font, 14);
    let back: Prefs = serde_json::from_str(&serde_json::to_string(&saved).expect("json")).expect("prefs");
    assert_eq!(back.term_font, 13);
}

#[test]
fn new_terminals_start_with_a_blinking_block_cursor() {
    use alacritty_terminal::vte::ansi::CursorShape;
    let s = orrery_win::term::TermSession::bytes(b"$ ", 20, 3);
    let c = s.model().term().cursor_style();
    assert_eq!((c.shape, c.blinking), (CursorShape::Block, true));
}
