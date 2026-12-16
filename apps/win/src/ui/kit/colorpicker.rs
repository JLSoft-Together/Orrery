use super::e2e::{e2e_id, e2e_part};
use crate::ui::theme::{Theme, theme};
use crate::ui::tokens::{Radius, Size, Space, Type};
use gpui::{App, Bounds, Hsla, MouseButton, MouseMoveEvent, Pixels, SharedString, Window, canvas, div, fill, point, prelude::*, px, size};
use std::cell::Cell;
use std::rc::Rc;
use ui_base::theme::color::{Hsv, Oklch, contrast, hex_to_hsv, hex_to_oklch, hex_to_rgb, hsv_to_hex, oklch_to_hex, parse_hex};

pub const PAD_COLS: usize = 24;
pub const PAD_ROWS: usize = 16;
pub const HUE_CELLS: usize = 36;
pub const MIN_CONTRAST: f64 = 4.5;

#[derive(Clone, Debug, PartialEq)]
pub struct ColorModel {
    hsv: Hsv,
    pub text: String,
    pub text_valid: bool,
}

impl ColorModel {
    pub fn from_hex(hex: &str) -> ColorModel {
        let hex = parse_hex(hex).unwrap_or_else(|| "#000000".to_owned());
        ColorModel { hsv: hex_to_hsv(&hex), text: hex, text_valid: true }
    }

    pub fn hex(&self) -> String {
        hsv_to_hex(self.hsv)
    }

    pub fn hsv(&self) -> Hsv {
        self.hsv
    }

    pub fn oklch(&self) -> Oklch {
        hex_to_oklch(&self.hex())
    }

    fn sync_text(&mut self) {
        self.text = self.hex();
        self.text_valid = true;
    }

    pub fn set_sv(&mut self, x: f64, y: f64) {
        self.hsv.s = x.clamp(0.0, 1.0);
        self.hsv.v = (1.0 - y).clamp(0.0, 1.0);
        self.sync_text();
    }

    pub fn set_hue(&mut self, x: f64) {
        self.hsv.h = (x.clamp(0.0, 1.0) * 360.0).min(359.999);
        self.sync_text();
    }

    pub fn set_oklch(&mut self, l: f64, c: f64, h: f64) {
        let hex = oklch_to_hex(Oklch { l: l.clamp(0.0, 1.0), c: c.max(0.0), h });
        let keep = self.hsv.h;
        self.hsv = hex_to_hsv(&hex);
        if self.hsv.s == 0.0 {
            self.hsv.h = keep;
        }
        self.sync_text();
    }

    pub fn set_text(&mut self, text: &str) -> bool {
        self.text = text.to_owned();
        match parse_hex(text) {
            Some(hex) => {
                let keep = self.hsv.h;
                self.hsv = hex_to_hsv(&hex);
                if self.hsv.s == 0.0 {
                    self.hsv.h = keep;
                }
                self.text_valid = true;
                true
            }
            None => {
                self.text_valid = false;
                false
            }
        }
    }

    pub fn contrast_with(&self, ground_hex: &str) -> f64 {
        contrast(hex_to_rgb(&self.hex()), hex_to_rgb(ground_hex))
    }

    pub fn meets(&self, ground_hex: &str) -> bool {
        self.contrast_with(ground_hex) >= MIN_CONTRAST
    }

    pub fn key(&mut self, key: &str, shift: bool) -> bool {
        let step = if shift { 0.1 } else { 0.01 };
        let Hsv { h, s, v } = self.hsv;
        match key {
            "left" => self.set_sv(s - step, 1.0 - v),
            "right" => self.set_sv(s + step, 1.0 - v),
            "up" => self.set_sv(s, 1.0 - (v + step)),
            "down" => self.set_sv(s, 1.0 - (v - step)),
            "pageup" => self.set_hue((h + if shift { 30.0 } else { 5.0 }).rem_euclid(360.0) / 360.0),
            "pagedown" => self.set_hue((h - if shift { 30.0 } else { 5.0 }).rem_euclid(360.0) / 360.0),
            _ => return false,
        }
        true
    }
}

pub fn hex_color(hex: &str) -> Hsla {
    let [r, g, b] = hex_to_rgb(hex);
    gpui::Rgba { r: r as f32, g: g as f32, b: b as f32, a: 1.0 }.into()
}

pub fn pad_cell(col: usize, row: usize, hue: f64) -> String {
    hsv_to_hex(Hsv { h: hue, s: (col as f64 + 0.5) / PAD_COLS as f64, v: 1.0 - (row as f64 + 0.5) / PAD_ROWS as f64 })
}

pub fn hue_cell(i: usize) -> String {
    hsv_to_hex(Hsv { h: (i as f64 + 0.5) * 360.0 / HUE_CELLS as f64, s: 1.0, v: 1.0 })
}

pub fn local(bounds: Bounds<Pixels>, pos: gpui::Point<Pixels>) -> (f64, f64) {
    let w = f64::from(f32::from(bounds.size.width)).max(1.0);
    let h = f64::from(f32::from(bounds.size.height)).max(1.0);
    ((f64::from(f32::from(pos.x - bounds.origin.x)) / w).clamp(0.0, 1.0), (f64::from(f32::from(pos.y - bounds.origin.y)) / h).clamp(0.0, 1.0))
}

type Change = Rc<dyn Fn(ColorModel, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct ColorPicker {
    name: SharedString,
    model: ColorModel,
    on_change: Option<Change>,
}

impl ColorPicker {
    pub fn new(name: impl Into<SharedString>, model: ColorModel) -> ColorPicker {
        ColorPicker { name: name.into(), model, on_change: None }
    }

    pub fn on_change(mut self, f: impl Fn(ColorModel, &mut Window, &mut App) + 'static) -> ColorPicker {
        self.on_change = Some(Rc::new(f));
        self
    }
}

fn surface(name: &SharedString, part: &str, dims: (Pixels, Pixels), model: &ColorModel, hue: bool, on: Option<Change>, th: &Theme) -> gpui::Stateful<gpui::Div> {
    let (w, h) = dims;
    let (th_line, th_ink) = (th.line_strong, th.ink);
    let bounds = Rc::new(Cell::new(Bounds::default()));
    let (b_paint, hue_now, cur) = (bounds.clone(), model.hsv().h, model.hsv());
    let paint = canvas(
        move |b, _, _| b_paint.set(b),
        move |b, _, window, _| {
            let (cols, rows) = if hue { (HUE_CELLS, 1) } else { (PAD_COLS, PAD_ROWS) };
            let (cw, ch) = (b.size.width / cols as f32, b.size.height / rows as f32);
            for r in 0..rows {
                for c in 0..cols {
                    let hex = if hue { hue_cell(c) } else { pad_cell(c, r, hue_now) };
                    let origin = point(b.origin.x + cw * c as f32, b.origin.y + ch * r as f32);
                    window.paint_quad(fill(Bounds { origin, size: size(cw + px(0.5), ch + px(0.5)) }, hex_color(&hex)));
                }
            }
            let (fx, fy) = if hue { (cur.h / 360.0, 0.5) } else { (cur.s, 1.0 - cur.v) };
            let mark = size(px(8.0), px(8.0));
            let at = point(b.origin.x + b.size.width * fx as f32 - mark.width / 2.0, b.origin.y + b.size.height * fy as f32 - mark.height / 2.0);
            window.paint_quad(gpui::outline(Bounds { origin: at, size: mark }, th_ink, gpui::BorderStyle::default()));
        },
    )
    .size_full();
    let mut el = div().id(e2e_part("colorpicker", name, part)).w(w).h(h).flex_none().rounded(Radius::TAG).border_1().border_color(th_line).overflow_hidden().cursor_crosshair().child(paint);
    if let Some(h) = on {
        let (h_move, b_move, m0) = (h.clone(), bounds.clone(), model.clone());
        let m1 = model.clone();
        let apply = move |mut m: ColorModel, pos: gpui::Point<Pixels>, b: Bounds<Pixels>| {
            let (x, y) = local(b, pos);
            if hue { m.set_hue(x) } else { m.set_sv(x, y) }
            m
        };
        let apply2 = apply;
        el = el
            .on_mouse_down(MouseButton::Left, move |ev, window, cx| h(apply(m0.clone(), ev.position, bounds.get()), window, cx))
            .on_mouse_move(move |ev: &MouseMoveEvent, window, cx| {
                if ev.pressed_button == Some(MouseButton::Left) {
                    h_move(apply2(m1.clone(), ev.position, b_move.get()), window, cx);
                }
            });
    }
    el
}

impl RenderOnce for ColorPicker {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let m = &self.model;
        let pad = surface(&self.name, "pad", (Size::OVERVIEW_W, Size::OVERVIEW_H), m, false, self.on_change.clone(), &th);
        let strip = surface(&self.name, "hue", (Size::OVERVIEW_W, Size::DOT * 2.0), m, true, self.on_change.clone(), &th);
        let swatch = div().id(e2e_part("colorpicker", &self.name, "swatch")).size(Size::CONTROL).flex_none().rounded(Radius::TAG).border_1().border_color(th.line_strong).bg(hex_color(&m.hex()));
        let o = m.oklch();
        let readout = format!("{}  L {:.2}  C {:.3}  H {:.0}", m.hex(), o.l, o.c, o.h);
        div()
            .id(e2e_id("colorpicker", &self.name))
            .flex()
            .flex_col()
            .gap(Space::MD)
            .w(Size::OVERVIEW_W)
            .child(pad)
            .child(strip)
            .child(div().flex().items_center().gap(Space::MD).child(swatch).child(div().id(e2e_part("colorpicker", &self.name, "readout")).text_size(Type::XS).text_color(th.ink_muted).child(SharedString::from(readout))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trips_through_hsv() {
        for hex in ["#ff0000", "#3a7bd5", "#000000", "#ffffff", "#7f7f7f"] {
            assert_eq!(ColorModel::from_hex(hex).hex(), hex);
        }
        assert_eq!(ColorModel::from_hex("#abc").hex(), "#aabbcc");
        assert_eq!(ColorModel::from_hex("garbage").hex(), "#000000");
    }

    #[test]
    fn pad_corners_map_to_saturation_and_value() {
        let mut m = ColorModel::from_hex("#ff0000");
        m.set_sv(0.0, 0.0);
        assert_eq!(m.hex(), "#ffffff");
        m.set_sv(1.0, 1.0);
        assert_eq!(m.hex(), "#000000");
        m.set_sv(1.0, 0.0);
        assert_eq!(m.hex(), "#ff0000");
        m.set_sv(9.0, -4.0);
        assert_eq!(m.hex(), "#ff0000");
    }

    #[test]
    fn hue_strip_changes_hue_only() {
        let mut m = ColorModel::from_hex("#ff0000");
        m.set_hue(1.0 / 3.0);
        assert_eq!(m.hex(), "#00ff00");
        m.set_hue(2.0 / 3.0);
        assert_eq!(m.hex(), "#0000ff");
    }

    #[test]
    fn text_edit_validates_and_keeps_hue_on_grey() {
        let mut m = ColorModel::from_hex("#0000ff");
        assert!(!m.set_text("#12"));
        assert!(!m.text_valid);
        assert_eq!(m.hex(), "#0000ff");
        assert!(m.set_text("808080"));
        assert!(m.text_valid);
        assert_eq!(m.hsv().h, 240.0);
        assert_eq!(m.hex(), "#808080");
    }

    #[test]
    fn oklch_setter_lands_in_gamut_and_contrast_is_reported() {
        let mut m = ColorModel::from_hex("#3a7bd5");
        m.set_oklch(0.2, 0.05, 260.0);
        let o = m.oklch();
        assert!((o.l - 0.2).abs() < 0.03);
        assert!(m.meets("#ffffff"));
        assert!(!m.meets("#000000"));
        assert!((ColorModel::from_hex("#000000").contrast_with("#ffffff") - 21.0).abs() < 0.01);
    }

    #[test]
    fn arrow_and_page_keys_nudge() {
        let mut m = ColorModel::from_hex("#808080");
        assert!(m.key("right", false));
        assert!(m.hsv().s > 0.0);
        let h = m.hsv().h;
        assert!(m.key("pageup", true));
        assert!((m.hsv().h - h - 30.0).abs() < 0.01 || m.hsv().s == 0.0);
        assert!(!m.key("x", false));
    }
}
