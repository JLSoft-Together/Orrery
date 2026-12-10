use crate::metrics::Csv;
use crate::win::proc_stats;
use alacritty_terminal::event::VoidListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::Processor;
use std::time::Instant;
use term_core::line_counted::{LineCounted, Size};
use term_core::{ModelConfig, TermModel};

const COLS: usize = 160;
const ROWS: usize = 40;

pub fn workload(bytes: usize) -> Vec<u8> {
    let mut data = Vec::with_capacity(bytes + 1024);
    let mut i = 0usize;
    while data.len() < bytes {
        match i % 4 {
            0 => data.extend_from_slice(format!("\x1b[32m{i:07}\x1b[0m plain log line with some words and a path ./src/main.rs:{}:3\r\n", i % 500).as_bytes()),
            1 => data.extend_from_slice(format!("\x1b[1;34mdir{i}\x1b[0m  \x1b[38;5;{}mfile_{i}.ts\x1b[0m  caf\u{e9} \u{4f60}\u{597d}\r\n", i % 256).as_bytes()),
            2 => data.extend_from_slice("x".repeat(60 + i % 120).as_bytes()),
            _ => data.extend_from_slice(b"\r\n\x1b[2K\x1b[1m>\x1b[0m done\r\n"),
        }
        i += 1;
    }
    data
}

fn timed(f: &mut dyn FnMut()) -> f64 {
    let t = Instant::now();
    f();
    t.elapsed().as_secs_f64() * 1000.0
}

pub fn run(csv: &Csv) {
    let data = workload(64 * 1024 * 1024);
    let mb = data.len() as f64 / 1_048_576.0;
    let size = Size { cols: COLS, rows: ROWS };
    let mut raw_f = || {
        let mut term = Term::new(Config { scrolling_history: 3000 + term_core::SLACK_LINES, ..Config::default() }, &size, VoidListener);
        let mut p: Processor = Processor::new();
        for c in data.chunks(65536) {
            p.advance(&mut term, c);
        }
    };
    let mut counted_f = || {
        let mut lc = LineCounted::new(size, 3000, VoidListener);
        let mut p: Processor = Processor::new();
        for c in data.chunks(65536) {
            p.advance(&mut lc, c);
        }
    };
    let mut model_f = || {
        let mut m = TermModel::new(ModelConfig::new(COLS as u16, ROWS as u16));
        for c in data.chunks(65536) {
            m.feed(c);
        }
    };
    let mut listener_f = || {
        let mut lc = LineCounted::new(size, 3000, term_core::listener::Listener::new(term_core::Platform::Windows));
        let mut p: Processor = Processor::new();
        for c in data.chunks(65536) {
            p.advance(&mut lc, c);
        }
    };
    let mut scan_f = || {
        let mut s = term_core::prescan::PreScan::default();
        for c in data.chunks(65536) {
            std::hint::black_box(s.scan(c));
        }
    };
    let (mut raw, mut counted, mut model, mut with_listener, mut scan) = (f64::MAX, f64::MAX, f64::MAX, f64::MAX, f64::MAX);
    for _ in 0..7 {
        raw = raw.min(timed(&mut raw_f));
        counted = counted.min(timed(&mut counted_f));
        model = model.min(timed(&mut model_f));
        with_listener = with_listener.min(timed(&mut listener_f));
        scan = scan.min(timed(&mut scan_f));
    }
    let pct = |v: f64| (v / raw - 1.0) * 100.0;
    let note = format!("{mb:.0} MiB, {COLS}x{ROWS}, min cua 7 vong xen ke, chunk 64 KiB");
    csv.row("8", "advance_raw_alacritty", raw, "ms", "", "", &note);
    csv.row("8", "advance_line_counted", counted, "ms", "", "", &note);
    csv.row("8", "advance_term_model_prescan_plus_line_counted", model, "ms", "", "", &note);
    csv.row("8", "overhead_line_counted_only", pct(counted), "percent", "<=10", if pct(counted) <= 10.0 { "dat" } else { "khong" }, "so voi Term tran cung scrolling_history 3000+2048");
    csv.row("8", "overhead_prescan_plus_line_counted", pct(model), "percent", "<=10", if pct(model) <= 10.0 { "dat" } else { "khong" }, "TermModel.feed day du (prescan OSC + utf8 carry + LineCounted)");
    csv.row("8", "attrib_line_counted_with_listener", with_listener, "ms", "", "", &format!("LineCounted + term_core Listener (Mutex queue) thay VoidListener: {:+.1} percent so voi raw", pct(with_listener)));
    csv.row("8", "attrib_prescan_only", scan, "ms", "", "", &format!("PreScan::scan rieng tren {mb:.0} MiB: {:.1} percent cua raw", scan / raw * 100.0));
    csv.row("8", "throughput_term_model", mb / (model / 1000.0), "MiB/s", "", "", "");
}

pub fn model_ram(csv: &Csv, n: usize) {
    let me = std::process::id();
    let before = proc_stats(me).map(|s| s.private_bytes).unwrap_or(0);
    let data = workload(3 * 1024 * 1024);
    let base = proc_stats(me).map(|s| s.private_bytes).unwrap_or(0);
    let mut models: Vec<TermModel> = (0..n).map(|_| TermModel::new(ModelConfig::new(60, 40))).collect();
    for m in models.iter_mut() {
        for c in data.chunks(65536) {
            m.feed(c);
        }
    }
    let after = proc_stats(me).map(|s| s.private_bytes).unwrap_or(0);
    let per = (after.saturating_sub(base)) as f64 / n as f64 / 1_048_576.0;
    let hist = models[0].term().grid().history_size();
    let pass = if per <= 15.0 { "dat" } else { "khong" };
    csv.row("7", "model_only_ram_per_pane", per, "MiB", "<=15", pass, &format!("TermModel 60x40 scrollback 3000+slack, history {hist} dong, {n} model, khong cache hinh, khong UI; before {} B", before));
    drop(models);
}
