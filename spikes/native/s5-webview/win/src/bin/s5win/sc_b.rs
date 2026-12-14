use s5core::pixels::pixel_stats;
use s5core::stats::summarize;
use s5core::verdict::s5_2;

use crate::ctx::Ctx;
use crate::log;
use crate::sc_a::TEAL;
use crate::win32::{self, now_ms};

#[derive(Clone, Copy)]
enum Hide {
    Visible,
    OffScreen,
    ChildHwnd,
}

impl Hide {
    fn label(self) -> &'static str {
        match self {
            Hide::Visible => "A SetIsVisible (wry set_visible)",
            Hide::OffScreen => "B dat bounds ngoai vung nhin",
            Hide::ChildHwnd => "C ShowWindow tren HWND cha cua controller",
        }
    }

    fn hide(self, c: &Ctx) {
        let slots = c.sh.slots.borrow();
        match self {
            Hide::Visible => slots[0].show(false),
            Hide::OffScreen => {
                let mut b = c.sh.current_placement().web;
                b.l = -20000;
                b.r = b.l + 100;
                slots[0].set_bounds(b);
            }
            Hide::ChildHwnd => win32::show_window(slots[0].parent_hwnd(), false),
        }
    }

    fn show(self, c: &Ctx) {
        let slots = c.sh.slots.borrow();
        match self {
            Hide::Visible => slots[0].show(true),
            Hide::OffScreen => slots[0].set_bounds(c.sh.current_placement().web),
            Hide::ChildHwnd => win32::show_window(slots[0].parent_hwnd(), true),
        }
    }
}

pub async fn sc2(c: &Ctx) {
    let sc = "S5.2";
    c.set_slot_bg(0, TEAL);
    c.win_set_logical(1200.0, 800.0);
    c.sh.splitter.set(360.0);
    c.refresh();
    c.sleep(500).await;
    c.eval_json(0, "window.__s5set(120,'giu-trang-thai')", 1000.0).await;
    for var in [Hide::Visible, Hide::OffScreen, Hide::ChildHwnd] {
        one_variant(c, sc, var).await;
    }
}

async fn one_variant(c: &Ctx, sc: &str, var: Hide) {
    let mut first_frame = Vec::new();
    let mut pixel = Vec::new();
    let mut flash_cycles = 0;
    let cur0 = log::mark();
    let n = 100;
    for _ in 0..n {
        let (x, y, w, h) = c.slot_screen_rect(0).unwrap_or((0, 0, 100, 100));
        var.hide(c);
        c.sleep(60).await;
        let cur = log::mark();
        let t0 = now_ms();
        var.show(c);
        let (mut got_px, mut flashed, mut got_ff) = (None, false, None);
        while now_ms() - t0 < 400.0 && (got_px.is_none() || (matches!(var, Hide::Visible) && got_ff.is_none())) {
            if got_px.is_none() {
                let buf = win32::capture_screen(x + w / 2 - 16, y + h / 2 - 16, 32, 32);
                let st = pixel_stats(&buf, TEAL, 6);
                if st.match_fraction() > 0.9 {
                    got_px = Some(now_ms() - t0);
                } else if st.is_flash(0.5) {
                    flashed = true;
                }
            }
            if got_ff.is_none() {
                if let Some((_, r)) = log::find_page(cur, 0, "first_frame") {
                    got_ff = Some(r.at - t0);
                }
            }
            c.sleep(1).await;
        }
        if let Some(v) = got_ff {
            first_frame.push(v);
        }
        if let Some(v) = got_px {
            pixel.push(v);
        }
        if flashed {
            flash_cycles += 1;
        }
    }
    let vis = log::pages(cur0, 0, "vis");
    let hidden = vis.iter().filter(|r| matches!(&r.ev, log::Ev::Page(m) if m.text("v") == Some("hidden"))).count();
    let visible = vis.len() - hidden;
    let st = c.page_state(0).await;
    let kept = st.as_ref().map(|v| v["scroll"].as_f64() == Some(120.0) && v["input"] == "giu-trang-thai").unwrap_or(false);
    let ff = summarize(&first_frame);
    let px = summarize(&pixel);
    let l = var.label();
    c.row(sc, &format!("{l}: show -> pixel dau co noi dung"), px.p50, "ms p50", &format!("p95 {:.1}, max {:.1}, n={}", px.p95, px.max, px.count));
    if ff.count > 0 {
        c.row(sc, &format!("{l}: show -> rAF dau cua trang"), ff.p50, "ms p50", &format!("p95 {:.1}, max {:.1}, n={}", ff.p95, ff.max, ff.count));
    }
    c.row(sc, &format!("{l}: visibilitychange"), hidden as f64, "hidden", &format!("visible {visible}, trang thai giu {kept}"));
    c.row(sc, &format!("{l}: nhay trang/den"), flash_cycles as f64, "/100", "");
    let v = s5_2(px.p95, flash_cycles);
    c.verdict(&format!("{sc} {l}"), &v);
}
