use std::time::Instant;

use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::Processor;
use term_core::{LineCounted, ModelConfig, Platform, TermModel};

struct Nop;

impl EventListener for Nop {
    fn send_event(&self, _: Event) {}
}

struct Dim;

impl Dimensions for Dim {
    fn total_lines(&self) -> usize {
        40
    }

    fn screen_lines(&self) -> usize {
        40
    }

    fn columns(&self) -> usize {
        160
    }
}

fn workload() -> Vec<u8> {
    let mut data = Vec::new();
    let mut i = 0usize;
    while data.len() < 16 * 1024 * 1024 {
        match i % 4 {
            0 => data.extend_from_slice(
                format!("\x1b[32m{i:07}\x1b[0m plain log line with some words and a path ./src/main.rs:{}:3\r\n", i % 500).as_bytes(),
            ),
            1 => data.extend_from_slice(
                format!("\x1b[1;34mdir{i}\x1b[0m  \x1b[38;5;{}mfile_{i}.ts\x1b[0m  caf\u{e9} \u{4f60}\u{597d}\r\n", i % 256).as_bytes(),
            ),
            2 => data.extend_from_slice("x".repeat(60 + i % 120).as_bytes()),
            _ => data.extend_from_slice(b"\r\n\x1b[2K\x1b[1m>\x1b[0m done\r\n"),
        }
        i += 1;
    }
    data
}

fn best_ms(mut f: impl FnMut()) -> f64 {
    (0..5)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed().as_secs_f64() * 1000.0
        })
        .fold(f64::MAX, f64::min)
}

#[test]
#[ignore = "bench: cargo test --release -p term-core --test bench -- --ignored --nocapture"]
fn line_counted_overhead_vs_bare_term() {
    let data = workload();
    let chunks: Vec<&[u8]> = data.chunks(65_536).collect();
    let config = || Config { scrolling_history: 3000, ..Config::default() };

    let bare = best_ms(|| {
        let mut term = Term::new(config(), &Dim, Nop);
        let mut p: Processor = Processor::new();
        for c in &chunks {
            p.advance(&mut term, c);
        }
    });
    let counted = best_ms(|| {
        let mut lc = LineCounted::new(term_core::line_counted::Size { cols: 160, rows: 40 }, 3000, Nop);
        let mut p: Processor = Processor::new();
        for c in &chunks {
            p.advance(&mut lc, c);
        }
    });
    let full = best_ms(|| {
        let mut m = TermModel::new(ModelConfig { cols: 160, rows: 40, scrollback: 3000, platform: Platform::Windows });
        for c in &chunks {
            m.feed(c);
        }
    });
    let mb = data.len() as f64 / 1_048_576.0;
    println!("bytes {mb:.1} MiB");
    println!("bare Term        {bare:8.1} ms  {:6.1} MiB/s", mb / bare * 1000.0);
    println!("LineCounted      {counted:8.1} ms  {:6.1} MiB/s  overhead {:+.1}%", mb / counted * 1000.0, (counted / bare - 1.0) * 100.0);
    println!("TermModel (full) {full:8.1} ms  {:6.1} MiB/s  overhead {:+.1}%", mb / full * 1000.0, (full / bare - 1.0) * 100.0);
}
