use s5core::batch::{Coalescer, due_events, js_array};
use s5core::stats::{check_sequence, cpu_pct, summarize};
use s5core::verdict::{BridgeMetrics, s5_8};

use crate::ctx::Ctx;
use crate::log::{self, Ev};
use crate::sc_a::TEAL;
use crate::win32::now_ms;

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
    for (label, rate, coalesce) in [
        ("2000 ev/s gom 60/s", 2000.0, true),
        ("2000 ev/s moi event 1 evaluate_script", 2000.0, false),
        ("200 ev/s gom 60/s", 200.0, true),
        ("200 ev/s moi event 1 evaluate_script", 200.0, false),
    ] {
        let (l, o, h, w) = events(c, rate, coalesce).await;
        c.row(sc, &format!("{label} 10 s"), l as f64, "event mat", &format!("sai thu tu {o}, CPU host {h:.1}% + WebView2 {w:.1}% (1 nhan)"));
        if rate == 2000.0 && coalesce {
            lost = l;
            ooo = o;
        }
        if rate == 200.0 && coalesce {
            cpu200 = h + w;
        }
    }
    let m = BridgeMetrics { p50_ms: p50, p99_ms: p99, lost, out_of_order: ooo, cpu_200_pct: cpu200 };
    c.verdict(sc, &s5_8(&m));
}

async fn events(c: &Ctx, rate: f64, coalesce: bool) -> (usize, usize, f64, f64) {
    c.sh.slots.borrow()[0].eval("window.__s5evreset()");
    c.sleep(200).await;
    let cur = log::mark();
    let (cpu0, w0) = c.slots_cpu_ms();
    let t0 = now_ms();
    let mut co = Coalescer::new(1000.0 / 60.0);
    let mut last = 0.0;
    let mut total = 0u64;
    while now_ms() - t0 < 10_000.0 {
        let el = now_ms() - t0;
        for seq in due_events(rate, last, el) {
            total = seq + 1;
            if coalesce {
                if let Some(b) = co.push(el, seq) {
                    c.sh.slots.borrow()[0].eval(&format!("window.__s5ev({})", js_array(&b)));
                }
            } else {
                c.sh.slots.borrow()[0].eval(&format!("window.__s5ev([{seq}])"));
            }
        }
        last = el;
        c.sleep(1).await;
    }
    let wall = now_ms() - t0;
    let (cpu1, w1) = c.slots_cpu_ms();
    let rest = co.drain();
    if !rest.is_empty() {
        c.sh.slots.borrow()[0].eval(&format!("window.__s5ev({})", js_array(&rest)));
    }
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
