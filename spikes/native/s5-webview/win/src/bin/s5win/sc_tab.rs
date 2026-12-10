use s5core::focus::{TabCycle, reason_name};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::GetClassNameW;

use crate::ctx::Ctx;
use crate::log::{self, Ev};
use crate::sc_e::click_native;
use crate::win32::{self, now_ms};

const ACTIVE_JS: &str = "JSON.stringify({a:(document.activeElement&&(document.activeElement.id||document.activeElement.tagName))||'',f:document.hasFocus()})";

fn focus_desc() -> String {
    let h = win32::focus_hwnd();
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(HWND(h as *mut _), &mut buf) };
    format!("{h}:{}", String::from_utf16_lossy(&buf[..n.max(0) as usize]))
}

async fn active(c: &Ctx) -> (String, bool) {
    let v = c.eval_json(0, ACTIVE_JS, 800.0).await;
    let a = v.as_ref().and_then(|x| x["a"].as_str().map(|s| s.to_string())).unwrap_or_default();
    (a, v.as_ref().and_then(|x| x["f"].as_bool()).unwrap_or(false))
}

pub async fn tab_cycle(c: &Ctx, sc: &str) {
    c.eval_json(0, "window.__s5set(0,'');document.activeElement&&document.activeElement.blur()", 500.0).await;
    click_native(c).await;
    c.focus_native();
    c.sleep(150).await;
    let f0 = focus_desc();
    c.sh.actions.borrow_mut().clear();
    c.chord(&[0x09]);
    c.sleep(250).await;
    let f1 = focus_desc();
    let native_saw_tab = c.sh.actions.borrow().iter().any(|a| a == "native:tab");
    let (web_active, has_focus) = active(c).await;
    c.type_text("tt");
    c.sleep(150).await;
    let web_typed = c.page_state(0).await.and_then(|v| v["input"].as_str().map(|s| s.to_string())).unwrap_or_default();
    let mut cy = TabCycle { native_saw_tab, web_active, web_typed, tabs_to_leave: None, out_reason: None, native_typed: String::new() };
    c.row(
        sc,
        "Tab native -> trang (action NativeTab + MoveFocus(NEXT))",
        cy.into_web_ok("f", "tt") as u8 as f64,
        "1 = dung",
        &format!("native thay Tab {native_saw_tab}, activeElement '{}' hasFocus {has_focus}, trang nhan '{}'; GetFocus truoc {f0} sau {f1}", cy.web_active, cy.web_typed),
    );
    let cur = log::mark();
    let t0 = now_ms();
    let mut trail = Vec::new();
    for i in 1..=4 {
        c.chord(&[0x09]);
        let ev = c.wait(400.0, || log::find_where(cur, |r| r.slot == 0 && matches!(r.ev, Ev::FocusOut(_)))).await;
        if let Some((_, r)) = ev {
            if let Ev::FocusOut(reason) = r.ev {
                cy.out_reason = Some(reason);
            }
            cy.tabs_to_leave = Some(i);
            trail.push(format!("Tab {i}: MoveFocusRequested {} sau {:.1} ms, GetFocus {}", reason_name(cy.out_reason.unwrap_or(-1)), r.at - t0, focus_desc()));
            break;
        }
        let (a, f) = active(c).await;
        trail.push(format!("Tab {i}: activeElement '{a}' hasFocus {f}, GetFocus {}", focus_desc()));
    }
    if cy.tabs_to_leave.is_some() {
        if let Some(s) = c.sh.slots.borrow().first() {
            let _ = s.wv.focus_parent();
        }
        c.focus_native();
        c.sh.native_text.borrow_mut().clear();
        c.sleep(100).await;
        c.type_text("zz");
        c.sleep(150).await;
        cy.native_typed = c.sh.native_text.borrow().clone();
    }
    let (after, _) = active(c).await;
    c.row(
        sc,
        "Tab trang -> native (MoveFocusRequested NEXT -> focus_parent + focus native)",
        cy.out_ok("zz") as u8 as f64,
        "1 = dung",
        &format!("{}; native nhan '{}', activeElement trang sau '{after}', GetFocus {}", trail.join("; "), cy.native_typed, focus_desc()),
    );
    c.verdict_text(&format!("{sc} Tab"), cy.label("f", "tt", "zz"), &format!("native -> web {}, web -> native {} (Tab thu {:?})", cy.into_web_ok("f", "tt"), cy.out_ok("zz"), cy.tabs_to_leave));
}
