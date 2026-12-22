use super::term_palette;
use super::theme::{Theme, hsla};
use gpui::{Hsla, Rgba};
use ui_base::term_palette::Rgba8;

pub const SIDE_STEP: f32 = 0.05;

fn rgb8(c: Hsla) -> Rgba8 {
    let r = Rgba::from(c);
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Rgba8::rgb(q(r.r), q(r.g), q(r.b))
}

pub fn within_step(side: Hsla, canvas: Hsla) -> Hsla {
    let delta = side.l - canvas.l;
    if delta.abs() <= SIDE_STEP {
        return side;
    }
    Hsla { l: canvas.l + SIDE_STEP * delta.signum(), ..side }
}

impl Theme {
    pub(super) fn seamless(mut self) -> Theme {
        let (canvas, dark) = (rgb8(self.canvas), self.is_dark());
        self.chrome = within_step(self.chrome, self.canvas);
        self.extra.side_right = self.chrome;
        self.extra.app_canvas = self.canvas;
        self.term = term_palette::on_canvas(self.term, canvas, dark);
        self.well = hsla(self.term.bg);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::{ThemeId, contrast_ratio};

    #[test]
    fn strip_breadcrumb_and_terminal_well_are_one_surface_in_every_theme() {
        for id in ThemeId::ALL {
            let t = Theme::load(id);
            assert_eq!(t.extra.app_canvas, t.canvas, "{} strip", id.as_str());
            assert_eq!(t.well, t.canvas, "{} well", id.as_str());
            assert_eq!(hsla(t.term.bg), t.canvas, "{} term", id.as_str());
        }
    }

    #[test]
    fn sidebar_stays_within_one_defined_step_of_the_terminal_surface() {
        for id in ThemeId::ALL {
            let t = Theme::load(id);
            assert!((t.chrome.l - t.well.l).abs() <= SIDE_STEP + 0.002, "{} chrome {:?} well {:?}", id.as_str(), t.chrome, t.well);
            assert!((t.extra.side_right.l - t.well.l).abs() <= SIDE_STEP + 0.002, "{} side_right", id.as_str());
            assert!(contrast_ratio(t.chrome, t.well) <= 1.35, "{} contrast", id.as_str());
        }
    }

    #[test]
    fn terminal_text_stays_readable_on_the_shared_surface() {
        for id in ThemeId::ALL {
            let t = Theme::load(id);
            assert!(contrast_ratio(hsla(t.term.fg), t.well) >= 4.5, "{} fg", id.as_str());
            for i in [1usize, 2, 4, 5, 6, 9, 10, 12, 13, 14] {
                assert!(contrast_ratio(hsla(t.term.ansi[i]), t.well) >= 3.0, "{} ansi {i}", id.as_str());
            }
        }
    }

    #[test]
    fn the_step_keeps_direction_and_leaves_close_colors_alone() {
        let canvas = Hsla { h: 0.6, s: 0.1, l: 0.1, a: 1.0 };
        let near = Hsla { l: 0.13, ..canvas };
        let far = Hsla { l: 0.4, ..canvas };
        assert_eq!(within_step(near, canvas), near);
        assert!((within_step(far, canvas).l - (0.1 + SIDE_STEP)).abs() < 1e-6);
        let light = Hsla { l: 0.97, ..canvas };
        assert!((within_step(Hsla { l: 0.5, ..light }, light).l - (0.97 - SIDE_STEP)).abs() < 1e-6);
    }
}
