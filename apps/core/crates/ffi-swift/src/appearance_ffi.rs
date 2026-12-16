use std::time::{SystemTime, UNIX_EPOCH};

use ui_base::theme::custom::{auto_glow_colors, build_custom_theme, effective_tint, push_recent, parse_custom_theme, serialize_custom_theme, CustomThemeConfig};
use ui_base::theme::mau::mau_theme;
use ui_base::theme::random::{
    drop_random_pin, fresh_random_palette, hold_random_palette, launch_random_palette, parse_random_palette, pick_random_pin, reshuffle_random_palette, serialize_random_palette, RandomPaletteState,
};
use ui_base::theme::resolve::db;

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct CustomThemeDto {
    pub seed: String,
    pub accent: String,
    pub glow_a: String,
    pub glow_b: String,
    pub tint: String,
    pub auto_glow: bool,
    pub clarity: f64,
    pub recent: Vec<String>,
    pub adjusted_light: bool,
    pub adjusted_dark: bool,
    pub json: String,
}

#[derive(Clone, Debug, Default, PartialEq, uniffi::Record)]
pub struct CustomPatchDto {
    pub accent: Option<String>,
    pub glow_a: Option<String>,
    pub glow_b: Option<String>,
    pub tint: Option<String>,
    pub auto_glow: Option<bool>,
    pub clarity: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct PaletteSeedDto {
    pub id: String,
    pub accent: String,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RandomPinDto {
    pub seed: u32,
    pub canvas_light: String,
    pub accent_light: String,
    pub canvas_dark: String,
    pub accent_dark: String,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct RandomPaletteDto {
    pub seed: u32,
    pub held: bool,
    pub pins: Vec<RandomPinDto>,
    pub json: String,
}

fn clock_seed() -> u64 {
    let n = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0x9e37_79b9_7f4a_7c15);
    n ^ 0x9e37_79b9_7f4a_7c15
}

fn seeder() -> impl FnMut() -> u32 {
    let mut s = clock_seed() | 1;
    move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 16) as u32
    }
}

fn parse_custom(json: Option<&str>) -> CustomThemeConfig {
    let d = db();
    parse_custom_theme(json, &|id| d.is_palette(id)).unwrap_or_else(|| d.seed_custom("mist", &[]))
}

fn custom_dto(cfg: &CustomThemeConfig) -> CustomThemeDto {
    let theme = build_custom_theme(cfg);
    let (auto_a, auto_b) = auto_glow_colors(&cfg.accent);
    let glow_a = if !cfg.auto_glow { cfg.glow_a.clone().unwrap_or_else(|| auto_a.clone()) } else { auto_a };
    let glow_b = if !cfg.auto_glow { cfg.glow_b.clone().unwrap_or_else(|| auto_b.clone()) } else { auto_b };
    CustomThemeDto {
        seed: cfg.seed.clone(),
        accent: cfg.accent.clone(),
        glow_a,
        glow_b,
        tint: effective_tint(cfg),
        auto_glow: cfg.auto_glow,
        clarity: cfg.clarity,
        recent: cfg.recent.clone(),
        adjusted_light: theme.light.adjusted,
        adjusted_dark: theme.dark.adjusted,
        json: serialize_custom_theme(cfg),
    }
}

#[uniffi::export]
pub fn theme_custom_info(json: Option<String>) -> CustomThemeDto {
    custom_dto(&parse_custom(json.as_deref()))
}

#[uniffi::export]
pub fn theme_custom_seed(palette_id: String, json: Option<String>) -> CustomThemeDto {
    let recent = parse_custom(json.as_deref()).recent;
    custom_dto(&db().seed_custom(&palette_id, &recent))
}

#[uniffi::export]
pub fn theme_custom_edit(json: Option<String>, patch: CustomPatchDto) -> CustomThemeDto {
    let mut cfg = parse_custom(json.as_deref());
    if let Some(v) = patch.accent.as_deref().and_then(ui_base::theme::color::parse_hex) {
        cfg.accent = v;
    }
    if let Some(v) = patch.glow_a.as_deref().and_then(ui_base::theme::color::parse_hex) {
        cfg.glow_a = Some(v);
    }
    if let Some(v) = patch.glow_b.as_deref().and_then(ui_base::theme::color::parse_hex) {
        cfg.glow_b = Some(v);
    }
    if let Some(v) = patch.tint.as_deref().and_then(ui_base::theme::color::parse_hex) {
        cfg.tint = Some(v);
    }
    if let Some(v) = patch.auto_glow {
        cfg.auto_glow = v;
    }
    if let Some(v) = patch.clarity.filter(|c| c.is_finite()) {
        cfg.clarity = v.clamp(0.0, 100.0).round();
    }
    custom_dto(&cfg)
}

#[uniffi::export]
pub fn theme_custom_commit_recent(json: Option<String>, hex: String) -> CustomThemeDto {
    let mut cfg = parse_custom(json.as_deref());
    cfg.recent = push_recent(&cfg.recent, &hex);
    custom_dto(&cfg)
}

#[uniffi::export]
pub fn theme_palette_seeds() -> Vec<PaletteSeedDto> {
    let d = db();
    let mut ids: Vec<&str> = d.ids().filter(|id| d.is_palette(id) && *id != "custom" && *id != "random").collect();
    ids.sort_by_key(|id| ["mist", "graphite", "mono", "galaxy", "orrery"].iter().position(|p| p == id).unwrap_or(99));
    ids.into_iter().map(|id| PaletteSeedDto { id: id.to_string(), accent: d.palette_accent(id).unwrap_or_default() }).collect()
}

fn random_dto(state: &RandomPaletteState) -> RandomPaletteDto {
    let color = |seed: u32| {
        let t = mau_theme(seed);
        let pick = |tokens: &ui_base::theme::Tokens, k: &str| tokens.get(k).cloned().unwrap_or_default();
        RandomPinDto {
            seed,
            canvas_light: pick(&t.light_tokens, "canvas"),
            accent_light: pick(&t.light_tokens, "accent"),
            canvas_dark: pick(&t.dark_tokens, "canvas"),
            accent_dark: pick(&t.dark_tokens, "accent"),
        }
    };
    RandomPaletteDto { seed: state.seed, held: state.held, pins: state.pins.iter().map(|s| color(*s)).collect(), json: serialize_random_palette(state) }
}

fn parse_random(json: Option<&str>) -> RandomPaletteState {
    parse_random_palette(json).unwrap_or_else(|| fresh_random_palette(&mut seeder()))
}

#[uniffi::export]
pub fn theme_random_info(json: Option<String>) -> RandomPaletteDto {
    random_dto(&parse_random(json.as_deref()))
}

#[uniffi::export]
pub fn theme_random_launch(json: Option<String>) -> RandomPaletteDto {
    let stored = parse_random_palette(json.as_deref());
    random_dto(&launch_random_palette(stored.as_ref(), &mut seeder()))
}

#[uniffi::export]
pub fn theme_random_reshuffle(json: Option<String>) -> RandomPaletteDto {
    random_dto(&reshuffle_random_palette(&parse_random(json.as_deref()), &mut seeder()))
}

#[uniffi::export]
pub fn theme_random_hold(json: Option<String>) -> RandomPaletteDto {
    random_dto(&hold_random_palette(&parse_random(json.as_deref())))
}

#[uniffi::export]
pub fn theme_random_pick(json: Option<String>, seed: u32) -> RandomPaletteDto {
    random_dto(&pick_random_pin(&parse_random(json.as_deref()), seed))
}

#[uniffi::export]
pub fn theme_random_drop(json: Option<String>, seed: u32) -> RandomPaletteDto {
    random_dto(&drop_random_pin(&parse_random(json.as_deref()), seed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_edit_round_trips_and_clamps() {
        let base = theme_custom_info(None);
        let edited = theme_custom_edit(Some(base.json.clone()), CustomPatchDto { accent: Some("#336699".into()), clarity: Some(400.0), ..Default::default() });
        assert_eq!(edited.accent, "#336699");
        assert_eq!(edited.clarity, 100.0);
        let again = theme_custom_info(Some(edited.json.clone()));
        assert_eq!(again.accent, "#336699");
    }

    #[test]
    fn manual_glow_sticks_when_auto_off() {
        let base = theme_custom_info(None);
        let off = theme_custom_edit(Some(base.json), CustomPatchDto { auto_glow: Some(false), glow_a: Some("#ff0000".into()), glow_b: Some("#00ff00".into()), ..Default::default() });
        assert!(!off.auto_glow);
        assert_eq!(off.glow_a, "#ff0000");
        assert_eq!(off.glow_b, "#00ff00");
    }

    #[test]
    fn random_hold_pins_and_drop_unholds() {
        let fresh = theme_random_reshuffle(None);
        assert!(!fresh.held);
        let held = theme_random_hold(Some(fresh.json.clone()));
        assert!(held.held);
        assert_eq!(held.pins.len(), 1);
        let dropped = theme_random_drop(Some(held.json), held.seed);
        assert!(dropped.pins.is_empty());
        assert!(!dropped.held);
    }

    #[test]
    fn seeds_list_has_five_palettes() {
        let ids: Vec<String> = theme_palette_seeds().into_iter().map(|s| s.id).collect();
        assert_eq!(ids, ["mist", "graphite", "mono", "galaxy", "orrery"]);
    }
}
