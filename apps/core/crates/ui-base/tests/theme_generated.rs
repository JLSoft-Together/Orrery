use std::path::PathBuf;
use std::process::Command;
use ui_base::theme::generated::{self, Kind, Tokens, COLOR_KEYS, STRING_KEYS};
use ui_base::theme::resolve::{db, resolve, ThemeInputs};
use ui_base::theme::rgba::Rgba;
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
fn shape_comes_from_frame_for_every_theme() {
    for t in generated::THEMES.iter() {
        assert_eq!(*generated::shape(t.id), generated::FRAME_SHAPE, "{}", t.id);
    }
    assert_eq!(generated::FRAME_SHAPE.radius_window, generated::frame::RADIUS_WINDOW);
    assert_eq!(generated::FRAME_SHAPE.gap_shell, 12);
    assert_eq!(*generated::shape("no-such-theme"), generated::FRAME_SHAPE);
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
