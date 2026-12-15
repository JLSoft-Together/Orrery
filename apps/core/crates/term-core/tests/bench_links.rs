use std::time::Instant;

use term_core::links::{link_at, links_on_row};
use term_core::{ModelConfig, Platform, TermModel};

const URL: &str =
    "https://example.com/oauth/authorize?client_id=abcdefghij0123456789&redirect_uri=http%3A%2F%2Flocalhost%3A5555%2Fcallback&state=xyz";

fn screen() -> TermModel {
    let mut m = TermModel::new(ModelConfig { cols: 120, rows: 40, scrollback: 3000, platform: Platform::Windows });
    for i in 0..400 {
        let line = match i % 5 {
            0 => format!("\x1b[32m{i:05}\x1b[0m error at src/features/files/lib/fileLinks.ts:{}:{} in module\r\n", i % 300, i % 80),
            1 => format!("plain output line number {i} with some words, versions 1.2.3 and e.g. prose\r\n"),
            2 => format!("  {}\r\n  {}\r\n", &URL[..118], &URL[118..]),
            3 => format!("\u{2502} C:\\work\\app\\src\\main.ts({},5): error TS2322 \u{2502}\r\n", i),
            _ => format!("see {URL} and ./dist/index.html now\r\n"),
        };
        m.feed(line.as_bytes());
    }
    m
}

#[test]
#[ignore = "bench: cargo test --release -p term-core --test bench_links -- --ignored --nocapture"]
fn hover_one_row() {
    let m = screen();
    let top = m.total_scrolled() as i64;
    let rows: Vec<i64> = (top..top + 40).collect();
    let mut best_mean = f64::MAX;
    let mut worst = 0f64;
    for _ in 0..7 {
        let mut total = 0f64;
        for &abs in &rows {
            let t = Instant::now();
            let n = links_on_row(&m, abs).len();
            let us = t.elapsed().as_secs_f64() * 1e6;
            std::hint::black_box(n);
            total += us;
            worst = worst.max(us);
        }
        best_mean = best_mean.min(total / rows.len() as f64);
    }
    let mut at_total = 0f64;
    let mut hits = 0;
    for &abs in &rows {
        for col in [0u16, 30, 60, 90, 119] {
            let t = Instant::now();
            hits += usize::from(link_at(&m, abs, col).is_some());
            at_total += t.elapsed().as_secs_f64() * 1e6;
        }
    }
    println!("links_on_row  mean {best_mean:8.1} us  worst {worst:8.1} us  (limit 200 us)");
    println!("link_at       mean {:8.1} us  hits {hits}", at_total / (rows.len() * 5) as f64);
}
