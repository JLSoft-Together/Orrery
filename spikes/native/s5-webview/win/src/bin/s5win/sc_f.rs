use s5core::batch::{Coalescer, due_events, js_array};
use s5core::stats::{check_sequence, cpu_pct, summarize};
use s5core::verdict::{BridgeMetrics, s5_8};

use crate::ctx::Ctx;
use crate::log::{self, Ev};
use crate::sc_a::TEAL;
use crate::win32::now_ms;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    PollCoalesce,
    FrameCoalesce,
    PerEvent,
}

const FRAME_MS: f64 = 1000.0 / 60.0;

pub async fn sc8(c: &Ctx) {
    let sc = "S5.8";
    c.set_slot_bg(0, TEAL);
    c.win_set_logical(1200.0, 800.0);
    c.sleep(500).await;
    let cur = log::mark();
    let t0 = now_ms();
    c.sh.slots.borrow()[0].eval("window.__s5inv(10000)");
    let done = c.wait(180_000.0, || log::find_page(cur, 0, "inv_done")).await;
    let wall = now_ms() - t0;
    let (mut p50, mut p99) = (9999.0, 9999.0);
    if let Some((_, r)) = done {
        if let Ev::Page(m) = &r.ev {
            let s = summarize(&m.list("lat"));
            p50 = s.p50;
            p99 = s.p99;
            c.row(sc, "10 000 invoke noi tiep (JS -> ipc -> native -> evaluate_script -> JS)", s.p50, "ms p50", &format!("p95 {:.3}, p99 {:.3}, max {:.3}, n={}, tong {:.1} s", s.p95, s.p99, s.max, s.count, wall / 1000.0));
        }
    } else {
        c.text_row(sc, "10 000 invoke", "het gio", "");
    }
    let (mut lost, mut ooo, mut cpu200) = (usize::MAX, usize::MAX, 100.0);
    let runs = [
        (true, "2000 ev/s gom 60/s (vong 1 ms)", 2000.0, Mode::PollCoalesce),
        (true, "2000 ev/s moi event 1 evaluate_script", 2000.0, Mode::PerEvent),
        (true, "200 ev/s gom 60/s (vong 1 ms)", 200.0, Mode::PollCoalesce),
        (true, "200 ev/s moi event 1 evaluate_script", 200.0, Mode::PerEvent),
        (false, "2000 ev/s gom theo frame", 2000.0, Mode::FrameCoalesce),
        (false, "200 ev/s gom 60/s (vong 1 ms)", 200.0, Mode::PollCoalesce),
        (false, "200 ev/s gom theo frame", 200.0, Mode::FrameCoalesce),
    ];
    for anim in [true, false] {
        c.sh.slots.borrow()[0].eval(&format!("window.__s5anim({anim})"));
        c.sleep(500).await;
        let page = if anim { "trang chay canvas rAF" } else { "trang tinh" };
        let (ih, iw) = idle(c).await;
        c.row(sc, &format!("khong event 10 s ({page})"), ih + iw, "% 1 nhan", &format!("host {ih:.1}% + WebView2 {iw:.1}%: nen de tru"));
        for (a, label, rate, mode) in runs {
            if a != anim {
                continue;
            }
            let (l, o, h, w) = events(c, rate, mode).await;
            c.row(sc, &format!("{label} 10 s ({page})"), l as f64, "event mat", &format!("sai thu tu {o}, CPU host {h:.1}% + WebView2 {w:.1}% = {:.1}% (1 nhan), tru nen {:.1}%", h + w, h + w - ih - iw));
            if rate == 2000.0 && mode != Mode::PerEvent && !anim {
                lost = l;
                ooo = o;
            }
            if rate == 200.0 && mode == Mode::FrameCoalesce {
                cpu200 = h + w;
            }
        }
    }
    c.sh.slots.borrow()[0].eval("window.__s5anim(true)");
    let m = BridgeMetrics { p50_ms: p50, p99_ms: p99, lost, out_of_order: ooo, cpu_200_pct: cpu200 };
    c.verdict(sc, &s5_8(&m));
}

async fn idle(c: &Ctx) -> (f64, f64) {
    let (h0, w0) = c.slots_cpu_ms();
    let t0 = now_ms();
    c.sleep(10_000).await;
    let wall = now_ms() - t0;
    let (h1, w1) = c.slots_cpu_ms();
    (cpu_pct(h1 - h0, wall), cpu_pct(w1 - w0, wall))
}

fn send(c: &Ctx, seqs: &[u64]) {
    if !seqs.is_empty() {
        c.sh.slots.borrow()[0].eval(&format!("window.__s5ev({})", js_array(seqs)));
    }
}

async fn events(c: &Ctx, rate: f64, mode: Mode) -> (usize, usize, f64, f64) {
    c.sh.slots.borrow()[0].eval("window.__s5evreset()");
    c.sleep(200).await;
    let cur = log::mark();
    let (cpu0, w0) = c.slots_cpu_ms();
    let t0 = now_ms();
    let mut co = Coalescer::new(FRAME_MS);
    let mut last = 0.0;
    let mut total = 0u64;
    let mut next = FRAME_MS;
    while now_ms() - t0 < 10_000.0 {
        if mode == Mode::FrameCoalesce {
            let wait = (next - (now_ms() - t0)).max(1.0);
            c.sleep(wait as u64).await;
            let el = now_ms() - t0;
            let batch: Vec<u64> = due_events(rate, last, el).collect();
            total = batch.last().map(|s| s + 1).unwrap_or(total);
            send(c, &batch);
            last = el;
            next = if el > next + FRAME_MS { el + FRAME_MS } else { next + FRAME_MS };
            continue;
        }
        let el = now_ms() - t0;
        for seq in due_events(rate, last, el) {
            total = seq + 1;
            match mode {
                Mode::PollCoalesce => {
                    if let Some(b) = co.push(el, seq) {
                        send(c, &b);
                    }
                }
                _ => send(c, &[seq]),
            }
        }
        last = el;
        c.sleep(1).await;
    }
    let wall = now_ms() - t0;
    let (cpu1, w1) = c.slots_cpu_ms();
    send(c, &co.drain());
    c.sleep(300).await;
    c.sh.slots.borrow()[0].eval("window.__s5evend()");
    let got = c.wait(10_000.0, || log::find_page(cur, 0, "ev_res")).await;
    let seqs: Vec<u64> = match got {
        Some((_, r)) => match &r.ev {
            Ev::Page(m) => m.list("seqs").into_iter().map(|x| x as u64).collect(),
            _ => Vec::new(),
        },
        None => Vec::new(),
    };
    let rep = check_sequence(&seqs, total);
    (rep.lost, rep.out_of_order, cpu_pct(cpu1 - cpu0, wall), cpu_pct(w1 - w0, wall))
}
