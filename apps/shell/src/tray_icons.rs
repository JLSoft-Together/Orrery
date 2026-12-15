use tauri::image::Image;

use host_core::tray_state::{Look, TrayState, Variant};

macro_rules! png {
    ($v:literal, $s:literal, $n:literal) => {
        include_bytes!(concat!("../icons/tray/png/", $v, "_", $s, "_", $n, ".png")) as &[u8]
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

pub fn image(look: Look) -> Option<Image<'static>> {
    let rgba = image::load_from_memory(bytes(look)).ok()?.into_rgba8();
    let (w, h) = rgba.dimensions();
    Some(Image::new_owned(rgba.into_raw(), w, h))
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATES: [TrayState; 4] = [TrayState::Idle, TrayState::Running, TrayState::Needs, TrayState::Error];

    #[test]
    fn every_look_has_a_decodable_png_of_the_asked_size() {
        for variant in [Variant::Light, Variant::Dark] {
            for size in host_core::tray_state::SIZES {
                for state in STATES {
                    let img = image::load_from_memory(bytes(Look { state, variant, size })).unwrap();
                    assert_eq!((img.width(), img.height()), (size, size));
                }
            }
        }
        for state in STATES {
            let img = image::load_from_memory(bytes(Look { state, variant: Variant::Mid, size: 32 })).unwrap();
            assert_eq!(img.width(), 32);
        }
    }

    #[test]
    fn states_use_different_pictures() {
        let all = STATES.map(|state| bytes(Look { state, variant: Variant::Light, size: 16 }));
        for i in 0..all.len() {
            for j in i + 1..all.len() {
                assert_ne!(all[i], all[j]);
            }
        }
    }
}
