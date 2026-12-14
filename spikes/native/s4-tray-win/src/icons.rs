use crate::tray_state::{Look, TrayState, Variant};

macro_rules! png {
    ($v:literal, $s:literal, $n:literal) => {
        include_bytes!(concat!("../../../../apps/shell/icons/tray/png/", $v, "_", $s, "_", $n, ".png")) as &[u8]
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

fn table(variant: Variant, size: u32) -> &'static [&'static [u8]; 4] {
    match (variant, size) {
        (Variant::Light, 16) => &LIGHT_16,
        (Variant::Light, 20) => &LIGHT_20,
        (Variant::Light, 24) => &LIGHT_24,
        (Variant::Light, _) => &LIGHT_32,
        (Variant::Dark, 16) => &DARK_16,
        (Variant::Dark, 20) => &DARK_20,
        (Variant::Dark, 24) => &DARK_24,
        (Variant::Dark, _) => &DARK_32,
        (Variant::Mid, _) => &MID_32,
    }
}

fn index(state: TrayState) -> usize {
    match state {
        TrayState::Idle => 0,
        TrayState::Running => 1,
        TrayState::Needs => 2,
        TrayState::Error => 3,
    }
}

pub fn bytes(look: Look) -> &'static [u8] {
    table(look.variant, look.size)[index(look.state)]
}

pub fn all_looks() -> Vec<Look> {
    let mut out = Vec::new();
    for variant in [Variant::Light, Variant::Dark, Variant::Mid] {
        for size in crate::tray_state::SIZES {
            for state in [TrayState::Idle, TrayState::Running, TrayState::Needs, TrayState::Error] {
                out.push(Look { state, variant, size });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_dims(b: &[u8]) -> (u32, u32) {
        (u32::from_be_bytes(b[16..20].try_into().unwrap()), u32::from_be_bytes(b[20..24].try_into().unwrap()))
    }

    #[test]
    fn every_embedded_icon_is_a_png() {
        for look in all_looks() {
            let b = bytes(look);
            assert_eq!(&b[..8], b"\x89PNG\r\n\x1a\n", "{look:?}");
        }
    }

    #[test]
    fn light_and_dark_icons_match_the_requested_size() {
        for look in all_looks().into_iter().filter(|l| l.variant != Variant::Mid) {
            assert_eq!(png_dims(bytes(look)), (look.size, look.size), "{look:?}");
        }
    }

    #[test]
    fn mid_variant_is_always_32() {
        for look in all_looks().into_iter().filter(|l| l.variant == Variant::Mid) {
            assert_eq!(png_dims(bytes(look)), (32, 32));
        }
    }

    #[test]
    fn four_states_by_three_variants_by_four_sizes() {
        assert_eq!(all_looks().len(), 48);
    }
}
