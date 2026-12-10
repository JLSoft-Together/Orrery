use crate::ctx::Ctx;
use crate::log::{self, Ev};
use crate::sc_a::TEAL;
use crate::web::{HOST, Opts};
use crate::win32::{self, now_ms};

fn web_keys(cur: usize, slot: u32) -> usize {
    log::count_page(cur, slot, "keydown")
}

async fn click_native(c: &Ctx) {
    let (x, y) = c.client_to_screen(100.0, 300.0);
    c.click(x, y);
    c.sleep(40).await;
}

async fn click_web_input(c: &Ctx, slot: usize) {
    let web = c.expected_web().web;
    let (x, y) = c.screen_of_phys(web.l + 40, web.t + if slot == 0 { 22 } else { 32 });
    c.click(x, y);
    c.sleep(60).await;
}

pub async fn sc6(c: &Ctx) {
    let sc = "S5.6";
    c.set_slot_bg(0, TEAL);
    c.sh.splitter.set(360.0);
    c.win_set_logical(1200.0, 800.0);
    c.sleep(600).await;
    for fix in [false, true] {
        c.sh.fix_focus.set(fix);
        c.sh.native_text.borrow_mut().clear();
        c.sh.native_keys.set(0);
        c.eval_json(0, "window.__s5set(0,'')", 500.0).await;
        let tag = if fix { "co focus_parent khi click pane native" } else { "khong gi them" };
        let cur = log::mark();
        let (mut wrong, mut lost_n, mut lost_w) = (0, 0, 0);
        for i in 0..50 {
            let (n0, w0) = (c.sh.native_keys.get(), web_keys(cur, 0));
            if i % 2 == 0 {
                click_native(c).await;
                c.type_text("ab");
            } else {
                click_web_input(c, 0).await;
                c.type_text("cd");
            }
            c.sleep(80).await;
            let (dn, dw) = (c.sh.native_keys.get() - n0, web_keys(cur, 0) - w0);
            if i % 2 == 0 {
                match (dn, dw) {
                    (2, 0) => {}
                    (_, w) if w > 0 => wrong += 1,
                    _ => lost_n += 1,
                }
            } else {
                match (dn, dw) {
                    (0, 2) => {}
                    (n, _) if n > 0 => wrong += 1,
                    _ => lost_w += 1,
                }
            }
        }
        c.row(sc, &format!("50 lan chuyen click qua lai ({tag}): go sai cho"), wrong as f64, "/50", &format!("mat ky tu native {lost_n}/25, mat ky tu web {lost_w}/25"));
    }
    c.sh.fix_focus.set(true);
    tab_tests(c, sc).await;
    c.text_row(sc, "IME Telex", "cho QA tay", "xem huong dan trong REPORT (s5win --manual ime)");
}

async fn tab_tests(c: &Ctx, sc: &str) {
    c.eval_json(0, "window.__s5set(0,'')", 500.0).await;
    click_native(c).await;
    c.focus_native();
    c.sleep(150).await;
    let f0 = win32::focus_hwnd();
    c.sh.actions.borrow_mut().clear();
    c.chord(&[0x09]);
    c.sleep(250).await;
    let f1 = win32::focus_hwnd();
    let tabbed = c.sh.actions.borrow().iter().any(|a| a == "native:tab");
    c.type_text("tt");
    c.sleep(150).await;
    let got = c.page_state(0).await.and_then(|v| v["input"].as_str().map(|s| s.to_string())).unwrap_or_default();
    let main = c.sh.hwnd.get();
    c.row(
        sc,
        "Tab tu o native vao trang (native goi wv.focus())",
        (tabbed && got == "tt") as u8 as f64,
        "1 = dung",
        &format!("native thay Tab {tabbed} (cac phim native nhan: {:?}), trang nhan {got:?}; focus HWND truoc {f0} sau {f1}, cua so chinh {main}", c.sh.actions.borrow()),
    );
    click_web_input(c, 0).await;
    let cur = log::mark();
    let t0 = now_ms();
    c.chord(&[0x09]);
    let ev = c.wait(500.0, || log::find_where(cur, |r| matches!(r.ev, Ev::FocusOut(_)))).await;
    match ev {
        Some((_, r)) => {
            c.sh.slots.borrow()[0].wv.focus_parent().ok();
            c.focus_native();
            c.sh.native_text.borrow_mut().clear();
            c.sleep(100).await;
            c.type_text("zz");
            c.sleep(150).await;
            let nt = c.sh.native_text.borrow().clone();
            c.row(sc, "Tab ra khoi trang (MoveFocusRequested -> native lay focus)", (nt == "zz") as u8 as f64, "1 = dung", &format!("su kien sau {:.1} ms, native nhan '{nt}'", r.at - t0));
        }
        None => c.row(sc, "Tab ra khoi trang (MoveFocusRequested)", 0.0, "1 = dung", &format!("khong co su kien MoveFocusRequested trong 500 ms; focus HWND sau Tab {}", win32::focus_hwnd())),
    }
}

pub async fn sc7(c: &Ctx) {
    let sc = "S5.7";
    c.set_slot_bg(0, TEAL);
    c.sh.splitter.set(360.0);
    c.win_set_logical(1200.0, 800.0);
    c.sleep(500).await;
    let mut o = Opts::local("guest.html");
    o.accel = true;
    if let Err(e) = c.make_slot(1, o, None) {
        c.text_row(sc, "tao webview Guest", "loi", &e);
        return;
    }
    c.refresh();
    c.sleep(800).await;
    let keys: [(&str, &[u16]); 3] = [("ctrl+k", &[0x11, 0x4B]), ("ctrl+tab", &[0x11, 0x09]), ("ctrl+=", &[0x11, 0xBB])];
    for (target, id) in [("App (dyn.html)", 0u32), ("Guest (guest.html)", 1u32)] {
        let idx = c.slot_index(id).unwrap_or(0);
        {
            let slots = c.sh.slots.borrow();
            for s in slots.iter() {
                s.show(s.id == id);
            }
        }
        c.sleep(300).await;
        for (name, chord) in keys {
            let (mut hit, mut leaked) = (0, 0);
            for _ in 0..3 {
                c.sh.slots.borrow()[idx].wv.focus().ok();
                c.eval_json(idx, "window.__s5focus&&window.__s5focus()", 500.0).await;
                c.sleep(120).await;
                let cur = log::mark();
                c.chord(chord);
                let got = c.wait(700.0, || log::find_where(cur, |r| matches!(&r.ev, Ev::Accel(n) if n == name))).await;
                c.sleep(120).await;
                hit += got.is_some() as usize;
                leaked += log::pages(cur, id, "keydown").iter().filter(|r| matches!(&r.ev, Ev::Page(m) if s5core::msg::leaked_shortcut(m.text("key").unwrap_or(""), m.flag("ctrl") == Some(true)))).count();
            }
            let dpr = c.page_state(idx).await.and_then(|v| v["dpr"].as_f64()).unwrap_or(0.0);
            c.row(sc, &format!("{target}, focus trong trang: {name}"), hit as f64, "/3 action native chay", &format!("trang nhan keydown phim tat (khong tinh phim Control): {leaked}, dpr sau phim {dpr}"));
        }
    }
    {
        let slots = c.sh.slots.borrow();
        for s in slots.iter() {
            s.show(s.id == 0);
        }
    }
    for (name, chord) in keys {
        click_native(c).await;
        c.sh.actions.borrow_mut().clear();
        c.chord(chord);
        c.sleep(150).await;
        let ok = c.sh.actions.borrow().iter().any(|a| a == &format!("native:{name}"));
        c.row(sc, &format!("focus trong o native: {name}"), ok as u8 as f64, "1 = action native chay", "");
    }
    c.drop_slot(1);
    c.refresh();
    c.sleep(300).await;
}

pub async fn sc14(c: &Ctx) {
    let sc = "S5.14";
    for (id, flag) in [(2u32, true), (3u32, false)] {
        let mut o = Opts::local("badge.html");
        o.visible = false;
        if flag {
            o.init = Some("window.__ccmShell={native:{badge:true}};".to_string());
        }
        o.url = format!("{HOST}badge.html");
        let cur = log::mark();
        if let Err(e) = c.make_slot(id, o, None) {
            c.text_row(sc, "tao webview", "loi", &e);
            continue;
        }
        let got = c.wait(4000.0, || log::find_page(cur, id, "badge_state")).await;
        match got {
            Some((_, r)) => {
                if let Ev::Page(m) = &r.ev {
                    c.row(sc, &format!("co __ccmShell.native.badge = {flag}: nguon badge cua trang"), m.num("sources").unwrap_or(-1.0), "nguon", &format!("native flag trang thay {}", m.flag("native").unwrap_or(false)));
                }
            }
            None => c.text_row(sc, "badge_state", "khong nhan duoc", ""),
        }
        c.drop_slot(id);
    }
    c.verdict_text(sc, "dat co che", "cong tac WKUserScript tuong duong: with_initialization_script chay truoc script trang; kiem voi App.vue that o WP-07.5");
}
