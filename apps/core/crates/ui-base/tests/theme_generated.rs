use std::path::PathBuf;
use std::process::Command;
use ui_base::theme::generated::{self, Kind, Tokens, COLOR_KEYS, STRING_KEYS};
use ui_base::theme::resolve::{db, resolve, ThemeInputs};
use ui_base::theme::rgba::Rgba;
use ui_base::theme::shape;
use ui_base::theme::Scheme;

#[test]
fn generated_static_tokens_match_themes_json() {
    let d = db();
    let mut sets = 0;
    for def in generated::THEMES.iter().filter(|t| t.kind != Kind::Generated) {
        for &sc in def.schemes {
            let map = d.tokens(def.id, sc).unwrap();
            let typed = generated::tokens(def.id, sc).unwrap();
            assert_eq!(*typed, Tokens::from_map(map), "{} {sc:?}", def.id);
            for k in COLOR_KEYS {
                assert_eq!(typed.color(k).unwrap(), Rgba::parse(&map[k]).unwrap(), "{} {k}", def.id);
            }
            for k in STRING_KEYS {
                assert_eq!(typed.string(k).unwrap(), map[k], "{} {k}", def.id);
            }
            sets += 1;
        }
    }
    assert_eq!(sets, 24);
    assert_eq!(COLOR_KEYS.len() + STRING_KEYS.len(), 132);
}

#[test]
fn every_id_and_alias_in_themes_json_resolves() {
    let d = db();
    for id in d.ids().chain(d.alias_ids()) {
        assert!(generated::theme(id).is_some(), "{id}");
        assert!(generated::tokens(id, Scheme::Dark).is_some() || d.get(id).unwrap().is_generated(), "{id}");
    }
    assert_eq!(generated::THEMES.len(), 22);
    assert_eq!(generated::ALIASES.len(), 4);
    assert_eq!(generated::VARIANTS.len(), 28);
}

#[test]
fn every_variant_resolves_through_resolve() {
    let d = db();
    for v in generated::VARIANTS.iter() {
        let map = resolve(d, v.theme, v.scheme, &ThemeInputs::default()).unwrap_or_else(|| panic!("{}", v.key));
        let typed = Tokens::from_map(&map);
        assert_ne!(typed.canvas, Rgba(0), "{}", v.key);
        assert_ne!(typed.ink, typed.canvas, "{}", v.key);
        assert_eq!(generated::variant(v.key).unwrap(), v);
    }
}

#[test]
fn variant_keys_keep_existing_ids() {
    for k in ["orrery-light", "orrery-dark", "galaxy", "xcode-light", "dracula", "mist-dark", "custom-light", "random-dark"] {
        assert!(generated::variant(k).is_some(), "{k}");
    }
    assert!(generated::variant("orrery").is_none());
}

#[test]
fn next_palette_uses_frame() {
    for t in generated::THEMES.iter().filter(|t| t.kind != Kind::Legacy) {
        assert_eq!(*generated::shape(t.id), generated::FRAME_SHAPE, "{}", t.id);
        assert!(!shape::has_own_shape(t.id), "{}", t.id);
    }
    assert_eq!(generated::FRAME_SHAPE.radius_window, generated::frame::RADIUS_WINDOW);
    assert_eq!(generated::FRAME_SHAPE.gap_shell, 12);
    assert!(generated::FRAME_SHAPE.is_frame());
    assert_eq!(generated::FRAME_SHAPE.card_shadow, None);
    assert_eq!(*generated::shape("no-such-theme"), generated::FRAME_SHAPE);
}

#[test]
fn legacy_theme_has_shape() {
    let d = db();
    let legacy: Vec<_> = generated::THEMES.iter().filter(|t| t.kind == Kind::Legacy).collect();
    assert_eq!(legacy.len(), 15);
    for t in legacy {
        let def = d.get(t.id).unwrap().shape.as_ref().unwrap_or_else(|| panic!("{} thieu shape", t.id));
        assert!(def.matches(&t.shape), "{}", t.id);
        assert!(shape::has_own_shape(t.id), "{}", t.id);
        assert!(t.shape.card_shadow.is_some(), "{}", t.id);
        assert_eq!(t.shape.row, generated::frame::SIZE_ROW, "{}", t.id);
    }
    for t in generated::THEMES.iter().filter(|t| t.kind != Kind::Legacy) {
        assert!(d.get(t.id).unwrap().shape.is_none(), "{}", t.id);
    }
}

#[test]
fn legacy_shape_values_follow_classic_css() {
    let classic = generated::shape("dracula");
    assert_eq!((classic.radius_card, classic.radius_control, classic.radius_inner, classic.radius_window), (12, 8, 6, 12));
    assert_eq!((classic.gap_shell, classic.pane_ring_w), (8, 2));
    assert!(!classic.label_mono && !classic.label_upper);
    assert_eq!(classic.label_tracking_em(), 0.0);
    let console = generated::shape("console");
    assert_eq!((console.radius_card, console.radius_control, console.radius_inner), (6, 4, 3));
    assert_eq!((console.gap_shell, console.pane_ring_w), (6, 1));
    assert!(console.label_mono && console.label_upper);
    assert!((console.label_tracking_em() - 0.08).abs() < 1e-6);
    assert_ne!(*console, generated::FRAME_SHAPE);
    assert_eq!(generated::shape("light").card_shadow, Some("0 0 0 0.5px rgb(0 0 0 / 0.07), 0 1px 3px rgb(0 0 0 / 0.05)"));
    assert_eq!(generated::shape("dark").card_shadow, Some("0 0 0 0.5px rgb(255 255 255 / 0.08)"));
}

#[test]
fn legacy_shape_ignores_theme_aliases_and_id_compare() {
    assert_eq!(shape::shape("console"), generated::shape("console"));
    assert!(!shape::has_own_shape("mist"));
    assert!(!shape::has_own_shape("galaxy"));
}

#[test]
fn galaxy_has_stars_and_is_dark_only() {
    let g = generated::theme("galaxy").unwrap();
    assert!(g.stars);
    assert_eq!(g.schemes, &[Scheme::Dark]);
    assert!(generated::theme("mist").unwrap().is_default);
}

#[test]
fn codegen_is_stable() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let script = root.join("scripts/gen-theme-native.mjs");
    let out = match Command::new("node").arg(&script).arg("--check").current_dir(&root).output() {
        Ok(o) => o,
        Err(_) => return,
    };
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}
