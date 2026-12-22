use super::colorpicker::local;
use super::e2e::{e2e_id, e2e_part};
use crate::ui::theme::theme;
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::{Size};
use gpui::{App, Bounds, FocusHandle, ImageSource, KeyDownEvent, MouseButton, MouseMoveEvent, ObjectFit, SharedString, Window, canvas, div, fill, img, point, prelude::*, px, relative, size};
use std::cell::Cell;
use std::rc::Rc;

pub const KEY_STEP: f32 = 0.02;
pub const KEY_STEP_BIG: f32 = 0.1;
pub const DIFF_BLOCK: u32 = 16;
pub const DIFF_THRESHOLD: u8 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompareMode {
    Slider,
    Onion,
    Diff,
}

impl CompareMode {
    pub const ALL: [CompareMode; 3] = [CompareMode::Slider, CompareMode::Onion, CompareMode::Diff];

    pub fn next(self) -> CompareMode {
        match self {
            CompareMode::Slider => CompareMode::Onion,
            CompareMode::Onion => CompareMode::Diff,
            CompareMode::Diff => CompareMode::Slider,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompareModel {
    pub mode: CompareMode,
    pub pos: f32,
}

impl CompareModel {
    pub fn new(mode: CompareMode) -> CompareModel {
        CompareModel { mode, pos: 0.5 }
    }

    pub fn set_pos(&mut self, p: f32) -> bool {
        let next = p.clamp(0.0, 1.0);
        let changed = (next - self.pos).abs() > f32::EPSILON;
        self.pos = next;
        changed
    }

    pub fn value_now(&self) -> u32 {
        (self.pos * 100.0).round() as u32
    }

    pub fn key(&mut self, key: &str, shift: bool) -> bool {
        let step = if shift { KEY_STEP_BIG } else { KEY_STEP };
        match key {
            "left" | "down" => self.set_pos(self.pos - step),
            "right" | "up" => self.set_pos(self.pos + step),
            "home" => self.set_pos(0.0),
            "end" => self.set_pos(1.0),
            "m" => {
                self.mode = self.mode.next();
                true
            }
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiffBlock {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct DiffReport {
    pub blocks: Vec<DiffBlock>,
    pub total_blocks: usize,
    pub changed_pixels: u64,
}

impl DiffReport {
    pub fn identical(&self) -> bool {
        self.changed_pixels == 0
    }
}

pub fn diff_blocks(a: &[u8], b: &[u8], width: u32, height: u32, block: u32, threshold: u8) -> DiffReport {
    let need = width as usize * height as usize * 4;
    if a.len() < need || b.len() < need || block == 0 || width == 0 || height == 0 {
        return DiffReport::default();
    }
    let (bx, by) = (width.div_ceil(block), height.div_ceil(block));
    let mut report = DiffReport { total_blocks: (bx * by) as usize, ..DiffReport::default() };
    for j in 0..by {
        for i in 0..bx {
            let (x0, y0) = (i * block, j * block);
            let (x1, y1) = ((x0 + block).min(width), (y0 + block).min(height));
            let mut hit = 0u64;
            for y in y0..y1 {
                for x in x0..x1 {
                    let at = (y as usize * width as usize + x as usize) * 4;
                    let d = (0..4).map(|c| a[at + c].abs_diff(b[at + c])).max().unwrap_or(0);
                    hit += u64::from(d > threshold);
                }
            }
            if hit > 0 {
                report.changed_pixels += hit;
                report.blocks.push(DiffBlock { x: x0, y: y0, w: x1 - x0, h: y1 - y0 });
            }
        }
    }
    report
}

pub fn contain(box_w: f32, box_h: f32, width: u32, height: u32) -> (f32, f32, f32) {
    let (w, h) = (width.max(1) as f32, height.max(1) as f32);
    let scale = (box_w / w).min(box_h / h);
    ((box_w - w * scale) / 2.0, (box_h - h * scale) / 2.0, scale)
}

type Change = Rc<dyn Fn(CompareModel, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct ImageCompare {
    name: SharedString,
    model: CompareModel,
    a: ImageSource,
    b: ImageSource,
    diff: Rc<DiffReport>,
    image_size: (u32, u32),
    focus: Option<FocusHandle>,
    on_change: Option<Change>,
}

impl ImageCompare {
    pub fn new(name: impl Into<SharedString>, model: CompareModel, a: ImageSource, b: ImageSource) -> ImageCompare {
        ImageCompare { name: name.into(), model, a, b, diff: Rc::new(DiffReport::default()), image_size: (1, 1), focus: None, on_change: None }
    }

    pub fn diff(mut self, report: Rc<DiffReport>, width: u32, height: u32) -> ImageCompare {
        self.diff = report;
        self.image_size = (width.max(1), height.max(1));
        self
    }

    pub fn focus(mut self, h: FocusHandle) -> ImageCompare {
        self.focus = Some(h);
        self
    }

    pub fn on_change(mut self, f: impl Fn(CompareModel, &mut Window, &mut App) + 'static) -> ImageCompare {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for ImageCompare {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let m = self.model;
        let fit = |s: ImageSource| img(s).object_fit(ObjectFit::Contain).size_full();
        let layer = || div().absolute().top_0().left_0().size_full();
        let mut stage = div().id(e2e_part("imagecompare", &self.name, "stage")).relative().size_full().overflow_hidden().rounded(shape::radius(Corner::Card, cx)).bg(th.well).child(layer().child(fit(self.a)));
        stage = match m.mode {
            CompareMode::Slider => {
                let p = m.pos.max(0.01);
                let clip = div().absolute().top_0().left_0().h_full().w(relative(p)).overflow_hidden().child(div().h_full().w(relative(1.0 / p)).child(fit(self.b)));
                let bar = div().id(e2e_part("imagecompare", &self.name, "bar")).absolute().top_0().bottom_0().left(relative(m.pos)).w(Size::CARET).bg(th.accent);
                stage.child(clip).child(bar)
            }
            CompareMode::Onion => stage.child(layer().opacity(m.pos).child(fit(self.b))),
            CompareMode::Diff => {
                let (report, (w, h), tint) = (self.diff.clone(), self.image_size, th.error.opacity(0.45));
                stage.child(
                    canvas(
                        |_, _, _| (),
                        move |b, _, window, _| {
                            let (left, top, scale) = contain(f32::from(b.size.width), f32::from(b.size.height), w, h);
                            let (sx, sy) = (px(scale), px(scale));
                            for d in &report.blocks {
                                let origin = point(b.origin.x + px(left) + sx * d.x as f32, b.origin.y + px(top) + sy * d.y as f32);
                                window.paint_quad(fill(Bounds { origin, size: size(sx * d.w as f32, sy * d.h as f32) }, tint));
                            }
                        },
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
                )
            }
        };
        let bounds = Rc::new(Cell::new(Bounds::default()));
        let b_paint = bounds.clone();
        stage = stage.child(canvas(move |b, _, _| b_paint.set(b), |_, _, _, _| ()).absolute().top_0().left_0().size_full());
        let mut root = div().id(e2e_id("imagecompare", &self.name)).w_full().h(Size::SHOT_H).min_h(px(0.0)).flex().flex_col();
        if let Some(f) = &self.focus {
            root = root.track_focus(f);
        }
        if let Some(h) = self.on_change {
            let (hk, hd, hm) = (h.clone(), h.clone(), h);
            let (bd, bm) = (bounds.clone(), bounds);
            root = root
                .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    let mut next = m;
                    if next.key(ev.keystroke.key.as_str(), ev.keystroke.modifiers.shift) {
                        cx.stop_propagation();
                        hk(next, window, cx);
                    }
                })
                .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                    let mut next = m;
                    if next.mode != CompareMode::Diff && next.set_pos(local(bd.get(), ev.position).0 as f32) {
                        hd(next, window, cx);
                    }
                })
                .on_mouse_move(move |ev: &MouseMoveEvent, window, cx| {
                    let mut next = m;
                    if ev.pressed_button == Some(MouseButton::Left) && next.mode != CompareMode::Diff && next.set_pos(local(bm.get(), ev.position).0 as f32) {
                        hm(next, window, cx);
                    }
                });
        }
        root.child(div().flex_1().min_h(px(0.0)).child(stage))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: u32, h: u32, v: u8) -> Vec<u8> {
        vec![v; (w * h * 4) as usize]
    }

    #[test]
    fn identical_images_have_no_blocks() {
        let r = diff_blocks(&solid(40, 40, 9), &solid(40, 40, 9), 40, 40, 16, 16);
        assert!(r.identical() && r.blocks.is_empty());
        assert_eq!(r.total_blocks, 9);
    }

    #[test]
    fn one_changed_pixel_marks_its_block_only() {
        let a = solid(40, 40, 0);
        let mut b = a.clone();
        let at = (35 * 40 + 37) * 4;
        b[at] = 255;
        let r = diff_blocks(&a, &b, 40, 40, 16, 16);
        assert_eq!(r.blocks, vec![DiffBlock { x: 32, y: 32, w: 8, h: 8 }]);
        assert_eq!(r.changed_pixels, 1);
    }

    #[test]
    fn small_noise_under_threshold_is_ignored() {
        let a = solid(16, 16, 100);
        let b = solid(16, 16, 110);
        assert!(diff_blocks(&a, &b, 16, 16, 16, 16).identical());
        assert!(!diff_blocks(&a, &b, 16, 16, 16, 5).identical());
    }

    #[test]
    fn short_buffers_yield_empty_report() {
        assert_eq!(diff_blocks(&[0; 8], &[0; 8], 40, 40, 16, 16), DiffReport::default());
    }

    #[test]
    fn diff_blocks_follow_the_letterboxed_picture() {
        assert_eq!(contain(400.0, 200.0, 100, 100), (100.0, 0.0, 2.0));
        assert_eq!(contain(200.0, 400.0, 100, 100), (0.0, 100.0, 2.0));
    }

    #[test]
    fn keys_move_slider_cycle_mode() {
        let mut m = CompareModel::new(CompareMode::Slider);
        assert!(m.key("right", false));
        assert_eq!(m.value_now(), 52);
        assert!(m.key("left", true));
        assert_eq!(m.value_now(), 42);
        assert!(m.key("end", false));
        assert!(!m.key("right", false));
        assert!(m.key("home", false));
        assert_eq!(m.pos, 0.0);
        assert!(m.key("m", false));
        assert_eq!(m.mode, CompareMode::Onion);
        assert_eq!(CompareMode::Diff.next(), CompareMode::Slider);
    }
}
