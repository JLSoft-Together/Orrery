use ui_base::theme::custom::parse_custom_theme;
use ui_base::theme::generated::{self, Kind, Tokens, Variant};
use ui_base::theme::label::variant_label;
use ui_base::theme::random::parse_random_palette;
use ui_base::theme::resolve::{db, resolve, ThemeInputs};
use ui_base::theme::Scheme;

use crate::theme_dto::{ShapeDto, TokensDto};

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

#[uniffi::export]
pub fn theme_resolve(key: String, custom_json: Option<String>, random_json: Option<String>) -> Option<TokensDto> {
    let v = locate(&key)?;
    let (theme, scheme) = (v.theme, v.scheme);
    let d = db();
    let inputs = ThemeInputs {
        custom: parse_custom_theme(custom_json.as_deref(), &|id| d.is_palette(id)),
        random: parse_random_palette(random_json.as_deref()),
    };
    let map = resolve(d, theme, scheme, &inputs)?;
    Some(TokensDto::from(&Tokens::from_map(&map)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_variant_resolves() {
        let all = theme_variants();
        assert_eq!(all.len(), 28);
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
