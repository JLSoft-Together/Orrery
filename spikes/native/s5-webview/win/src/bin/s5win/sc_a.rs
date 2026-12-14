use s5core::gaps::gap_report;
use s5core::geom::sine_size;
use s5core::pixels::pixel_stats;
use s5core::stats::{cpu_pct, summarize};
use s5core::verdict::{ResizeMetrics, s5_1};

use crate::ctx::Ctx;
use crate::log;
use crate::win32::{self, now_ms};

pub const TEAL: (u8, u8, u8) = (31, 165, 122);

#[derive(Default)]
pub struct Sampler {
    pub dev: Vec<i32>,
    pub flash: usize,
    pub samples: usize,
}

pub async fn sample(c: &Ctx, sm: &mut Sampler) {
    let exp = c.expected_web().web;
    let Some(act) = c.slot_bounds(0) else { return };
    sm.dev.push(exp.max_deviation(&act));
    let (cw, ch) = win32::client_size(c.hwnd());
    let (l, t, r, b) = (act.l.max(0), act.t.max(0), act.r.min(cw), act.b.min(ch));
    sm.samples += 1;
    if r - l < 60 || b - t < 60 {
        return;
    }
    let (mx, my) = ((l + r) / 2, (t + b) / 2);
    let patches = [(r - 14, my - 100, 12, 200), (mx - 100, b - 14, 200, 12)];
    let mut bad = false;
    for (x, y, w, h) in patches {
        let (sx, sy) = c.screen_of_phys(x, y);
        let buf = win32::capture_screen(sx, sy, w, h);
        if pixel_stats(&buf, TEAL, 6).is_flash(0.02) {
            bad = true;
        }
    }
    if bad {
        sm.flash += 1;
    }
}

async fn drive(c: &Ctx, sampling: bool, sm: &mut Sampler) -> f64 {
    let t0 = now_ms();
    while now_ms() - t0 < 5000.0 {
        let t = (now_ms() - t0) / 1000.0;
        let (w, h) = sine_size((1200.0, 800.0), (260.0, 120.0), t, 2.0);
        c.win_set_logical(w, h);
        c.sleep(2).await;
        if sampling {
            sample(c, sm).await;
        }
    }
    c.win_set_logical(1200.0, 800.0);
    let t1 = now_ms();
    while now_ms() - t1 < 5000.0 {
        let t = (now_ms() - t1) / 1000.0;
        let (sx, _) = sine_size((400.0, 0.0), (180.0, 0.0), t, 2.0);
        c.sh.splitter.set(sx);
        c.refresh();
        c.sleep(2).await;
        if sampling {
            sample(c, sm).await;
        }
    }
    now_ms() - t0
}

pub async fn sc1(c: &Ctx) {
    let sc = "S5.1";
    c.sh.splitter.set(360.0);
    c.win_set_logical(1200.0, 800.0);
    c.sleep(500).await;
    let mut results = Vec::new();
    for (label, bg) in [("bg WebView2 mac dinh (trang)", (255u8, 255u8, 255u8)), ("bg WebView2 dat theo theme", TEAL)] {
        c.set_slot_bg(0, bg);
        c.sleep(300).await;
        let mut sm = Sampler::default();
        drive(c, true, &mut sm).await;
        c.sleep(300).await;
        let exp = c.expected_web().web;
        let settled = c.slot_bounds(0).map(|a| exp.max_deviation(&a)).unwrap_or(-1);
        let max_dev = sm.dev.iter().cloned().max().unwrap_or(0);
        let over = sm.dev.iter().filter(|&&d| d > 1).count() as f64 / sm.dev.len().max(1) as f64 * 100.0;
        c.row(sc, &format!("{label}: lech rect max"), max_dev as f64, "px", &format!("{over:.1}% mau > 1 px, settled {settled} px, {} mau", sm.dev.len()));
        c.row(sc, &format!("{label}: mau co pixel trang/den o mep webview"), sm.flash as f64, "mau", &format!("tren {} mau, moi mau ~ 1 vong lap 2-20 ms", sm.samples));
        results.push((label, max_dev, over, sm.flash));
    }
    c.set_slot_bg(0, TEAL);
    c.sleep(300).await;
    let cur = log::mark();
    let frames0 = c.sh.frames.borrow().len();
    let (cpu0, wcpu0) = c.slots_cpu_ms();
    let mut none = Sampler::default();
    let (sb0, st0) = win32::system_busy();
    let wall = drive(c, false, &mut none).await;
    let (sb1, st1) = win32::system_busy();
    let (cpu1, wcpu1) = c.slots_cpu_ms();
    let frames: Vec<f64> = c.sh.frames.borrow().iter().skip(frames0).cloned().collect();
    let g = gap_report(&frames, 25.0);
    let gaps = summarize(&s5core::gaps::gaps_ms(&frames));
    let host_cpu = cpu_pct(cpu1 - cpu0, wall);
    let web_cpu = cpu_pct(wcpu1 - wcpu0, wall);
    let raf_max = log::pages(cur, 0, "raf").iter().filter_map(|r| if let log::Ev::Page(m) = &r.ev { m.num("max") } else { None }).fold(0.0, f64::max);
    c.row(sc, "10 s keo (khong lay mau): render frame", g.frames as f64, "frame", &format!("gap p50 {:.1} ms, p95 {:.1} ms, max {:.1} ms, > 25 ms: {}", gaps.p50, gaps.p95, g.max_ms, g.over));
    c.row(sc, "10 s keo: CPU host Orrery-giong", host_cpu, "% 1 nhan", &format!("WebView2 {web_cpu:.1}% (tong cac process msedgewebview2)"));
    c.row(sc, "10 s keo: rAF trang max gap", raf_max, "ms", "tu trang dyn.html moi 250 ms");
    c.row(sc, "10 s keo: tai ca may (moi process, moi nhan)", (sb1 - sb0) as f64 / (st1 - st0).max(1) as f64 * 100.0, "%", "ngu canh nhieu: agent khac dang build / chay nen");
    c.sh.slots.borrow()[0].show(false);
    c.sleep(300).await;
    let (hc0, _) = c.slots_cpu_ms();
    let mut none2 = Sampler::default();
    let wall2 = drive(c, false, &mut none2).await;
    let (hc1, _) = c.slots_cpu_ms();
    c.sh.slots.borrow()[0].show(true);
    c.sleep(300).await;
    c.row(sc, "10 s keo khi webview an (chi GPUI + vong dieu khien)", cpu_pct(hc1 - hc0, wall2), "% 1 nhan", "chenh lech so voi dong tren = chi phi host do co webview");
    for (label, max_dev, over, flash) in results {
        let m = ResizeMetrics { max_dev_px: max_dev, over_1px_pct: over, flash_frames: flash, cpu_pct: host_cpu };
        c.verdict(&format!("{sc} {label}"), &s5_1(&m));
    }
    c.sh.splitter.set(360.0);
    c.refresh();
    c.sleep(300).await;
}
