use super::e2e::{e2e_id, e2e_part};
use super::text::{Tone, caption, mono};
use crate::ui::theme::theme;
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Size, Space};
use core_vm::qr::{QrMatrix, QrRun, quiet_size};
use gpui::{App, Bounds, Div, SharedString, canvas, div, fill, point, prelude::*, px, size};

pub const QUIET: usize = 2;

pub fn qr(text: &str, cx: &App) -> Option<Div> {
    qr_named("pair", text, None, cx)
}

pub fn qr_named(name: &str, text: &str, label: Option<SharedString>, cx: &App) -> Option<Div> {
    let m = core_vm::qr::matrix(text)?;
    Some(qr_card(name, m, text, label, cx))
}

fn qr_card(name: &str, m: QrMatrix, text: &str, label: Option<SharedString>, cx: &App) -> Div {
    let th = theme(cx);
    let (dark, light) = if th.is_dark() { (th.canvas, th.ink) } else { (th.ink, th.canvas) };
    let module = f32::from(Size::QR_MODULE);
    let side = px(quiet_size(m.width, module, QUIET));
    let runs: Vec<QrRun> = m.runs();
    let paint = canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            window.paint_quad(fill(b, light));
            let origin = point(b.origin.x + px(module * QUIET as f32), b.origin.y + px(module * QUIET as f32));
            for r in &runs {
                let at = point(origin.x + px(module * r.x as f32), origin.y + px(module * r.y as f32));
                window.paint_quad(fill(Bounds { origin: at, size: size(px(module * r.len as f32), px(module)) }, dark));
            }
        },
    )
    .size_full();
    let code = div().id(e2e_id("qr", name)).w(side).h(side).flex_none().rounded(shape::radius(Corner::Card, cx)).overflow_hidden().child(paint);
    let mut root = div().flex().flex_col().items_center().gap(Space::MD).child(code);
    if let Some(l) = label {
        root = root.child(div().id(e2e_part("qr", name, "label")).child(caption(l, cx))).child(div().id(e2e_part("qr", name, "payload")).max_w(side).child(mono(SharedString::from(text.to_owned()), Tone::Secondary, cx).whitespace_normal().text_center()));
    }
    root
}
