use std::path::{Path, PathBuf};

use s5core::geom::Rect;
use s5core::origins::{find_keys, find_origins, has_key, port_of};
use s5core::stats::{returned_ratio, summarize};
use s5core::verdict::{RegionMetrics, s5_10, s5_13};

use crate::ctx::Ctx;
use crate::log::{self, Ev};
use crate::sc_a::TEAL;
use crate::sc_c::{hex, near};
use crate::ui::{COLOR_GAP, Layout};
use crate::web::{self, HOST, Opts};
use crate::win32::{self, now_ms};

fn mid(r: &Rect) -> (f64, f64) {
    r.center()
}

pub async fn sc13(c: &Ctx) {
    let sc = "S5.13";
    c.set_slot_bg(0, TEAL);
    c.sh.layout.set(Layout::Regions);
    c.sh.splitter.set(400.0);
    c.win_set_logical(1200.0, 800.0);
    c.refresh();
    c.sleep(900).await;
    let p = c.expected_web();
    let s = c.scale();
    let mut gap_pts = Vec::new();
    let v = &p.native[0];
    let hz = &p.native[1];
    for f in [0.15, 0.5, 0.85] {
        gap_pts.push((mid(v).0, v.y + v.h * f));
        gap_pts.push((hz.x + hz.w * f, mid(hz).1));
    }
    let mut web_pts: Vec<(f64, f64)> = p.web_logical.iter().map(mid).collect();
    web_pts.push((p.web_logical[0].x + 150.0, p.web_logical[0].y + 300.0));
    let (mut gap_hit, mut gap_px) = (0, 0);
    for &(x, y) in &gap_pts {
        let (sx, sy) = c.client_to_screen(x, y);
        gap_px += near(win32::pixel_at(sx, sy), hex(COLOR_GAP)) as usize;
        let (g0, cur) = (c.sh.gap_clicks.get(), log::mark());
        c.click(sx, sy);
        c.sleep(80).await;
        gap_hit += (c.sh.gap_clicks.get() == g0 + 1 && log::count_page(cur, 0, "click") == 0) as usize;
    }
    let mut web_hit = 0;
    for &(x, y) in &web_pts {
        let (sx, sy) = c.client_to_screen(x, y);
        let (g0, cur) = (c.sh.gap_clicks.get(), log::mark());
        c.click(sx, sy);
        c.sleep(120).await;
        web_hit += (c.sh.gap_clicks.get() == g0 && log::count_page(cur, 0, "click") == 1) as usize;
    }
    c.row(sc, "6 diem o khe native: chuot toi native (khong lot xuong webview)", gap_hit as f64, "/6", &format!("pixel khe dung mau native {gap_px}/6"));
    c.row(sc, "4 diem trong 3 vung web: chuot toi webview", web_hit as f64, "/4", "");
    let mut change = Vec::new();
    let mut consistent = 0;
    let cycles = 100;
    for i in 0..cycles {
        c.sh.splitter.set(250.0 + ((i * 37) % 400) as f64);
        let (w, h) = c.sh.last_logical.get();
        let np = c.sh.placement(w, h, s);
        let t0 = now_ms();
        c.sh.apply(&np);
        change.push(now_ms() - t0);
        c.refresh();
        c.sleep(70).await;
        let q = c.expected_web();
        let g = q.native[0];
        let (gx, gy) = c.client_to_screen(mid(&g).0, g.y + g.h * 0.5);
        let wp = q.web_logical[1];
        let (wx, wy) = c.client_to_screen(wp.x + wp.w * 0.9, wp.y + wp.h * 0.9);
        let ok = near(win32::pixel_at(gx, gy), hex(COLOR_GAP)) && near(win32::pixel_at(wx, wy), TEAL);
        consistent += ok as usize;
    }
    let ch = summarize(&change);
    c.row(sc, "doi vung (SetBounds + SetWindowRgn) 100 lan", ch.p50, "ms p50", &format!("p99 {:.2}, max {:.2}; 1 frame = 16.7 ms (60 Hz)", ch.p99, ch.max));
    c.row(sc, "100 lan doi tab/vung: khe native va vung web nhat quan (pixel)", consistent as f64, "/100", "");
    let m = RegionMetrics { gap_native_hits: gap_hit, gap_points: 6, web_hits: web_hit, web_points: 4, change_max_ms: ch.max, consistent, cycles };
    c.verdict(sc, &s5_13(&m));
    c.sh.layout.set(Layout::Single);
    c.sh.splitter.set(360.0);
    if let Some(s0) = c.sh.slots.borrow().first() {
        win32::clear_region(s0.parent_hwnd());
    }
    c.refresh();
    c.sleep(400).await;
}

fn total_mb(c: &Ctx) -> (f64, f64) {
    (win32::private_mb(c.pid), win32::webview_private_mb(c.pid))
}

pub async fn sc10(c: &Ctx) {
    let sc = "S5.10";
    let app = c.args.app_url.clone();
    c.sh.slots.borrow_mut().clear();
    web::destroy(0);
    c.refresh();
    c.sleep(8000).await;
    let (h0, w0) = total_mb(c);
    let base = h0 + w0;
    c.row(sc, "0 webview: host private", h0, "MB", &format!("WebView2 {w0:.0} MB, {} process", win32::webview_pids(c.pid).len()));
    let mut o = Opts::local("dyn.html");
    if let Some(u) = &app {
        o.url = u.clone();
    }
    let _ = c.make_slot(0, o, None);
    c.refresh();
    c.sleep(7000).await;
    let (h1, w1) = total_mb(c);
    let growth_app = h1 + w1 - base;
    c.row(sc, "1 webview App: tong tang", growth_app, "MB", &format!("host +{:.0}, WebView2 {w1:.0} MB, {} process, trang {}", h1 - h0, win32::webview_pids(c.pid).len(), app.as_deref().unwrap_or("dyn.html")));
    let _ = c.make_slot(1, Opts::local("guest.html"), None);
    c.sleep(5000).await;
    let (h2, w2) = total_mb(c);
    c.row(sc, "App + 1 Guest: tong tang", h2 + w2 - base, "MB", &format!("WebView2 {w2:.0} MB, {} process", win32::webview_pids(c.pid).len()));
    let _ = c.make_slot(2, Opts::local("guest.html"), None);
    let _ = c.make_slot(3, Opts::local("guest.html"), None);
    c.sleep(6000).await;
    let (h3, w3) = total_mb(c);
    let peak = h3 + w3;
    c.row(sc, "App + 3 Guest: tong tang", peak - base, "MB", &format!("WebView2 {w3:.0} MB, {} process", win32::webview_pids(c.pid).len()));
    for s in c.sh.slots.borrow().iter() {
        s.show(false);
    }
    let (cpu0, wcpu0) = c.slots_cpu_ms();
    let t0 = now_ms();
    c.sleep(c.args.hide_seconds * 1000).await;
    let wall = now_ms() - t0;
    let (cpu1, wcpu1) = c.slots_cpu_ms();
    let (h4, w4) = total_mb(c);
    c.row(sc, &format!("an tat ca {} s: tong tang", c.args.hide_seconds), h4 + w4 - base, "MB", &format!("host {h4:.0} + WebView2 {w4:.0} MB"));
    c.row(sc, "an: CPU host + WebView2", s5core::stats::cpu_pct(cpu1 - cpu0 + wcpu1 - wcpu0, wall), "% 1 nhan", "");
    for s in c.sh.slots.borrow().iter() {
        let _ = wry::WebViewExtWindows::set_memory_usage_level(&*s.wv, wry::MemoryUsageLevel::Low);
    }
    c.sleep(20_000).await;
    let (h5, w5) = total_mb(c);
    c.row(sc, "an + MemoryUsageLevel::Low 20 s: tong tang", h5 + w5 - base, "MB", &format!("host {h5:.0} + WebView2 {w5:.0} MB"));
    c.sh.slots.borrow_mut().clear();
    web::destroy_all();
    c.refresh();
    c.sleep(10_000).await;
    let (h6, w6) = total_mb(c);
    let ratio = returned_ratio(base, peak, h6 + w6);
    c.row(sc, "sau destroy: tra lai", ratio * 100.0, "% cua phan da tang", &format!("host {h6:.0} + WebView2 {w6:.0} MB, {} process con lai", win32::webview_pids(c.pid).len()));
    c.verdict(sc, &s5_10(growth_app, ratio));
    let _ = c.make_slot(0, Opts::local("dyn.html"), None);
    c.sleep(1500).await;
}

fn renderer_pids(root: u32) -> Vec<u32> {
    let out = win32::run_command(
        "powershell",
        &["-NoProfile", "-Command", "Get-CimInstance Win32_Process -Filter \"Name='msedgewebview2.exe'\" | Where-Object { $_.CommandLine -match '--type=renderer' } | ForEach-Object { $_.ProcessId }"],
    );
    let ours = win32::webview_pids(root);
    out.split_whitespace().filter_map(|s| s.parse::<u32>().ok()).filter(|p| ours.contains(p)).collect()
}

pub async fn sc11(c: &Ctx) {
    let sc = "S5.11";
    c.set_slot_bg(0, TEAL);
    c.sh.layout.set(Layout::Single);
    c.win_set_logical(1200.0, 800.0);
    c.sleep(800).await;
    let pids = renderer_pids(c.pid);
    c.row(sc, "process renderer cua app tim thay", pids.len() as f64, "process", &format!("{pids:?}"));
    let Some(&pid) = pids.first() else { return };
    let web = c.expected_web().web;
    let (cx, cy) = c.screen_of_phys(web.l + web.w() / 2, web.t + web.h() / 2);
    let cur = log::mark();
    let t0 = now_ms();
    let killed = win32::kill(pid);
    let ev = c.wait(5000.0, || log::find_where(cur, |r| matches!(r.ev, Ev::Crash(_)))).await;
    let Some((_, rec)) = ev else {
        c.row(sc, "kill renderer: su kien ProcessFailed", 0.0, "1 = co", &format!("terminate {killed}, khong co su kien trong 5 s"));
        return;
    };
    let kind = if let Ev::Crash(k) = rec.ev { k } else { -1 };
    c.sh.crash.set(true);
    c.refresh();
    let t_layer = c.wait(2000.0, || near(win32::pixel_at(cx, cy), (0xb0, 0x00, 0x20)).then(now_ms)).await;
    c.row(sc, "kill renderer -> su kien ProcessFailed toi native", rec.at - t0, "ms", &format!("kind {kind} (1 = RENDER_PROCESS_EXITED, 2 = UNRESPONSIVE)"));
    c.row(sc, "su kien -> lop loi native hien (pixel)", t_layer.map(|t| t - rec.at).unwrap_or(-1.0), "ms", "");
    let cur2 = log::mark();
    let t1 = now_ms();
    let r = c.sh.slots.borrow()[0].wv.reload();
    let ready = c.wait(8000.0, || log::find_page(cur2, 0, "ready")).await;
    c.row(sc, "reload() -> trang san sang (ipc ready)", ready.as_ref().map(|(_, r)| r.at - t1).unwrap_or(-1.0), "ms", &format!("reload {r:?}"));
    c.sh.crash.set(false);
    c.refresh();
    c.sleep(400).await;
    let raf1 = c.page_state(0).await.and_then(|v| v["raf"].as_f64()).unwrap_or(0.0);
    c.sleep(500).await;
    let raf2 = c.page_state(0).await.and_then(|v| v["raf"].as_f64()).unwrap_or(0.0);
    c.row(sc, "sau reload: trang chay lai (rAF tang)", (raf2 > raf1) as u8 as f64, "1 = chay", &format!("{raf1} -> {raf2}, app khong crash"));
    c.verdict_text(sc, if ready.is_some() && t_layer.is_some() { "dat" } else { "khong dat" }, "event Crashed toi, lop loi hien, tai lai duoc");
}

fn copy_dir(src: &Path, dst: &Path) -> usize {
    let mut n = 0;
    let _ = std::fs::create_dir_all(dst);
    if let Ok(rd) = std::fs::read_dir(src) {
        for e in rd.flatten() {
            let (p, q) = (e.path(), dst.join(e.file_name()));
            if p.is_dir() {
                n += copy_dir(&p, &q);
            } else if e.file_name() != "LOCK" && std::fs::copy(&p, &q).is_ok() {
                n += 1;
            }
        }
    }
    n
}

pub async fn sc12(c: &Ctx) {
    let sc = "S5.12";
    let src = c.args.profile_src.clone().unwrap_or_else(|| {
        PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join("ccm").join("shell-webview").join("EBWebView")
    });
    let dst_root = c.args.out.join("profile-copy");
    let dst = dst_root.join("EBWebView");
    let _ = std::fs::remove_dir_all(&dst_root);
    let ls_src = src.join("Default").join("Local Storage");
    let mut n = 0;
    let mut tries = 0;
    for t in 0..8 {
        tries = t + 1;
        let _ = std::fs::remove_dir_all(dst.join("Default"));
        let before = list_files(&ls_src.join("leveldb"));
        n = copy_dir(&ls_src, &dst.join("Default").join("Local Storage"));
        let after = list_files(&ls_src.join("leveldb"));
        if s5core::origins::stable_snapshot(&before, &after) {
            break;
        }
    }
    let _ = std::fs::copy(src.join("Local State"), {
        let _ = std::fs::create_dir_all(&dst);
        dst.join("Local State")
    });
    c.row(sc, "ban sao profile shell-webview (chi Local Storage + Local State)", n as f64, "file", &format!("{}, chup nhat quan sau {tries} lan", src.display()));
    let ls = dst.join("Default").join("Local Storage").join("leveldb");
    let mut all = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&ls) {
        for e in rd.flatten() {
            if let Ok(b) = std::fs::read(e.path()) {
                all.extend_from_slice(&b);
            }
        }
    }
    let origins = find_origins(&all);
    let keys = find_keys(&all, "ccm.");
    c.row(sc, "origin trong localStorage cua ban sao", origins.len() as f64, "origin", &format!("{origins:?}"));
    c.row(sc, "khoa ccm.* thay trong byte LevelDB cua ban sao", keys.len() as f64, "khoa", &format!("{keys:?}, co ccm.theme: {}", has_key(&all, "ccm.theme")));
    let mut ctx2 = web::new_context(Some(dst_root.clone()));
    let mut found: Option<(String, String)> = None;
    let mut slot_made = false;
    for (n, origin) in origins.iter().filter(|o| o.starts_with("http://127.0.0.1")).enumerate() {
        let mut o = Opts::local("dyn.html");
        o.url = format!("{origin}/s5-profile-probe");
        o.visible = false;
        let made = if slot_made { Ok(()) } else { c.make_slot(9, o, Some(&mut ctx2)) };
        if let Err(e) = made {
            c.text_row(sc, "tao webview voi profile ban sao", "loi", &e);
            return;
        }
        slot_made = true;
        let idx = c.slot_index(9).unwrap_or(0);
        if n == 0 {
            let stub = {
                let slots = c.sh.slots.borrow();
                web::install_origin_stub(&slots[idx], "*://*/s5-profile-probe", "<!doctype html><title>s5 profile</title><body>stub</body>")
            };
            c.row(sc, "chan request (WebResourceRequested) de khong cham mang that", stub.is_ok() as u8 as f64, "1 = ok", &format!("{stub:?}"));
        }
        let cur = log::mark();
        let _ = c.sh.slots.borrow()[idx].wv.load_url(&format!("{origin}/s5-profile-probe"));
        let loaded = c.wait(8000.0, || log::find_where(cur, |r| r.slot == 9 && matches!(&r.ev, Ev::Loaded(u) if u.starts_with(origin.as_str())))).await.is_some();
        c.sleep(400).await;
        let v = c.eval_json(idx, "JSON.stringify({o:location.origin,theme:localStorage.getItem('ccm.theme')||localStorage.getItem('ccm.nextTheme'),n:localStorage.length,k:Object.keys(localStorage).slice(0,8)})", 4000.0).await;
        let port = port_of(origin).unwrap_or(0);
        c.row(sc, &format!("doc localStorage cua origin {origin} (cong {port})"), loaded as u8 as f64, "1 = trang tai", &format!("{v:?}"));
        if let Some(t) = v.as_ref().and_then(|x| x["theme"].as_str().map(|s| s.to_string())) {
            found = Some((origin.clone(), t));
            break;
        }
    }
    let note = match &found {
        Some((o, t)) => format!("ccm.theme = {t:?} tai origin {o}, doc tu ban sao trong {}", dst_root.display()),
        None => format!("khong origin nao tra ccm.theme; khoa ccm.* trong byte: {}", keys.len()),
    };
    c.verdict_text(sc, if found.is_some() { "dat" } else { "khong dat" }, &note);
    c.drop_slot(9);
    let _ = HOST;
}

pub async fn sc9(c: &Ctx) {
    let sc = "S5.9";
    let hw = c.hwnd();
    let dpr = c.page_state(0).await.and_then(|v| v["dpr"].as_f64()).unwrap_or(0.0);
    c.row(sc, "DPI cua so chinh luc do", win32::dpi(hw) as f64, "dpi", &format!("scale {:.2}, dpr trang {dpr}, man hinh {} Hz", c.scale(), win32::refresh_hz()));
    c.verdict_text(sc, "cho QA tay", "may chi co 1 man hinh 100%: can 2 man (100% va 150%) hoac doi scale khi app dang chay; chay s5win --manual dpi (xem REPORT)");
}

fn list_files(dir: &Path) -> Vec<(String, u64)> {
    let mut v = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let size = e.metadata().map(|m| m.len()).unwrap_or(0);
            v.push((e.file_name().to_string_lossy().to_string(), size));
        }
    }
    v
}
