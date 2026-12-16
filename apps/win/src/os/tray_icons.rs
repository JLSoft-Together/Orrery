use super::tray_menu::{IconState, IconTheme, TrayIcon};

const SIZES: [u32; 4] = [16, 20, 24, 32];

macro_rules! png {
    ($v:literal, $s:literal, $n:literal) => {
        include_bytes!(concat!("../../assets/tray/", $v, "_", $s, "_", $n, ".png")) as &[u8]
    };
}

macro_rules! set {
    ($v:literal, $s:literal) => {
        [png!($v, $s, "idle"), png!($v, $s, "running"), png!($v, $s, "needs"), png!($v, $s, "error")]
    };
}

static LIGHT_16: [&[u8]; 4] = set!("light", "16");
static LIGHT_20: [&[u8]; 4] = set!("light", "20");
static LIGHT_24: [&[u8]; 4] = set!("light", "24");
static LIGHT_32: [&[u8]; 4] = set!("light", "32");
static DARK_16: [&[u8]; 4] = set!("dark", "16");
static DARK_20: [&[u8]; 4] = set!("dark", "20");
static DARK_24: [&[u8]; 4] = set!("dark", "24");
static DARK_32: [&[u8]; 4] = set!("dark", "32");
static MID_32: [&[u8]; 4] = set!("mid", "32");

fn table(theme: IconTheme, size: u32) -> &'static [&'static [u8]; 4] {
    match (theme, size) {
        (IconTheme::Light, 16) => &LIGHT_16,
        (IconTheme::Light, 20) => &LIGHT_20,
        (IconTheme::Light, 24) => &LIGHT_24,
        (IconTheme::Light, _) => &LIGHT_32,
        (IconTheme::Dark, 16) => &DARK_16,
        (IconTheme::Dark, 20) => &DARK_20,
        (IconTheme::Dark, 24) => &DARK_24,
        (IconTheme::Dark, _) => &DARK_32,
        (IconTheme::Mid, _) => &MID_32,
    }
}

fn index(state: IconState) -> usize {
    match state {
        IconState::Idle => 0,
        IconState::Running => 1,
        IconState::Needs => 2,
        IconState::Error => 3,
    }
}

pub fn bytes(look: TrayIcon) -> &'static [u8] {
    table(look.theme, look.size)[index(look.state)]
}

pub fn pixel_size(look: TrayIcon) -> u32 {
    if look.theme == IconTheme::Mid { 32 } else { look.size }
}

pub fn all_looks() -> Vec<TrayIcon> {
    let mut out = Vec::new();
    for theme in [IconTheme::Light, IconTheme::Dark, IconTheme::Mid] {
        for size in SIZES {
            for state in [IconState::Idle, IconState::Running, IconState::Needs, IconState::Error] {
                out.push(TrayIcon { state, theme, size });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dims(b: &[u8]) -> (u32, u32) {
        (u32::from_be_bytes(b[16..20].try_into().unwrap()), u32::from_be_bytes(b[20..24].try_into().unwrap()))
    }

    #[test]
    fn every_look_has_a_png_of_its_pixel_size() {
        let looks = all_looks();
        assert_eq!(looks.len(), 48);
        for look in looks {
            let b = bytes(look);
            assert_eq!(&b[..8], b"\x89PNG\r\n\x1a\n", "{look:?}");
            let s = pixel_size(look);
            assert_eq!(dims(b), (s, s), "{look:?}");
        }
    }

    #[test]
    fn four_states_use_four_different_images() {
        let mut seen = std::collections::HashSet::new();
        for state in [IconState::Idle, IconState::Running, IconState::Needs, IconState::Error] {
            seen.insert(bytes(TrayIcon { state, theme: IconTheme::Dark, size: 16 }));
        }
        assert_eq!(seen.len(), 4);
    }
}
