use std::cell::Cell;
use std::rc::Rc;

pub const TOP: u8 = 5;
const SLACK: f32 = 0.5;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fit {
    pub level: u8,
    pub need: [f32; TOP as usize + 1],
    pub crumb: f32,
    pub right: f32,
    pub inner: f32,
    pub tail: f32,
}

pub type FitSlot = Rc<Cell<Fit>>;

pub fn tools_in_menu(level: u8) -> bool {
    level >= 1
}

pub fn icons_only(level: u8) -> bool {
    level >= 2
}

pub fn chips_in_menu(level: u8) -> bool {
    level >= 3
}

pub fn crumb_free(level: u8) -> bool {
    level >= 4
}

pub fn tight(level: u8) -> bool {
    level >= TOP
}

fn reserve(level: u8, crumb_min: f32) -> f32 {
    if crumb_free(level) { 0.0 } else { crumb_min }
}

impl Fit {
    pub fn space(&self, level: u8, crumb_min: f32) -> f32 {
        self.crumb + self.right - reserve(level, crumb_min)
    }

    pub fn settle(&mut self, gap: f32, crumb_min: f32) -> bool {
        let now = self.inner + self.tail + gap;
        let at = self.level as usize;
        self.need[at] = now;
        if now > self.space(self.level, crumb_min) + SLACK && self.level < TOP {
            self.level += 1;
            return true;
        }
        if self.level > 0 {
            let below = self.level - 1;
            let need = self.need[below as usize];
            if need > 0.0 && need + SLACK < self.space(below, crumb_min) {
                self.level = below;
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fit(level: u8, crumb: f32, right: f32, inner: f32, tail: f32) -> Fit {
        Fit { level, crumb, right, inner, tail, ..Fit::default() }
    }

    #[test]
    fn a_wide_header_keeps_everything() {
        let mut f = fit(0, 400.0, 300.0, 250.0, 40.0);
        assert!(!f.settle(4.0, 96.0));
        assert_eq!(f.level, 0);
        assert_eq!(f.need[0], 294.0);
    }

    #[test]
    fn a_narrow_header_folds_one_step_per_frame() {
        let mut f = fit(0, 96.0, 150.0, 300.0, 40.0);
        assert!(f.settle(4.0, 96.0));
        assert_eq!(f.level, 1);
        f.inner = 200.0;
        assert!(f.settle(4.0, 96.0));
        assert_eq!(f.level, 2);
    }

    #[test]
    fn the_crumb_gives_its_reserve_only_at_level_four() {
        let f = fit(3, 96.0, 100.0, 0.0, 0.0);
        assert_eq!(f.space(3, 96.0), 100.0);
        assert_eq!(f.space(4, 96.0), 196.0);
    }

    #[test]
    fn it_stops_at_the_top_level() {
        let mut f = fit(TOP, 0.0, 10.0, 500.0, 50.0);
        assert!(!f.settle(4.0, 96.0));
        assert_eq!(f.level, TOP);
    }

    #[test]
    fn it_unfolds_once_the_wider_layout_fits_again() {
        let mut f = fit(1, 96.0, 150.0, 120.0, 20.0);
        f.need[0] = 400.0;
        assert!(!f.settle(4.0, 96.0));
        assert_eq!(f.level, 1);
        f.crumb = 500.0;
        assert!(f.settle(4.0, 96.0));
        assert_eq!(f.level, 0);
    }

    #[test]
    fn an_unmeasured_level_never_unfolds() {
        let mut f = fit(1, 900.0, 900.0, 10.0, 10.0);
        assert!(!f.settle(4.0, 96.0));
        assert_eq!(f.level, 1);
    }

    #[test]
    fn level_flags_turn_on_in_order() {
        let flags = |l: u8| [tools_in_menu(l), icons_only(l), chips_in_menu(l), crumb_free(l), tight(l)];
        assert_eq!(flags(0), [false; 5]);
        assert_eq!(flags(1), [true, false, false, false, false]);
        assert_eq!(flags(3), [true, true, true, false, false]);
        assert_eq!(flags(5), [true; 5]);
    }
}
