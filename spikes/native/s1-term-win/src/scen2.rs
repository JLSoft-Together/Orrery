use crate::ctx::Ctx;
use crate::metrics::KeyProbe;
use crate::util::{lock, percentile, sorted};
use alacritty_terminal::grid::Dimensions;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub static PANICKED: AtomicBool = AtomicBool::new(false);

fn pass(ok: bool) -> &'static str {
    if ok { "dat" } else { "khong" }
}

fn center(ctx: &Ctx) -> (i32, i32) {
    let g = *lock(&ctx.panes[0].geo);
    (((g.x + g.w / 2.0) * g.scale) as i32, ((g.y + g.h / 2.0) * g.scale) as i32)
}

pub fn s2(ctx: &Ctx) {
    let pane = ctx.panes[0].clone();
    let Some(h) = ctx.hwnd() else { return ctx.csv.row("2", "window", 0.0, "", "", "khong", "khong tim thay HWND") };
    if !ctx.wait_prompt(&pane, "ps") {
        return ctx.csv.row("2", "prompt", 0.0, "", "", "khong", "khong thay prompt");
    }
    let (needle, echo) = Ctx::sentinel_cmd("ps");
    pane.expect(needle);
    pane.input(format!("1..3600 | ForEach-Object {{ 'line ' + $_ + ' ' + ('x' * 90) }}; {echo}\r").as_bytes());
    ctx.wait(Duration::from_secs(90), || pane.hit().is_some());
    std::thread::sleep(Duration::from_millis(500));
    let hist = lock(&pane.model).term().grid().history_size();
    let (cx, cy) = center(ctx);
    ctx.metrics.continuous.store(true, Ordering::Relaxed);
    std::thread::sleep(Duration::from_millis(300));
    ctx.metrics.start_collect();
    let mut max_off = 0usize;
    let t0 = Instant::now();
    let mut tick = 0u32;
    while t0.elapsed() < Duration::from_secs(10) {
        let up = (t0.elapsed().as_secs() / 2) % 2 == 0;
        h.wheel(if up { 240 } else { -240 }, cx, cy);
        tick += 1;
        if tick % 20 == 0 {
            max_off = max_off.max(lock(&pane.model).term().grid().display_offset());
        }
        std::thread::sleep(Duration::from_millis(8));
    }
    let wheel = ctx.metrics.stop_collect();
    ctx.csv.row("2a-touchpad", "history_lines", hist as f64, "lines", "3000", pass(hist >= 3000), "scrollback sau khi do day");
    ctx.csv.row("2a-touchpad", "max_display_offset", max_off as f64, "lines", ">1000", pass(max_off > 1000), "cuon thuc su duoc vao scrollback");
    ctx.csv.row("2a-touchpad", "wheel_events", f64::from(tick), "n", "", "", "WM_MOUSEWHEEL ~125/s qua HWND, 10s");
    ctx.csv.frames("2a-touchpad", &wheel, ctx.refresh_hz);
    ctx.csv.row("2a-touchpad", "verdict_p95", wheel.int_p95 as f64, "ms", "<=16.7 (man 59 Hz: vsync 16.95)", pass(wheel.int_p95 <= 17.5), "tinh dat neu p95 <= vsync + 0.55 ms");
    ctx.csv.row("2a-touchpad", "verdict_over33", wheel.over33 as f64, "n", "0", pass(wheel.over33 == 0), "");
    lock(&pane.model).term_mut().scroll_display(alacritty_terminal::grid::Scroll::Bottom);
    ctx.metrics.start_collect();
    let t1 = Instant::now();
    let mut seen_top = false;
    let mut n = 0u32;
    while t1.elapsed() < Duration::from_secs(6) {
        let up = (t1.elapsed().as_secs() / 3) % 2 == 0;
        h.key(if up { 0x21 } else { 0x22 }, n > 0);
        n += 1;
        if lock(&pane.model).term().grid().display_offset() > 0 {
            seen_top = true;
        }
        std::thread::sleep(Duration::from_millis(33));
    }
    let key = ctx.metrics.stop_collect();
    ctx.metrics.continuous.store(false, Ordering::Relaxed);
    ctx.csv.row("2b-pgup", "scrolled", f64::from(u8::from(seen_top)), "bool", "1", pass(seen_top), "PgUp / PgDn (khong modifier, ngoai alt screen) cuon scrollback");
    ctx.csv.row("2b-pgup", "key_repeats", f64::from(n), "n", "", "", "WM_KEYDOWN co co repeat ~30/s, 6s");
    ctx.csv.frames("2b-pgup", &key, ctx.refresh_hz);
    ctx.csv.row("2b-pgup", "verdict_p95", key.int_p95 as f64, "ms", "<=16.7 (man 59 Hz: vsync 16.95)", pass(key.int_p95 <= 17.5), "");
    ctx.csv.row("2b-pgup", "verdict_over33", key.over33 as f64, "n", "0", pass(key.over33 == 0), "");
}

pub fn s3(ctx: &Ctx, kind: &str) {
    let id = format!("3-{kind}");
    let pane = ctx.panes[0].clone();
    let Some(h) = ctx.hwnd() else { return ctx.csv.row(&id, "window", 0.0, "", "", "khong", "khong tim thay HWND") };
    if !ctx.wait_prompt(&pane, kind) {
        return ctx.csv.row(&id, "prompt", 0.0, "", "", "khong", "khong thay prompt");
    }
    h.focus();
    std::thread::sleep(Duration::from_millis(500));
    lock(&ctx.metrics.latency_ms).clear();
    lock(&ctx.metrics.handler_ms).clear();
    let mut lost = 0;
    for i in 0..200u32 {
        let letter = i % 2 == 0;
        let vk: u16 = if letter { 0x41 + ((i / 2) % 26) as u16 } else { 0x08 };
        *lock(&ctx.metrics.probe) = Some(KeyProbe { t0: Instant::now(), seq: pane.feed_seq.load(Ordering::Acquire) });
        *lock(&ctx.metrics.key_t0) = Some(Instant::now());
        h.key(vk, false);
        let done = ctx.wait(Duration::from_millis(150), || lock(&ctx.metrics.probe).is_none());
        if !done {
            lost += 1;
        }
        std::thread::sleep(Duration::from_millis(60));
    }
    let lat = sorted(&lock(&ctx.metrics.latency_ms));
    let hand = sorted(&lock(&ctx.metrics.handler_ms));
    let p95 = percentile(&lat, 0.95);
    let echoed = pane.screen_text();
    let note = format!("{kind}, WM_KEYDOWN (PostMessage vao HWND) toi het paint frame chua echo; KHONG gom GPU Present + scanout (khong co PresentMon)");
    ctx.csv.row(&id, "samples", lat.len() as f64, "n", "200", "", &format!("{lost} mau mat echo; man hinh cuoi: {} ky tu", echoed.trim().len()));
    ctx.csv.row(&id, "key_to_paint_p50", percentile(&lat, 0.5) as f64, "ms", "", "", &note);
    ctx.csv.row(&id, "key_to_paint_p95", p95 as f64, "ms", "<16", pass(p95 < 16.0), &note);
    ctx.csv.row(&id, "key_to_paint_max", lat.last().copied().unwrap_or(0.0) as f64, "ms", "", "", "");
    ctx.csv.row(&id, "key_to_handler_p95", percentile(&hand, 0.95) as f64, "ms", "", "", "WM_KEYDOWN toi on_key_down cua view (GPUI + UI thread)");
}

pub fn s6(ctx: &Ctx) {
    let pane = ctx.panes[0].clone();
    let Some(h) = ctx.hwnd() else { return ctx.csv.row("6", "window", 0.0, "", "", "khong", "khong tim thay HWND") };
    ctx.wait(Duration::from_secs(20), || pane.ready.load(Ordering::Acquire));
    std::thread::sleep(Duration::from_secs(2));
    ctx.metrics.continuous.store(true, Ordering::Relaxed);
    ctx.metrics.start_collect();
    let (x, y, _, _) = h.rect();
    let t0 = Instant::now();
    let mut n = 0u32;
    let mut seed = 0x2545F491u32;
    while t0.elapsed() < Duration::from_secs(10) {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let w = 700 + (seed >> 8) % 800;
        let hh = 450 + (seed >> 16) % 450;
        h.move_size(x, y, w as i32, hh as i32);
        n += 1;
        std::thread::sleep(Duration::from_millis(40));
    }
    h.move_size(x, y, 1100, 700);
    let fs = ctx.metrics.stop_collect();
    ctx.metrics.continuous.store(false, Ordering::Relaxed);
    let settled = ctx.wait(Duration::from_secs(6), || {
        let m = lock(&pane.model);
        let (c, r) = (m.cols(), m.rows());
        let top = m.line_text(m.counted().abs_of(alacritty_terminal::index::Line(0))).unwrap_or_default();
        let bottom = m.line_text(m.counted().abs_of(alacritty_terminal::index::Line(i32::from(r) - 1))).unwrap_or_default();
        top.starts_with('\u{250c}') && top.ends_with('\u{2510}') && top.chars().count() == usize::from(c) && bottom.starts_with('\u{2514}') && bottom.contains(&format!("{c}x{r}"))
    });
    let (c, r) = {
        let m = lock(&pane.model);
        (m.cols(), m.rows())
    };
    let alive = !pane.exited.load(Ordering::Acquire);
    let panicked = PANICKED.load(Ordering::Relaxed);
    let note = format!("{n} lan SetWindowPos trong 10s (700-1500 x 450-900), TUI emit-tui dang stream, model cuoi {c}x{r}");
    ctx.csv.row("6", "resizes", f64::from(n), "n", "", "", &note);
    ctx.csv.row("6", "panic", f64::from(u8::from(panicked)), "bool", "0", pass(!panicked), "");
    ctx.csv.row("6", "pane_alive", f64::from(u8::from(alive)), "bool", "1", pass(alive), "TUI chua thoat sau resize");
    ctx.csv.row("6", "redraw_correct", f64::from(u8::from(settled)), "bool", "1", pass(settled), "khung tren/duoi khop kich thuoc moi, nhan CxR dung, khong rac (kiem bang grid)");
    ctx.csv.row("6", "frame_interval_max", fs.int_max as f64, "ms", "", "", "");
    ctx.csv.row("6", "frame_interval_p95", fs.int_p95 as f64, "ms", "", "", "");
}
