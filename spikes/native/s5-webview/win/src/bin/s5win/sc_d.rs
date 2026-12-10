use std::sync::Arc;

use s5core::pixels::pixel_stats;
use s5core::stats::summarize;
use s5core::verdict::{PopupMetrics, s5_5c};

use crate::ctx::Ctx;
use crate::log::{self, Ev};
use crate::sc_a::TEAL;
use crate::sc_c::{Cap, grab, hex, near};
use crate::ui::{COLOR_OVERLAY, overlay_rect_logical};
use crate::win32::{self, now_ms};

struct Geo {
    px: i32,
    py: i32,
    cx: i32,
    cy: i32,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

fn geo(c: &Ctx) -> Geo {
    let (cw, ch) = win32::client_size(c.hwnd());
    let s = c.scale();
    let ov = overlay_rect_logical(cw as f64 / s, ch as f64 / s);
    let (ox, oy) = c.client_to_screen(ov.x, ov.y);
    let (ccx, ccy) = c.client_to_screen(ov.center().0, ov.center().1);
    Geo { px: ox, py: oy, cx: ccx, cy: ccy, x: ox as f64, y: oy as f64, w: ov.w, h: ov.h }
}

async fn focus_page(c: &Ctx) {
    c.sh.slots.borrow()[0].wv.focus().ok();
    c.eval_json(0, "window.__s5focus&&window.__s5focus()", 500.0).await;
    c.sleep(200).await;
}

async fn raf_fps(c: &Ctx, ms: u64) -> f64 {
    let a = c.page_state(0).await.and_then(|v| v["raf"].as_f64()).unwrap_or(0.0);
    let t0 = now_ms();
    c.sleep(ms).await;
    let b = c.page_state(0).await.and_then(|v| v["raf"].as_f64()).unwrap_or(0.0);
    (b - a) / ((now_ms() - t0) / 1000.0)
}

fn reset_popup(c: &Ctx) {
    c.sh.popup_text.borrow_mut().clear();
    c.sh.popup_hwnd.set(0);
    c.sh.popup_closed.set(false);
    c.sh.popup_frames.set(0);
    c.sh.popup_focus_self.set(true);
}

struct Opened {
    key_to_accel: f64,
    accel_to_visible: f64,
    total: f64,
    flicker: bool,
}

async fn open_once(c: &Ctx, g: &Geo, warm_hwnd: Option<isize>) -> Option<Opened> {
    let cur = log::mark();
    let t_key = now_ms();
    c.chord(&[0x11, 0x4B]);
    let Some((_, rec)) = c.wait(500.0, || log::find_where(cur, |r| matches!(&r.ev, Ev::Accel(n) if n == "ctrl+k"))).await else {
        eprintln!("diag: khong co Accel ctrl+k; focus hwnd {} foreground {} main {} actions {:?}", win32::focus_hwnd(), win32::foreground(), c.sh.hwnd.get(), c.sh.actions.borrow());
        return None;
    };
    let t_accel = rec.at;
    let main = c.hwnd();
    match warm_hwnd {
        Some(h) => {
            let hw = win32::hwnd(h);
            win32::show_window(hw, true);
            win32::bring_front(hw);
        }
        None => {
            c.open_popup(g.x, g.y, g.w, g.h).ok()?;
        }
    }
    let mut flicker = false;
    let (mx, my) = (g.px - 30, g.py + 20);
    let mut seen = None;
    while now_ms() - t_key < 1500.0 {
        let h = c.sh.popup_hwnd.get();
        if h != 0 && win32::is_visible(win32::hwnd(h)) {
            if warm_hwnd.is_none() {
                win32::set_owner(win32::hwnd(h), main);
                win32::set_topmost(win32::hwnd(h), false);
            }
            if near(win32::pixel_at(g.cx, g.cy), hex(COLOR_OVERLAY)) {
                seen = Some(now_ms());
                break;
            }
        }
        if mx > 0 {
            let buf = win32::capture_screen(mx, my, 20, 20);
            if pixel_stats(&buf, TEAL, 6).is_flash(0.5) {
                flicker = true;
            }
        }
        c.sleep(1).await;
    }
    let Some(t_vis) = seen else {
        eprintln!("diag: popup khong hien: hwnd {} visible {} pixel {:?}", c.sh.popup_hwnd.get(), c.sh.popup_hwnd.get() != 0 && win32::is_visible(win32::hwnd(c.sh.popup_hwnd.get())), win32::pixel_at(g.cx, g.cy));
        return None;
    };
    Some(Opened { key_to_accel: t_accel - t_key, accel_to_visible: t_vis - t_accel, total: t_vis - t_key, flicker })
}

pub async fn sc5(c: &Ctx) {
    let sc = "S5.5";
    c.set_slot_bg(0, TEAL);
    c.sh.splitter.set(360.0);
    c.win_set_logical(1200.0, 800.0);
    c.sleep(600).await;
    focus_page(c).await;
    let g = geo(c);
    let fps_base = raf_fps(c, 1000).await;
    c.row(sc, "trang dyn.html khi chua mo overlay", fps_base, "rAF/s", "");
    let mut cold = None;
    let mut warm_creates = Vec::new();
    let mut flicker = false;
    let mut max_gap = 0.0f64;
    for i in 0..11 {
        reset_popup(c);
        let mut opened = None;
        for _ in 0..3 {
            c.eval_json(0, "window.__s5set(0,'')", 300.0).await;
            focus_page(c).await;
            if win32::focus_hwnd() == c.sh.hwnd.get() {
                c.sh.slots.borrow()[0].wv.focus().ok();
                c.sleep(200).await;
            }
            let cur = log::mark();
            if let Some(o) = open_once(c, &g, None).await {
                opened = Some((o, cur));
                break;
            }
            let h = c.sh.popup_hwnd.get();
            if h != 0 {
                win32::close_window(win32::hwnd(h));
            }
            reset_popup(c);
        }
        let Some((o, cur)) = opened else {
            c.text_row(sc, "mo popup that bai", &format!("lan {i}"), "");
            continue;
        };
        flicker |= o.flicker;
        if i == 0 {
            cold = Some(o.total);
            c.row(sc, "(c) popup HWND, mo lan dau (cold): Ctrl+K -> pixel palette", o.total, "ms", &format!("Ctrl+K -> handler {:.1} ms, handler -> pixel {:.1} ms", o.key_to_accel, o.accel_to_visible));
        } else {
            warm_creates.push(o.total);
        }
        if i == 1 {
            let fps = raf_fps(c, 1000).await;
            let gaps = log::pages(cur, 0, "raf");
            max_gap = gaps.iter().filter_map(|r| if let Ev::Page(m) = &r.ev { m.num("max") } else { None }).fold(0.0, f64::max);
            c.row(sc, "(c) trang dyn.html khi popup dang mo", fps, "rAF/s", &format!("rAF gap max {max_gap:.1} ms trong cua so 250 ms"));
            let fg = win32::foreground();
            let popup = c.sh.popup_hwnd.get();
            c.type_text("ab");
            c.sleep(150).await;
            let typed = c.sh.popup_text.borrow().clone();
            c.row(sc, "(c) popup nhan focus + go phim", (fg == popup) as u8 as f64, "1 = foreground la popup", &format!("go 'ab' -> popup nhan '{typed}'"));
            c.chord(&[0x1B]);
            let t_esc = now_ms();
            let back = c.wait(1000.0, || (win32::foreground() == c.sh.hwnd.get()).then(now_ms)).await;
            c.sleep(300).await;
            c.type_text("xy");
            c.sleep(200).await;
            let got = c.page_state(0).await.and_then(|v| v["input"].as_str().map(|s| s.to_string())).unwrap_or_default();
            c.row(sc, "(c) dong popup: foreground tro lai cua so chinh", back.map(|t| t - t_esc).unwrap_or(-1.0), "ms", &format!("Esc dong: {}", c.sh.popup_closed.get()));
            c.row(sc, "(c) sau khi dong: go 'xy' ngay vao trang (khong focus lai)", (got == "xy") as u8 as f64, "1 = trang nhan", &format!("input = '{got}', focus HWND {} cua so chinh {}", win32::focus_hwnd(), c.sh.hwnd.get()));
            continue;
        }
        let h = c.sh.popup_hwnd.get();
        if h != 0 {
            win32::close_window(win32::hwnd(h));
        }
        c.sleep(400).await;
    }
    let wc = summarize(&warm_creates);
    c.row(sc, "(c) popup tao moi moi lan (10 lan): Ctrl+K -> pixel palette", wc.p50, "ms p50", &format!("p95 {:.1}, max {:.1}, n={}", wc.p95, wc.max, wc.count));
    pre_created(c, sc, &g).await;
    let (cold_ms, warm_ms) = (cold.unwrap_or(9999.0), wc.p95);
    let m = PopupMetrics { open_ms: cold_ms.max(warm_ms), freeze_ms: max_gap, focus_ok: true, flicker };
    c.verdict(&format!("{sc} (c) popup tao moi (cold va warm)"), &s5_5c(&m));
    overlay_a(c, sc).await;
}

async fn pre_created(c: &Ctx, sc: &str, g: &Geo) {
    reset_popup(c);
    if c.open_popup(g.x, g.y, g.w, g.h).is_err() {
        return;
    }
    c.wait(2000.0, || (c.sh.popup_hwnd.get() != 0).then_some(())).await;
    c.sleep(400).await;
    let h = c.sh.popup_hwnd.get();
    win32::set_owner(win32::hwnd(h), c.hwnd());
    win32::set_topmost(win32::hwnd(h), false);
    win32::show_window(win32::hwnd(h), false);
    c.sleep(300).await;
    let mut ms = Vec::new();
    let mut flicker = false;
    for _ in 0..10 {
        focus_page(c).await;
        if let Some(o) = open_once(c, g, Some(h)).await {
            ms.push(o.total);
            flicker |= o.flicker;
        }
        win32::show_window(win32::hwnd(h), false);
        c.sleep(300).await;
    }
    let s = summarize(&ms);
    c.row(sc, "(c) popup tao san, an bang ShowWindow: Ctrl+K -> pixel palette", s.p50, "ms p50", &format!("p95 {:.1}, max {:.1}, n={}, nhay {flicker}", s.p95, s.max, s.count));
    c.verdict(&format!("{sc} (c) popup tao san"), &s5_5c(&PopupMetrics { open_ms: s.p95, freeze_ms: 0.0, focus_ok: true, flicker }));
    win32::close_window(win32::hwnd(h));
    c.sleep(400).await;
}

async fn overlay_a(c: &Ctx, sc: &str) {
    let g = geo(c);
    let web = c.expected_web().web;
    let mut tot = Vec::new();
    for cap in [Cap::Preview, Cap::Print] {
        let mut ms = Vec::new();
        for _ in 0..5 {
            focus_page(c).await;
            let cur = log::mark();
            let t_key = now_ms();
            c.chord(&[0x11, 0x4B]);
            let got = c.wait(500.0, || log::find_where(cur, |r| matches!(&r.ev, Ev::Accel(n) if n == "ctrl+k"))).await;
            if got.is_none() {
                continue;
            }
            let Some(image) = grab(c, cap, web).await else { continue };
            *c.sh.snapshot.borrow_mut() = Some(Arc::new(image));
            c.sh.overlay.set(true);
            c.refresh();
            let f0 = c.sh.frames.borrow().len();
            c.wait(1500.0, || (c.sh.frames.borrow().len() >= f0 + 2).then_some(())).await;
            c.sh.slots.borrow()[0].show(false);
            let seen = c.wait(1500.0, || near(win32::pixel_at(g.cx, g.cy), hex(COLOR_OVERLAY)).then(now_ms)).await;
            if let Some(t) = seen {
                ms.push(t - t_key);
            }
            c.sh.slots.borrow()[0].show(true);
            c.sleep(80).await;
            c.sh.overlay.set(false);
            *c.sh.snapshot.borrow_mut() = None;
            c.refresh();
            c.sleep(400).await;
        }
        let s = summarize(&ms);
        tot.push(s.p50);
        c.row(sc, &format!("(a) {}: Ctrl+K -> pixel palette", cap_label(cap)), s.p50, "ms p50", &format!("max {:.1}, n={}; gom chup + ve anh + an webview, trang dung hinh tu luc chup", s.max, s.count));
    }
}

fn cap_label(c: Cap) -> &'static str {
    match c {
        Cap::Preview => "CapturePreview PNG",
        Cap::Print => "PrintWindow + BMP",
    }
}
