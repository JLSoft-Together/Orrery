use crate::ui::tokens::parts::Palette;
use gpui::Pixels;

pub fn frame_width(wide: bool, viewport_w: Pixels) -> Pixels {
    if wide { Palette::JUMP_W.min(viewport_w * Palette::JUMP_MAX_VW) } else { Palette::W.min(viewport_w * 0.9) }
}

pub fn top_offset(wide: bool, viewport_h: Pixels) -> Pixels {
    if wide { (viewport_h * Palette::JUMP_TOP).min(Palette::JUMP_TOP_MAX) } else { viewport_h * Palette::TOP }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(v: f32) -> Pixels {
        Pixels::from(v)
    }

    #[test]
    fn jump_is_900_wide_capped_at_96_percent_of_the_window() {
        assert_eq!(frame_width(true, p(1600.0)), p(900.0));
        assert_eq!(frame_width(true, p(800.0)), p(768.0));
        assert_eq!(frame_width(false, p(1600.0)), p(660.0));
        assert_eq!(frame_width(false, p(500.0)), p(450.0));
    }

    #[test]
    fn jump_sits_at_10_percent_capped_at_64_while_commands_keep_20_percent() {
        assert_eq!(top_offset(true, p(1000.0)), p(64.0));
        assert_eq!(top_offset(true, p(400.0)), p(40.0));
        assert_eq!(top_offset(false, p(800.0)), p(160.0));
    }
}
