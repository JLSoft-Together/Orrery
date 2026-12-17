use super::color::{parse_color, rgba_to_hex, with_alpha};
use super::custom::{build_custom_scheme, seed_custom_theme, CustomThemeConfig, PALETTE_DEFAULT};
use super::elevation::ChromeSchemes;
use super::mau::{mau_mix, mau_theme};
use super::random::RandomPaletteState;
use super::shape::ShapeDef;
use super::{Scheme, Tokens};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::OnceLock;

const THEMES_JSON: &str = include_str!("../../../../../../packages/mist-tokens/dist/themes.json");
const NATIVE_JSON: &str = include_str!("native-themes.json");

#[derive(Deserialize)]
struct RawTheme {
    kind: String,
    name: Option<String>,
    name_key: Option<String>,
    pair: Option<String>,
    schemes: Vec<String>,
    #[serde(default)]
    stars: bool,
    #[serde(default)]
    default: bool,
    light: Option<Tokens>,
    dark: Option<Tokens>,
    shape: Option<ShapeDef>,
    chrome: Option<ChromeSchemes>,
    sky: Option<Value>,
}

#[derive(Deserialize)]
struct RawDb {
    schema: u32,
    frame: Value,
    themes: BTreeMap<String, RawTheme>,
    aliases: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct RawNative {
    themes: BTreeMap<String, RawTheme>,
}

#[derive(Clone, Debug)]
pub struct ThemeDef {
    pub id: String,
    pub kind: String,
    pub name: Option<String>,
    pub name_key: Option<String>,
    pub pair: Option<String>,
    pub schemes: Vec<Scheme>,
    pub stars: bool,
    pub is_default: bool,
    pub shape: Option<ShapeDef>,
    pub chrome: Option<ChromeSchemes>,
    pub sky: Option<Value>,
    light: Option<Tokens>,
    dark: Option<Tokens>,
}

impl ThemeDef {
    pub fn scheme_tokens(&self, scheme: Scheme) -> Option<&Tokens> {
        if scheme.is_light() {
            self.light.as_ref()
        } else {
            self.dark.as_ref()
        }
    }

    pub fn is_generated(&self) -> bool {
        self.kind == "generated"
    }
}

#[derive(Debug)]
pub struct ThemeDb {
    pub schema: u32,
    pub frame: Value,
    themes: BTreeMap<String, ThemeDef>,
    aliases: BTreeMap<String, String>,
}

pub fn db() -> &'static ThemeDb {
    static DB: OnceLock<ThemeDb> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = ThemeDb::parse(THEMES_JSON).expect("themes.json");
        db.add_native(NATIVE_JSON).expect("native-themes.json");
        db
    })
}

fn theme_def(id: String, r: RawTheme) -> ThemeDef {
    ThemeDef {
        id,
        kind: r.kind,
        name: r.name,
        name_key: r.name_key,
        pair: r.pair,
        schemes: r.schemes.iter().filter_map(|s| Scheme::parse(s)).collect(),
        stars: r.stars,
        is_default: r.default,
        shape: r.shape,
        chrome: r.chrome,
        sky: r.sky,
        light: r.light,
        dark: r.dark,
    }
}

impl ThemeDb {
    pub fn parse(json: &str) -> Result<ThemeDb, serde_json::Error> {
        let raw: RawDb = serde_json::from_str(json)?;
        let themes = raw.themes.into_iter().map(|(id, r)| (id.clone(), theme_def(id, r))).collect();
        Ok(ThemeDb { schema: raw.schema, frame: raw.frame, themes, aliases: raw.aliases })
    }

    fn add_native(&mut self, json: &str) -> Result<(), serde_json::Error> {
        let raw: RawNative = serde_json::from_str(json)?;
        for (id, r) in raw.themes {
            self.themes.entry(id.clone()).or_insert_with(|| theme_def(id, r));
        }
        Ok(())
    }

    pub fn canonical<'a>(&'a self, id: &'a str) -> &'a str {
        self.aliases.get(id).map(String::as_str).unwrap_or(id)
    }

    pub fn get(&self, id: &str) -> Option<&ThemeDef> {
        self.themes.get(self.canonical(id))
    }

    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.themes.keys().map(String::as_str)
    }

    pub fn alias_ids(&self) -> impl Iterator<Item = &str> {
        self.aliases.keys().map(String::as_str)
    }

    pub fn is_palette(&self, id: &str) -> bool {
        self.get(id).is_some_and(|t| t.kind == "palette")
    }

    pub fn tokens(&self, id: &str, scheme: Scheme) -> Option<&Tokens> {
        let def = self.get(id)?;
        def.scheme_tokens(scheme).or_else(|| def.scheme_tokens(if scheme.is_light() { Scheme::Dark } else { Scheme::Light }))
    }

    pub fn palette_accent(&self, id: &str) -> Option<String> {
        let def = self.get(id)?;
        def.scheme_tokens(Scheme::Light).or_else(|| def.scheme_tokens(Scheme::Dark))?.get("accent").cloned()
    }

    pub fn seed_custom(&self, palette_id: &str, recent: &[String]) -> CustomThemeConfig {
        let id = if self.is_palette(palette_id) { palette_id } else { PALETTE_DEFAULT };
        seed_custom_theme(id, &self.palette_accent(id).unwrap_or_default(), recent)
    }
}

#[derive(Clone, Debug, Default)]
pub struct ThemeInputs {
    pub custom: Option<CustomThemeConfig>,
    pub random: Option<RandomPaletteState>,
}

fn normalize(value: &str) -> String {
    if value.starts_with("rgb") || value == "transparent" {
        if let Some(c) = parse_color(value) {
            return rgba_to_hex(c);
        }
    }
    value.to_string()
}

fn overlay(base: &mut Tokens, vars: &BTreeMap<String, String>) {
    for (k, v) in vars {
        let key = k.strip_prefix("--ccm-").unwrap_or(k);
        if base.contains_key(key) {
            base.insert(key.to_string(), normalize(v));
        }
    }
}

fn get(t: &Tokens, k: &str) -> String {
    t.get(k).cloned().unwrap_or_else(|| "#000000".to_string())
}

const SOFT: [(&str, &str, f64); 9] = [
    ("accent-soft", "accent", 0.14),
    ("working-soft", "working", 0.12),
    ("waiting-soft", "waiting", 0.14),
    ("error-soft", "error", 0.12),
    ("done-soft", "done", 0.14),
    ("diff-add-soft", "diff-add", 0.14),
    ("diff-del-soft", "diff-del", 0.12),
    ("diff-mod-soft", "diff-mod", 0.12),
    ("warning-soft", "warning", 0.12),
];

const INK_FILL: [(&str, f64); 4] = [("hover", 0.06), ("fill", 0.07), ("fill-strong", 0.12), ("ink-disabled", 0.30)];

const SYN: [(&str, &str); 7] = [
    ("syn-keyword", "ansi-5"),
    ("syn-string", "ansi-2"),
    ("syn-number", "ansi-3"),
    ("syn-comment", "well-dim"),
    ("syn-type", "ansi-6"),
    ("syn-func", "ansi-4"),
    ("syn-var", "well-ink"),
];

pub fn derive_tokens(t: &mut Tokens, derive_syntax: bool) {
    for (key, src, p) in SOFT {
        let v = with_alpha(&get(t, src), p);
        t.insert(key.into(), v);
    }
    let accent = get(t, "accent");
    t.insert("focus".into(), accent.clone());
    t.insert("selection".into(), with_alpha(&accent, 0.22));
    t.insert("line-accent".into(), with_alpha(&accent, 0.35));
    let ink = get(t, "ink");
    for (key, p) in INK_FILL {
        t.insert(key.into(), with_alpha(&ink, p));
    }
    let strong = get(t, "line-strong");
    t.insert("glass-edge".into(), strong);
    let idle = get(t, "idle");
    t.insert("stale".into(), idle);
    let well = get(t, "well");
    t.insert("well-clear".into(), well.clone());
    t.insert("well-line".into(), with_alpha(&get(t, "well-ink"), 0.10));
    t.insert("well-selection".into(), mau_mix(&accent, &well, 0.22));
    if derive_syntax {
        for (key, src) in SYN {
            let v = get(t, src);
            t.insert(key.into(), v);
        }
    }
}

fn mist(db: &ThemeDb, scheme: Scheme) -> Option<Tokens> {
    db.tokens(PALETTE_DEFAULT, scheme).cloned()
}

pub fn custom_tokens(db: &ThemeDb, cfg: &CustomThemeConfig, scheme: Scheme) -> Option<Tokens> {
    let mut t = mist(db, scheme)?;
    overlay(&mut t, &build_custom_scheme(cfg, scheme).vars);
    let material = get(&t, "material");
    let pop = get(&t, "material-pop");
    t.insert("side".into(), material.clone());
    t.insert("surface".into(), material);
    t.insert("raised".into(), pop.clone());
    t.insert("control".into(), pop);
    derive_tokens(&mut t, false);
    let image = format!(
        "radial-gradient(55% 45% at 6% 0%, {}, transparent 72%), radial-gradient(50% 55% at 100% 6%, {}, transparent 70%), radial-gradient(60% 50% at 55% 104%, {}, transparent 72%)",
        get(&t, "bg-a"),
        get(&t, "bg-b"),
        get(&t, "bg-c")
    );
    t.insert("bg-image".into(), image);
    Some(t)
}

pub fn random_tokens(db: &ThemeDb, state: &RandomPaletteState, scheme: Scheme) -> Option<Tokens> {
    let mut t = mist(db, scheme)?;
    overlay(&mut t, mau_theme(state.seed).css(scheme));
    derive_tokens(&mut t, true);
    Some(t)
}

pub fn resolve(db: &ThemeDb, id: &str, scheme: Scheme, inputs: &ThemeInputs) -> Option<Tokens> {
    match db.get(id)?.id.as_str() {
        "custom" => {
            let cfg = inputs.custom.clone().unwrap_or_else(|| db.seed_custom(PALETTE_DEFAULT, &[]));
            custom_tokens(db, &cfg, scheme)
        }
        "random" => {
            let st = inputs.random.clone().unwrap_or(RandomPaletteState { seed: 0, held: false, pins: Vec::new(), upcoming: None });
            random_tokens(db, &st, scheme)
        }
        other => db.tokens(other, scheme).cloned(),
    }
}

pub fn resolve_default(id: &str, scheme: Scheme, inputs: &ThemeInputs) -> Option<Tokens> {
    resolve(db(), id, scheme, inputs)
}
