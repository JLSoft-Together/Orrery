use super::prefs::Prefs;
use ui_base::theme::Scheme;
use ui_base::theme::color::parse_hex;
use ui_base::theme::custom::{CUSTOM_CLARITY_DEFAULT, CustomThemeConfig, PALETTE_DEFAULT, build_custom_theme, parse_custom_theme, push_recent, serialize_custom_theme};
use ui_base::theme::resolve::{ThemeInputs, db};

pub const CLARITY_STEPS: [u32; 3] = [25, 50, 75];

pub fn seed() -> CustomThemeConfig {
    db().seed_custom(PALETTE_DEFAULT, &[])
}

pub fn config(prefs: &Prefs) -> CustomThemeConfig {
    parse_custom_theme(prefs.custom_theme.as_deref(), &|id| db().is_palette(id)).unwrap_or_else(seed)
}

pub fn inputs(prefs: &Prefs) -> ThemeInputs {
    ThemeInputs { custom: prefs.custom_theme.as_deref().and_then(|raw| parse_custom_theme(Some(raw), &|id| db().is_palette(id))), random: None }
}

pub fn with_accent(cfg: &CustomThemeConfig, hex: &str) -> Option<CustomThemeConfig> {
    Some(CustomThemeConfig { accent: parse_hex(hex)?, ..cfg.clone() })
}

pub fn remember(cfg: &CustomThemeConfig) -> CustomThemeConfig {
    CustomThemeConfig { recent: push_recent(&cfg.recent, &cfg.accent), ..cfg.clone() }
}

pub fn with_auto_glow(cfg: &CustomThemeConfig, on: bool) -> CustomThemeConfig {
    CustomThemeConfig { auto_glow: on, ..cfg.clone() }
}

pub fn with_clarity(cfg: &CustomThemeConfig, clarity: u32) -> CustomThemeConfig {
    CustomThemeConfig { clarity: f64::from(clarity.min(100)), ..cfg.clone() }
}

pub fn clarity_step(cfg: &CustomThemeConfig) -> u32 {
    let c = cfg.clarity.round() as i64;
    *CLARITY_STEPS.iter().min_by_key(|s| (i64::from(**s) - c).abs()).unwrap_or(&50)
}

pub fn adjusted(cfg: &CustomThemeConfig, dark: bool) -> bool {
    build_custom_theme(cfg).scheme(if dark { Scheme::Dark } else { Scheme::Light }).adjusted
}

pub fn store(prefs: &mut Prefs, cfg: &CustomThemeConfig) {
    prefs.custom_theme = Some(serialize_custom_theme(cfg));
}

pub fn reset(prefs: &mut Prefs) {
    prefs.custom_theme = None;
}

pub fn is_default(cfg: &CustomThemeConfig) -> bool {
    let s = seed();
    cfg.accent == s.accent && cfg.auto_glow == s.auto_glow && (cfg.clarity - CUSTOM_CLARITY_DEFAULT).abs() < 0.5 && cfg.glow_a.is_none() && cfg.glow_b.is_none() && cfg.tint.is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_or_broken_pref_falls_back_to_the_seed() {
        let mut p = Prefs::default();
        assert_eq!(config(&p), seed());
        p.custom_theme = Some("not json".into());
        assert_eq!(config(&p), seed());
        assert!(inputs(&p).custom.is_none());
    }

    #[test]
    fn accent_edit_validates_hex_and_keeps_recents_unique() {
        let cfg = seed();
        assert!(with_accent(&cfg, "zzz").is_none());
        let a = with_accent(&cfg, "#FF8800").unwrap();
        assert_eq!(a.accent, "#ff8800");
        assert_eq!(a.recent, cfg.recent);
        let b = remember(&with_accent(&remember(&a), "#00aa55").unwrap());
        let c = remember(&with_accent(&b, "ff8800").unwrap());
        assert_eq!(c.recent.first().map(String::as_str), Some("#ff8800"));
        assert_eq!(c.recent.iter().filter(|h| *h == "#ff8800").count(), 1);
        assert_eq!(c.recent.len(), 2);
    }

    #[test]
    fn store_roundtrips_through_prefs_and_resolves_tokens() {
        let mut p = Prefs::default();
        let cfg = with_auto_glow(&with_clarity(&with_accent(&seed(), "#c04060").unwrap(), 75), false);
        store(&mut p, &cfg);
        let back = config(&p);
        assert_eq!((back.accent.as_str(), back.auto_glow, back.clarity as u32), ("#c04060", false, 75));
        let tokens = ui_base::theme::resolve::resolve_default("custom", Scheme::Dark, &inputs(&p)).unwrap();
        let stock = ui_base::theme::resolve::resolve_default("custom", Scheme::Dark, &ThemeInputs::default()).unwrap();
        assert_ne!(tokens.get("accent"), stock.get("accent"));
        reset(&mut p);
        assert!(p.custom_theme.is_none());
    }

    #[test]
    fn clarity_snaps_to_a_step_and_low_contrast_accent_is_flagged() {
        let mut cfg = seed();
        cfg.clarity = 60.0;
        assert_eq!(clarity_step(&cfg), 50);
        cfg.clarity = 90.0;
        assert_eq!(clarity_step(&cfg), 75);
        assert_eq!(with_clarity(&cfg, 500).clarity, 100.0);
        let pale = with_accent(&cfg, "#fafafa").unwrap();
        assert!(adjusted(&pale, false));
        assert!(!is_default(&pale));
        assert!(is_default(&seed()));
    }
}
