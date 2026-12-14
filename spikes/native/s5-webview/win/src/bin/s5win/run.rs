use crate::ctx::Ctx;
use crate::win32;

pub async fn run_all(c: &Ctx) {
    let h = c.hwnd();
    win32::set_topmost(h, true);
    win32::bring_front(h);
    c.sleep(300).await;
    if let Some(m) = c.args.manual.clone() {
        crate::manual::run(c, &m).await;
        return;
    }
    c.text_row("env", "man hinh", &format!("{} Hz, DPI cua so {}", win32::refresh_hz(), win32::dpi(h)), "");
    let sel = |n: u32| c.args.only.is_empty() || c.args.only.contains(&n);
    if c.args.only == [98] {
        crate::sc_c::diag_print(c).await;
        return;
    }
    if sel(1) {
        crate::sc_a::sc1(c).await;
        c.flush();
        crate::stall_deadline::stage("giua cac kich ban");
    }
    if sel(2) {
        crate::sc_b::sc2(c).await;
        c.flush();
        crate::stall_deadline::stage("giua cac kich ban");
    }
    if sel(3) {
        crate::sc_c::sc3(c).await;
        c.flush();
        crate::stall_deadline::stage("giua cac kich ban");
    }
    if sel(5) {
        crate::sc_d::sc5(c).await;
        c.flush();
        crate::stall_deadline::stage("giua cac kich ban");
    }
    if sel(6) {
        crate::sc_e::sc6(c).await;
        c.flush();
        crate::stall_deadline::stage("giua cac kich ban");
    }
    if sel(7) {
        crate::sc_e::sc7(c).await;
        c.flush();
        crate::stall_deadline::stage("giua cac kich ban");
    }
    if sel(8) {
        crate::sc_f::sc8(c).await;
        c.flush();
        crate::stall_deadline::stage("giua cac kich ban");
    }
    if sel(9) {
        crate::sc_g::sc9(c).await;
        c.flush();
        crate::stall_deadline::stage("giua cac kich ban");
    }
    if sel(11) {
        crate::sc_g::sc11(c).await;
        c.flush();
        crate::stall_deadline::stage("giua cac kich ban");
    }
    if sel(12) {
        crate::sc_profile::sc12(c).await;
        c.flush();
        crate::stall_deadline::stage("giua cac kich ban");
    }
    if sel(13) {
        crate::sc_g::sc13(c).await;
        c.flush();
        crate::stall_deadline::stage("giua cac kich ban");
    }
    if sel(14) {
        crate::sc_e::sc14(c).await;
        c.flush();
        crate::stall_deadline::stage("giua cac kich ban");
    }
    if sel(10) {
        crate::sc_g::sc10(c).await;
        c.flush();
        crate::stall_deadline::stage("giua cac kich ban");
    }
    win32::set_topmost(h, false);
}
