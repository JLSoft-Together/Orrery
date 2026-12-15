pub const FLASHW_STOP: u32 = 0;
pub const FLASHW_TRAY: u32 = 2;
pub const FLASHW_ALL: u32 = 3;
pub const FLASHW_TIMERNOFG: u32 = 12;
pub const TRAY_MAX: usize = 8;
pub const TRAY_LABEL_MAX: usize = 60;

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrayItem {
    pub machine: String,
    pub id: String,
    pub label: String,
}

pub fn tray_label(name: &str, reason: Option<&str>) -> String {
    let base = match reason.map(str::trim).filter(|r| !r.is_empty()) {
        Some(r) => format!("{name}: {r}"),
        None => name.to_owned(),
    };
    let one: String = base.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let clean = one.replace('&', "&&");
    if clean.chars().count() <= TRAY_LABEL_MAX {
        return clean;
    }
    let mut cut: String = clean.chars().take(TRAY_LABEL_MAX - 1).collect();
    if cut.ends_with('&') && !cut.ends_with("&&") {
        cut.pop();
    }
    cut.push('\u{2026}');
    cut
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
    fn tray_labels_are_one_line_escaped_and_clipped() {
        assert_eq!(tray_label("api", Some("Allow Bash?")), "api: Allow Bash?");
        assert_eq!(tray_label("a&b", None), "a&&b");
        assert_eq!(tray_label("x", Some("line1\nline2")), "x: line1 line2");
        let long = tray_label(&"n".repeat(80), Some("why"));
        assert_eq!(long.chars().count(), TRAY_LABEL_MAX);
        assert!(long.ends_with('\u{2026}'));
        assert_eq!(overlay_count(0, true), 1);
        assert_eq!(overlay_count(0, false), 0);
        assert_eq!(overlay_count(4, true), 4);
    }
}
