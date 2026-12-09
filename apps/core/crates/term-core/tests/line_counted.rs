use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::Processor;
use term_core::{ModelConfig, ModelEvent, Platform, TermModel};

struct Nop;

impl EventListener for Nop {
    fn send_event(&self, _: Event) {}
}

struct Dim(usize, usize);

impl Dimensions for Dim {
    fn total_lines(&self) -> usize {
        self.1
    }

    fn screen_lines(&self) -> usize {
        self.1
    }

    fn columns(&self) -> usize {
        self.0
    }
}

fn model(cols: u16, rows: u16, scrollback: usize) -> TermModel {
    TermModel::new(ModelConfig { cols, rows, scrollback, platform: Platform::Windows })
}

fn reference_history(cols: usize, rows: usize, data: &[u8]) -> usize {
    let config = Config { scrolling_history: 1_000_000, ..Config::default() };
    let mut term = Term::new(config, &Dim(cols, rows), Nop);
    let mut p: Processor = Processor::new();
    p.advance(&mut term, data);
    term.grid().history_size()
}

fn lines(n: usize) -> Vec<u8> {
    (0..n).flat_map(|i| format!("line {i}\r\n").into_bytes()).collect()
}

#[test]
fn linefeeds_count_each_line_pushed_into_history() {
    let mut m = model(80, 10, 3000);
    m.feed(&lines(25));
    assert_eq!(m.total_scrolled(), 16);
    assert_eq!(m.counted().history_size(), 16);
    assert_eq!(m.oldest_abs(), 0);
}

#[test]
fn count_stays_exact_after_history_saturates() {
    let data = lines(20_000);
    let mut m = model(80, 24, 100);
    for chunk in data.chunks(777) {
        m.feed(chunk);
    }
    assert_eq!(m.total_scrolled() as usize, reference_history(80, 24, &data));
    assert_eq!(m.counted().history_size(), 100);
    assert_eq!(m.oldest_abs(), m.total_scrolled() as i64 - 100);
}

#[test]
fn autowrap_scroll_is_counted() {
    let data = "x".repeat(80 * 30).into_bytes();
    let mut m = model(80, 10, 50);
    m.feed(&data);
    assert_eq!(m.total_scrolled() as usize, reference_history(80, 10, &data));
    assert!(m.total_scrolled() > 0);
}

#[test]
fn mixed_stream_matches_unbounded_reference() {
    let mut data = Vec::new();
    for i in 0..400 {
        data.extend_from_slice(format!("\x1b[3{}mrow {i} {}\x1b[0m\r\n", i % 8, "y".repeat(i % 130)).as_bytes());
        if i % 50 == 7 {
            data.extend_from_slice(b"\x1b[5S\x1b[2L\x1b[3M");
        }
        if i % 90 == 3 {
            data.extend_from_slice(b"\x1b[2J");
        }
    }
    let mut m = model(60, 12, 80);
    for chunk in data.chunks(97) {
        m.feed(chunk);
    }
    assert_eq!(m.total_scrolled() as usize, reference_history(60, 12, &data));
}

#[test]
fn alt_screen_is_not_counted_and_restoring_main_does_not_double_count() {
    let mut m = model(80, 10, 3000);
    m.feed(&lines(30));
    let before = m.total_scrolled();
    m.feed(b"\x1b[?1049h");
    m.feed(&lines(50));
    assert_eq!(m.total_scrolled(), before);
    m.feed(b"\x1b[?1049l");
    assert_eq!(m.total_scrolled(), before);
    m.feed(&lines(3));
    assert_eq!(m.total_scrolled(), before + 3);
}

#[test]
fn scroll_region_not_at_top_does_not_push_history() {
    let mut m = model(80, 10, 3000);
    m.feed(b"\x1b[3;8r\x1b[8;1H");
    m.feed(&lines(20));
    assert_eq!(m.total_scrolled(), 0);
    assert_eq!(m.counted().history_size(), 0);
}

#[test]
fn clear_scrollback_keeps_absolute_numbering() {
    let mut m = model(80, 10, 3000);
    m.feed(&lines(40));
    let scrolled = m.total_scrolled();
    m.feed(b"\x1b[3J");
    assert_eq!(m.total_scrolled(), scrolled);
    assert_eq!(m.counted().history_size(), 0);
    assert_eq!(m.oldest_abs(), scrolled as i64);
    m.feed(&lines(5));
    assert_eq!(m.total_scrolled(), scrolled + 5);
    assert_eq!(m.oldest_abs(), scrolled as i64);
}

#[test]
fn full_reset_then_scrolling_keeps_counting() {
    let mut m = model(80, 10, 20);
    m.feed(&lines(100));
    let scrolled = m.total_scrolled();
    m.feed(b"\x1bc");
    assert_eq!(m.counted().history_size(), 0);
    m.feed(&lines(60));
    assert_eq!(m.total_scrolled(), scrolled + 51);
    assert_eq!(m.counted().history_size(), 20);
}

#[test]
fn anchors_are_stable_until_they_leave_scrollback() {
    let mut m = model(80, 5, 30);
    m.feed(b"anchor\r\n");
    let abs = m.counted().abs_of(alacritty_terminal::index::Line(0));
    assert_eq!(m.line_text(abs).as_deref(), Some("anchor"));
    m.feed(&lines(20));
    assert_eq!(m.line_text(abs).as_deref(), Some("anchor"));
    assert!(!m.is_lost(abs));
    m.feed(&lines(40));
    assert!(m.is_lost(abs));
    assert_eq!(m.line_text(abs), None);
}

#[test]
fn resize_does_not_count_reflow_as_scroll() {
    let mut m = model(120, 10, 3000);
    m.feed(&lines(30));
    let scrolled = m.total_scrolled();
    m.resize(60, 10);
    assert_eq!(m.total_scrolled(), scrolled);
    m.feed(&lines(2));
    assert_eq!(m.total_scrolled(), scrolled + 2);
}

#[test]
fn queries_are_answered_on_windows_and_dropped_on_mac() {
    let mut win = model(80, 10, 100);
    win.feed(b"\x1b[c");
    assert!(win.take_events().iter().any(|e| matches!(e, ModelEvent::PtyWrite(b) if b.starts_with(b"\x1b[?"))));
    let mut mac = TermModel::new(ModelConfig { cols: 80, rows: 10, scrollback: 100, platform: Platform::Mac });
    mac.feed(b"\x1b[c\x1b[6n");
    assert!(mac.take_events().is_empty());
}

#[test]
fn title_bell_and_clipboard_become_events() {
    let mut m = model(80, 10, 100);
    m.feed(b"\x1b]0;hello\x07\x07\x1b]52;c;aGk=\x07");
    let ev = m.take_events();
    assert!(ev.contains(&ModelEvent::Title(Some("hello".into()))));
    assert!(ev.contains(&ModelEvent::Bell));
    assert!(ev.contains(&ModelEvent::Clipboard("hi".into())));
    assert!(m.take_events().is_empty());
}

#[test]
fn utf8_cut_between_chunks_loses_no_bytes() {
    let data = "caf\u{e9} \u{1f600} \u{4f60}\u{597d} caf\u{e9} \u{1f600}\r\n".as_bytes();
    let mut whole = model(40, 3, 10);
    whole.feed(data);
    for step in 1..9 {
        let mut split = model(40, 3, 10);
        for chunk in data.chunks(step) {
            split.feed(chunk);
        }
        assert_eq!(split.screen_text(), whole.screen_text(), "step {step}");
    }
    assert_eq!(whole.screen_text(), "caf\u{e9} \u{1f600} \u{4f60}\u{597d} caf\u{e9} \u{1f600}");
}
