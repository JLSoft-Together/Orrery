use ui_base::theme::custom::parse_custom_theme;
use ui_base::theme::elevation::Chrome;
use ui_base::theme::generated::{self, Kind, Tokens, Variant};
use ui_base::theme::label::variant_label;
use ui_base::theme::pane::PaneChrome;
use ui_base::theme::random::parse_random_palette;
use ui_base::theme::resolve::{db, resolve, ThemeInputs};
use ui_base::theme::Scheme;

use crate::theme_dto::{ChromeDto, PaneDto, ShapeDto, TokensDto};

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ThemeVariantDto {
    pub key: String,
    pub theme: String,
    pub dark: bool,
    pub kind: String,
    pub name: Option<String>,
    pub label: String,
    pub name_key: Option<String>,
    pub stars: bool,
    pub is_default: bool,
}

fn kind_str(k: Kind) -> &'static str {
    match k {
        Kind::Palette => "palette",
        Kind::Legacy => "legacy",
        Kind::Generated => "generated",
        Kind::Native => "native",
    }
}

#[uniffi::export]
pub fn theme_variants() -> Vec<ThemeVariantDto> {
    generated::VARIANTS
        .iter()
        .filter_map(|v| {
            let t = generated::theme(v.theme)?;
            Some(ThemeVariantDto {
                key: v.key.to_owned(),
                theme: v.theme.to_owned(),
                dark: v.scheme == Scheme::Dark,
                kind: kind_str(t.kind).to_owned(),
                name: t.name.map(str::to_owned),
                label: variant_label(v),
                name_key: t.name_key.map(str::to_owned),
                stars: t.stars,
                is_default: t.is_default,
            })
        })
        .collect()
}

fn locate(key: &str) -> Option<&'static Variant> {
    if let Some(v) = generated::variant(key) {
        return Some(v);
    }
    let t = generated::theme(key)?;
    let scheme = *t.schemes.first()?;
    generated::VARIANTS.iter().find(|v| v.theme == t.id && v.scheme == scheme)
}

#[uniffi::export]
pub fn theme_variant_key(id: String) -> Option<String> {
    locate(&id).map(|v| v.key.to_owned())
}

fn resolved_map(key: &str, custom_json: Option<&str>, random_json: Option<&str>) -> Option<(ui_base::theme::Tokens, Scheme)> {
    let v = locate(key)?;
    let d = db();
    let inputs = ThemeInputs {
        custom: parse_custom_theme(custom_json, &|id| d.is_palette(id)),
        random: parse_random_palette(random_json),
    };
    Some((resolve(d, v.theme, v.scheme, &inputs)?, v.scheme))
}

#[uniffi::export]
pub fn theme_resolve(key: String, custom_json: Option<String>, random_json: Option<String>) -> Option<TokensDto> {
    let (map, _) = resolved_map(&key, custom_json.as_deref(), random_json.as_deref())?;
    Some(TokensDto::from(&Tokens::from_map(&map)))
}

#[uniffi::export]
pub fn theme_chrome(key: String, custom_json: Option<String>, random_json: Option<String>) -> Option<ChromeDto> {
    let (map, scheme) = resolved_map(&key, custom_json.as_deref(), random_json.as_deref())?;
    Chrome::of_map(&map, scheme).map(|c| ChromeDto::from(&c))
}

#[uniffi::export]
pub fn theme_pane(key: String) -> PaneDto {
    match locate(&key) {
        Some(v) => PaneDto::from(&PaneChrome::of(generated::shape(v.theme))),
        None => PaneDto::from(&PaneChrome::of(&generated::FRAME_SHAPE)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_variant_resolves() {
        let all = theme_variants();
        assert_eq!(all.len(), 30);
        for v in &all {
            let t = theme_resolve(v.key.clone(), None, None).unwrap_or_else(|| panic!("{}", v.key));
            assert_ne!(t.canvas, 0, "{}", v.key);
        }
    }

    #[test]
    fn variant_key_maps_aliases_and_bare_ids() {
        assert_eq!(theme_variant_key("orrery-dark".into()).as_deref(), Some("orrery-dark"));
        assert_eq!(theme_variant_key("nebula".into()).as_deref(), Some("mist-light"));
        assert_eq!(theme_variant_key("dracula".into()).as_deref(), Some("dracula"));
        assert_eq!(theme_variant_key("nope".into()), None);
    }

    #[test]
    fn aliases_and_unknown_keys() {
        assert!(theme_resolve("nebula".into(), None, None).is_some());
        assert!(theme_resolve("nope".into(), None, None).is_none());
    }

    #[test]
    fn chrome_follows_resolved_tokens_for_every_variant() {
        for v in &theme_variants() {
            let c = theme_chrome(v.key.clone(), None, None).unwrap_or_else(|| panic!("{}", v.key));
            assert_ne!(c.hairline, 0, "{}", v.key);
            assert_ne!(c.shadow_floating, 0, "{}", v.key);
        }
        assert!(theme_chrome("nope".into(), None, None).is_none());
    }

    #[test]
    fn chrome_matches_ui_base_derive() {
        let dto = theme_chrome("orrery-dark".into(), None, None).unwrap();
        let t = generated::tokens("orrery", Scheme::Dark).unwrap();
        let want = Chrome::of(t, Scheme::Dark);
        assert_eq!(dto, ChromeDto::from(&want));
    }

    #[test]
    fn pane_follows_shape_and_falls_back_to_frame() {
        let frame = theme_pane("nope".into());
        assert_eq!(frame, PaneDto::from(&PaneChrome::of(&generated::FRAME_SHAPE)));
        for v in &theme_variants() {
            let p = theme_pane(v.key.clone());
            let shape = theme_shape(v.key.clone());
            assert_eq!(p.head_h, shape.pane_head, "{}", v.key);
            assert_eq!(p.tab_h, shape.tab, "{}", v.key);
        }
    }

    #[test]
    fn orrery_light_ink_matches_static_tokens() {
        let dto = theme_resolve("orrery-light".into(), None, None).unwrap();
        let t = generated::tokens("orrery", Scheme::Light).unwrap();
        assert_eq!(dto.ink, t.ink.0);
        assert_eq!(dto.bg_image, t.bg_image.as_ref());
    }
}

#[uniffi::export]
pub fn theme_shape(key: String) -> ShapeDto {
    match locate(&key) {
        Some(v) => ShapeDto::from(generated::shape(v.theme)),
        None => ShapeDto::from(&generated::FRAME_SHAPE),
    }
}
