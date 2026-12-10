use std::sync::Arc;

use gpui::{Image, ImageFormat};
use s5core::geom::IRect;
use s5core::pixels::{bmp_from_bgra, crop_bgra};
use s5core::stats::summarize;
use s5core::verdict::s5_3;

use crate::capture;
use crate::ctx::Ctx;
use crate::sc_a::TEAL;
use crate::ui::{COLOR_OVERLAY, overlay_rect_logical};
use crate::win32::{self, now_ms};

const MAGENTA: (u8, u8, u8) = (255, 0, 255);
const YELLOW: (u8, u8, u8) = (255, 255, 0);

pub fn near(p: (u8, u8, u8), q: (u8, u8, u8)) -> bool {
    p.0.abs_diff(q.0) < 12 && p.1.abs_diff(q.1) < 12 && p.2.abs_diff(q.2) < 12
}

pub fn hex(v: u32) -> (u8, u8, u8) {
    ((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

#[derive(Clone, Copy)]
pub enum Cap {
    Preview,
    Print,
}

impl Cap {
    fn label(self) -> &'static str {
        match self {
            Cap::Preview => "(a1) CapturePreview PNG",
            Cap::Print => "(a2) PrintWindow cua so chinh + cat vung webview, BMP",
        }
    }
}

pub async fn sc3(c: &Ctx) {
    let sc = "S5.3";
    c.set_slot_bg(0, TEAL);
    c.sh.splitter.set(360.0);
    c.win_set_logical(1920.0, 1080.0);
    c.sleep(800).await;
    timing_window(c, sc).await;
    timing_oversize(c, sc).await;
    c.win_set_logical(1920.0, 1080.0);
    c.sleep(600).await;
    for cap in [Cap::Preview, Cap::Print] {
        hole_test(c, sc, cap).await;
    }
    c.win_set_logical(1200.0, 800.0);
    c.sleep(500).await;
}

async fn preview_ms(c: &Ctx, jpeg: bool) -> Option<(f64, usize)> {
    let t0 = now_ms();
    let shot = capture::start(&c.sh.slots.borrow()[0], jpeg);
    match c.wait(5000.0, || shot.borrow().clone()).await {
        Some(Ok(b)) => Some((now_ms() - t0, b.len())),
        _ => None,
    }
}

async fn timing_window(c: &Ctx, sc: &str) {
    let tag = "1920x1080 (webview 1560x1080)";
    for (name, jpeg) in [("PNG", false), ("JPEG", true)] {
        let (mut ms, mut sz) = (Vec::new(), Vec::new());
        for _ in 0..10 {
            if let Some((t, n)) = preview_ms(c, jpeg).await {
                ms.push(t);
                sz.push(n as f64);
            }
        }
        let s = summarize(&ms);
        c.row(sc, &format!("{tag}: CapturePreview {name}"), s.p50, "ms p50", &format!("p95 {:.1}, max {:.1}, n={}, {:.0} KB", s.p95, s.max, s.count, summarize(&sz).p50 / 1024.0));
    }
    let hw = c.hwnd();
    let (cw, ch) = win32::client_size(hw);
    let web = c.expected_web().web;
    let mut ms = Vec::new();
    let mut ok = true;
    for _ in 0..10 {
        let t0 = now_ms();
        let buf = win32::print_window(hw, cw, ch);
        let part = crop_bgra(&buf, cw as usize, web.l as usize, web.t as usize, web.w() as usize, web.h() as usize);
        ms.push(now_ms() - t0);
        let mid = ((web.h() as usize / 2) * web.w() as usize + web.w() as usize / 2) * 4;
        let p = if part.len() > mid + 4 { (part[mid + 2], part[mid + 1], part[mid]) } else { (0, 0, 0) };
        ok &= near(p, TEAL);
    }
    let s = summarize(&ms);
    c.row(sc, &format!("{tag}: PrintWindow(PW_RENDERFULLCONTENT) + cat vung webview"), s.p50, "ms p50", &format!("p95 {:.1}, max {:.1}, pixel giua vung la webview {ok}", s.p95, s.max));
}

async fn timing_oversize(c: &Ctx, sc: &str) {
    c.sh.apply_bounds.set(false);
    let big = IRect { l: 0, t: 0, r: 3840, b: 2160 };
    c.sh.slots.borrow()[0].set_bounds(big);
    c.sleep(1200).await;
    let tag = "3840x2160 (4K: webview vuot cua so, man hinh that 3440x1440)";
    for (name, jpeg) in [("PNG", false), ("JPEG", true)] {
        let (mut ms, mut sz) = (Vec::new(), Vec::new());
        for _ in 0..10 {
            if let Some((t, n)) = preview_ms(c, jpeg).await {
                ms.push(t);
                sz.push(n as f64);
            }
        }
        let s = summarize(&ms);
        c.row(sc, &format!("{tag}: CapturePreview {name}"), s.p50, "ms p50", &format!("p95 {:.1}, max {:.1}, n={}, {:.0} KB", s.p95, s.max, s.count, summarize(&sz).p50 / 1024.0));
    }
    let child = c.sh.slots.borrow()[0].parent_hwnd();
    let t0 = now_ms();
    let buf = win32::print_window(child, 3840, 2160);
    let t = now_ms() - t0;
    let off = ((2100 * 3840 + 3800) * 4) as usize;
    let p = if buf.len() > off + 4 { (buf[off + 2], buf[off + 1], buf[off]) } else { (0, 0, 0) };
    c.row(sc, &format!("{tag}: PrintWindow tren HWND con cua controller"), t, "ms", &format!("pixel (3800,2100) = {p:?}, phan vuot cua so duoc ve {}", near(p, TEAL)));
    c.sh.apply_bounds.set(true);
    c.refresh();
    c.sleep(500).await;
}

pub async fn grab(c: &Ctx, cap: Cap, web: IRect) -> Option<Image> {
    match cap {
        Cap::Preview => {
            let shot = capture::start(&c.sh.slots.borrow()[0], false);
            match c.wait(5000.0, || shot.borrow().clone()).await {
                Some(Ok(b)) => Some(Image::from_bytes(ImageFormat::Png, b)),
                _ => None,
            }
        }
        Cap::Print => {
            let hw = c.hwnd();
            let (cw, ch) = win32::client_size(hw);
            let buf = win32::print_window(hw, cw, ch);
            let part = crop_bgra(&buf, cw as usize, web.l as usize, web.t as usize, web.w() as usize, web.h() as usize);
            Some(Image::from_bytes(ImageFormat::Bmp, bmp_from_bgra(web.w() as usize, web.h() as usize, &part)))
        }
    }
}

async fn hole_test(c: &Ctx, sc: &str, cap: Cap) {
    let hw = c.hwnd();
    let (cw, ch) = win32::client_size(hw);
    let scale = c.scale();
    let ov = overlay_rect_logical(cw as f64 / scale, ch as f64 / scale);
    let (ocx, ocy) = ov.center();
    let (osx, osy) = c.client_to_screen(ocx, ocy);
    let web = c.expected_web().web;
    let (psx, psy) = c.screen_of_phys(web.l + 330, web.t + 330);
    c.eval_json(0, "window.__s5set(240,'trang-thai-s53');window.__s5probe('#ff00ff')", 1000.0).await;
    c.sleep(400).await;
    if matches!(cap, Cap::Preview) {
        c.sh.overlay.set(true);
        c.refresh();
        c.sleep(300).await;
        let ctrl = win32::pixel_at(osx, osy);
        c.row(sc, "doi chung: overlay GPUI chong len webview dang hien, pixel tam overlay", if near(ctrl, TEAL) { 1.0 } else { 0.0 }, "1 = webview che overlay", &format!("pixel {ctrl:?}"));
        c.sh.overlay.set(false);
        c.refresh();
        c.sleep(200).await;
    }
    let (mut cap_ms, mut disp_ms, mut tot_ms, mut hole_ms) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut holes, mut overlay_ok, mut state_ok) = (0usize, 0usize, true);
    let runs = 10;
    for _ in 0..runs {
        c.eval_json(0, "window.__s5probe('#ff00ff')", 500.0).await;
        c.sleep(150).await;
        let t0 = now_ms();
        let Some(image) = grab(c, cap, web).await else { continue };
        let t_cap = now_ms();
        c.sh.slots.borrow()[0].eval("window.__s5probe('#ffff00')");
        *c.sh.snapshot.borrow_mut() = Some(Arc::new(image));
        c.sh.overlay.set(true);
        c.refresh();
        let f0 = c.sh.frames.borrow().len();
        c.wait(1500.0, || (c.sh.frames.borrow().len() >= f0 + 2).then_some(())).await;
        c.sh.slots.borrow()[0].show(false);
        let t_hide = now_ms();
        cap_ms.push(t_cap - t0);
        disp_ms.push(t_hide - t_cap);
        tot_ms.push(t_hide - t0);
        let mut seen = None;
        let mut bad = false;
        while now_ms() - t_hide < 1500.0 {
            if near(win32::pixel_at(psx, psy), MAGENTA) {
                seen = Some(now_ms() - t_hide);
                break;
            }
            bad = true;
            c.sleep(1).await;
        }
        hole_ms.push(if bad { seen.unwrap_or(1500.0) } else { 0.0 });
        holes += bad as usize;
        c.sleep(150).await;
        overlay_ok += near(win32::pixel_at(osx, osy), hex(COLOR_OVERLAY)) as usize;
        c.sh.slots.borrow()[0].show(true);
        c.sleep(80).await;
        c.sh.overlay.set(false);
        *c.sh.snapshot.borrow_mut() = None;
        c.refresh();
        c.sleep(300).await;
        let st = c.page_state(0).await;
        state_ok &= st.as_ref().map(|v| v["scroll"].as_f64() == Some(240.0) && v["input"] == "trang-thai-s53").unwrap_or(false);
        state_ok &= near(win32::pixel_at(psx, psy), YELLOW);
    }
    let (cp, di, to, ho) = (summarize(&cap_ms), summarize(&disp_ms), summarize(&tot_ms), summarize(&hole_ms));
    let l = cap.label();
    c.row(sc, &format!("{l}: chup xong"), cp.p50, "ms p50", &format!("max {:.1}", cp.max));
    c.row(sc, &format!("{l}: chup xong -> an webview (cho 2 frame GPUI ve anh, Debug)"), di.p50, "ms p50", &format!("max {:.1}", di.max));
    c.row(sc, &format!("{l}: bat dau chup -> an webview"), to.p50, "ms p50", &format!("max {:.1}, n={}", to.max, to.count));
    c.row(sc, &format!("{l}: thoi gian diem do chua thay anh sau khi an"), ho.p50, "ms p50", &format!("max {:.1}, co thung {holes}/{runs}", ho.max));
    c.row(sc, &format!("{l}: pixel tam overlay GPUI dung mau overlay khi webview an"), overlay_ok as f64, &format!("/{runs}"), "");
    c.row(sc, &format!("{l}: dong overlay, scroll + input + mau probe khoi phuc"), if state_ok { 1.0 } else { 0.0 }, "1 = dung", "");
    c.verdict(&format!("{sc} {l}"), &s5_3(to.max, holes, state_ok));
}

pub async fn diag_print(c: &Ctx) {
    c.set_slot_bg(0, TEAL);
    c.win_set_logical(1920.0, 1080.0);
    c.sleep(800).await;
    let web = c.expected_web().web;
    let (psx, psy) = c.screen_of_phys(web.l + 330, web.t + 330);
    c.eval_json(0, "window.__s5probe('#ff00ff')", 500.0).await;
    c.sleep(300).await;
    let t0 = now_ms();
    let img = grab(c, Cap::Print, web).await;
    eprintln!("grab Print = {:.1} ms, some {}", now_ms() - t0, img.is_some());
    *c.sh.snapshot.borrow_mut() = img.map(Arc::new);
    c.eval_json(0, "window.__s5probe('#ffff00')", 500.0).await;
    c.refresh();
    c.sh.slots.borrow()[0].show(false);
    let f0 = c.sh.frames.borrow().len();
    let t1 = now_ms();
    for _ in 0..30 {
        c.sleep(100).await;
        let f = c.sh.frames.borrow().len() - f0;
        eprintln!("t={:.0} frames+{f} pixel={:?}", now_ms() - t1, win32::pixel_at(psx, psy));
    }
    c.sh.slots.borrow()[0].show(true);
    *c.sh.snapshot.borrow_mut() = None;
}
