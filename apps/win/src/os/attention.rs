pub const FLASHW_STOP: u32 = 0;
pub const FLASHW_TRAY: u32 = 2;
pub const FLASHW_ALL: u32 = 3;
pub const FLASHW_TIMERNOFG: u32 = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flash {
    Once,
    UntilFocus,
    Stop,
}

pub fn flash_flags(kind: Flash) -> (u32, u32) {
    match kind {
        Flash::Once => (FLASHW_TRAY, 1),
        Flash::UntilFocus => (FLASHW_ALL | FLASHW_TIMERNOFG, 0),
        Flash::Stop => (FLASHW_STOP, 0),
    }
}

pub fn should_flash(kind: Flash, window_active: bool) -> bool {
    kind == Flash::Stop || !window_active
}

pub fn badge_label(count: usize) -> String {
    match count {
        0 => String::new(),
        n if n > 9 => "9+".to_owned(),
        n => n.to_string(),
    }
}

pub fn overlay_count(count: usize, attention: bool) -> usize {
    if count == 0 && attention { 1 } else { count }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flash_kinds_map_to_win32_flags() {
        assert_eq!(flash_flags(Flash::Once), (2, 1));
        assert_eq!(flash_flags(Flash::UntilFocus), (15, 0));
        assert_eq!(flash_flags(Flash::Stop), (0, 0));
    }

    #[test]
    fn flash_only_when_window_is_in_background_but_stop_always_passes() {
        assert!(should_flash(Flash::Once, false));
        assert!(should_flash(Flash::UntilFocus, false));
        assert!(!should_flash(Flash::Once, true));
        assert!(!should_flash(Flash::UntilFocus, true));
        assert!(should_flash(Flash::Stop, true));
    }

    #[test]
    fn badge_label_follows_waiting_count() {
        assert_eq!(badge_label(0), "");
        assert_eq!(badge_label(1), "1");
        assert_eq!(badge_label(9), "9");
        assert_eq!(badge_label(10), "9+");
        assert_eq!(overlay_count(3, false), 3);
        assert_eq!(badge_label(overlay_count(0, true)), "1");
        assert_eq!(badge_label(overlay_count(0, false)), "");
    }

    #[test]
    fn overlay_count_shows_one_for_attention_without_a_count() {
        assert_eq!(overlay_count(0, true), 1);
        assert_eq!(overlay_count(0, false), 0);
        assert_eq!(overlay_count(4, true), 4);
    }
}
