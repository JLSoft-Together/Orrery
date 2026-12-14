use super::mau::mau_theme;
use serde_json::{json, Value};

pub const RANDOM_PALETTE_VERSION: u64 = 1;
pub const RANDOM_PINS_MAX: usize = 6;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RandomPaletteState {
    pub seed: u32,
    pub held: bool,
    pub pins: Vec<u32>,
    pub upcoming: Option<u32>,
}

pub type NextSeed<'a> = &'a mut dyn FnMut() -> u32;

fn as_seed(v: &Value) -> Option<u32> {
    let n = v.as_f64()?;
    if n.fract() == 0.0 && (0.0..=4294967295.0).contains(&n) {
        Some(n as u32)
    } else {
        None
    }
}

pub fn parse_random_palette(raw: Option<&str>) -> Option<RandomPaletteState> {
    let data: Value = serde_json::from_str(raw?).ok()?;
    let o = data.as_object()?;
    if o.get("v").and_then(Value::as_u64) != Some(RANDOM_PALETTE_VERSION) {
        return None;
    }
    let seed = as_seed(o.get("seed")?)?;
    let mut pins: Vec<u32> = Vec::new();
    if let Some(arr) = o.get("pins").and_then(Value::as_array) {
        for s in arr.iter().filter_map(as_seed) {
            if !pins.contains(&s) {
                pins.push(s);
            }
        }
    }
    pins.truncate(RANDOM_PINS_MAX);
    Some(RandomPaletteState {
        seed,
        held: o.get("held").and_then(Value::as_bool) == Some(true),
        pins,
        upcoming: o.get("upcoming").and_then(as_seed),
    })
}

pub fn random_palette_json(state: &RandomPaletteState) -> Value {
    let css = |seed: u32| {
        let t = mau_theme(seed);
        json!({ "light": t.light_css, "dark": t.dark_css })
    };
    json!({
        "v": RANDOM_PALETTE_VERSION,
        "seed": state.seed,
        "held": state.held,
        "pins": state.pins,
        "upcoming": state.upcoming,
        "css": css(state.seed),
        "upcomingCss": state.upcoming.map(css),
    })
}

pub fn serialize_random_palette(state: &RandomPaletteState) -> String {
    random_palette_json(state).to_string()
}

pub fn fresh_random_palette(next: NextSeed) -> RandomPaletteState {
    let seed = next();
    let upcoming = Some(next());
    RandomPaletteState { seed, held: false, pins: Vec::new(), upcoming }
}

pub fn launch_random_palette(stored: Option<&RandomPaletteState>, next: NextSeed) -> RandomPaletteState {
    let Some(st) = stored else {
        return fresh_random_palette(next);
    };
    if st.held {
        let upcoming = Some(st.upcoming.unwrap_or_else(&mut *next));
        return RandomPaletteState { upcoming, ..st.clone() };
    }
    let seed = st.upcoming.unwrap_or_else(&mut *next);
    let upcoming = Some(next());
    RandomPaletteState { seed, upcoming, ..st.clone() }
}

pub fn reshuffle_random_palette(state: &RandomPaletteState, next: NextSeed) -> RandomPaletteState {
    let seed = next();
    let upcoming = Some(next());
    RandomPaletteState { seed, held: false, upcoming, ..state.clone() }
}

pub fn hold_random_palette(state: &RandomPaletteState) -> RandomPaletteState {
    let mut pins = vec![state.seed];
    pins.extend(state.pins.iter().filter(|p| **p != state.seed));
    pins.truncate(RANDOM_PINS_MAX);
    RandomPaletteState { held: true, pins, ..state.clone() }
}

pub fn pick_random_pin(state: &RandomPaletteState, seed: u32) -> RandomPaletteState {
    if state.pins.contains(&seed) {
        RandomPaletteState { seed, held: true, ..state.clone() }
    } else {
        state.clone()
    }
}

pub fn drop_random_pin(state: &RandomPaletteState, seed: u32) -> RandomPaletteState {
    let pins: Vec<u32> = state.pins.iter().copied().filter(|p| *p != seed).collect();
    let held = state.held && pins.contains(&state.seed);
    RandomPaletteState { pins, held, ..state.clone() }
}
