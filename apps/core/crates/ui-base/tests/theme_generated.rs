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
    assert_eq!(sets, 26);
    assert_eq!(COLOR_KEYS.len() + STRING_KEYS.len(), 132);
}

#[test]
fn every_id_and_alias_in_themes_json_resolves() {
    let d = db();
    for id in d.ids().chain(d.alias_ids()) {
        assert!(generated::theme(id).is_some(), "{id}");
        assert!(generated::tokens(id, Scheme::Dark).is_some() || d.get(id).unwrap().is_generated(), "{id}");
    }
    assert_eq!(generated::THEMES.len(), 23);
    assert_eq!(generated::ALIASES.len(), 4);
    assert_eq!(generated::VARIANTS.len(), 30);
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
    for t in generated::THEMES.iter().filter(|t| !matches!(t.kind, Kind::Legacy | Kind::Native)) {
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
    let native: Vec<_> = generated::THEMES.iter().filter(|t| t.kind == Kind::Native).collect();
    assert_eq!(native.iter().map(|t| t.id).collect::<Vec<_>>(), ["neutral"]);
    for t in native {
        assert!(d.get(t.id).unwrap().shape.as_ref().unwrap().matches(&t.shape), "{}", t.id);
        assert!(!t.shape.is_frame() && !shape::has_own_shape(t.id), "{}", t.id);
    }
    for t in generated::THEMES.iter().filter(|t| !matches!(t.kind, Kind::Legacy | Kind::Native)) {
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

#[test]
fn elevation_levels_exactly_three() {
    use ui_base::theme::elevation::{Chrome, Level};
    assert_eq!(Level::ALL.len(), 3);
    let c = Chrome::derive(Rgba(0x1f1f24ff), Rgba(0x0a63d8ff), Scheme::Light);
    assert!(c.shadow(Level::Hairline).is_none());
    assert!(c.ring(Level::Hairline).is_some());
    let raised = c.shadow(Level::Raised).unwrap();
    let floating = c.shadow(Level::Floating).unwrap();
    assert!(floating.blur > raised.blur && floating.dy > raised.dy);
    assert!(floating.color.a() > raised.color.a());
}

#[test]
fn tint_derives_from_tokens() {
    use ui_base::theme::elevation::Chrome;
    let d = db();
    let mut sets = 0;
    for def in generated::THEMES.iter().filter(|t| t.kind != Kind::Generated) {
        let json = d.get(def.id).unwrap().chrome.as_ref().unwrap_or_else(|| panic!("{} chrome", def.id));
        for &sc in def.schemes {
            let want = json.get(sc).unwrap_or_else(|| panic!("{} {sc:?}", def.id));
            let map = d.tokens(def.id, sc).unwrap();
            let c = Chrome::of_map(map, sc).unwrap();
            assert!(want.matches(&c), "{} {sc:?}: {want:?} vs {c:?}", def.id);
            assert_eq!(Chrome::of(generated::tokens(def.id, sc).unwrap(), sc), c);
            assert_eq!(c.tint_hover.r(), generated::tokens(def.id, sc).unwrap().ink.r());
            assert_eq!(c.tint_selected.b(), generated::tokens(def.id, sc).unwrap().accent.b());
            sets += 1;
        }
    }
    assert_eq!(sets, 26);
}

#[test]
fn custom_and_random_get_chrome_from_resolved_tokens() {
    use ui_base::theme::elevation::Chrome;
    let d = db();
    for v in generated::VARIANTS.iter() {
        let map = resolve(d, v.theme, v.scheme, &ThemeInputs::default()).unwrap();
        assert!(Chrome::of_map(&map, v.scheme).is_some(), "{}", v.key);
    }
}

#[test]
fn pane_chrome_follows_shape_without_theme_branch() {
    use ui_base::theme::pane::PaneChrome;
    let frame = PaneChrome::of(shape::shape("galaxy"));
    assert_eq!(frame.card_radius, 12);
    assert_eq!((frame.border_w, frame.seam_w), (1, 1));
    assert_eq!(frame.tab_radius, frame.tab_h / 2);
    let console = PaneChrome::of(shape::shape("console"));
    assert_eq!(console.card_radius, 6);
    let dracula = PaneChrome::of(shape::shape("dracula"));
    assert_eq!(dracula.card_radius, 12);
    for def in generated::THEMES.iter() {
        let p = PaneChrome::of(shape::shape(def.id));
        assert!(p.tab_h > 0 && p.card_radius > 0, "{}", def.id);
        if def.id == "neutral" {
            assert_eq!((p.head_h, p.tab_h), (24, 26));
        } else {
            assert!(p.head_h >= p.tab_h, "{}", def.id);
        }
    }
}

#[test]
fn text_on_tint_keeps_contrast() {
    use ui_base::theme::color::{contrast, over, parse_color};
    use ui_base::theme::elevation::Chrome;
    let d = db();
    for def in generated::THEMES.iter().filter(|t| t.kind != Kind::Generated) {
        for &sc in def.schemes {
            let map = d.tokens(def.id, sc).unwrap();
            let c = Chrome::of_map(map, sc).unwrap();
            let ink = parse_color(&map["ink"]).unwrap().rgb;
            for ground in ["canvas", "side", "surface", "raised"] {
                let g = parse_color(&map[ground]).unwrap();
                let base = over(g.rgb, g.a, parse_color(&map["canvas"]).unwrap().rgb);
                for tint in [c.tint_hover, c.tint_selected, c.tint_accent] {
                    let t = parse_color(&tint.to_hex()).unwrap();
                    let bg = over(t.rgb, t.a, base);
                    let ratio = contrast(ink, bg);
                    assert!(ratio >= 4.5, "{} {sc:?} {ground} {tint:?}: {ratio:.2}", def.id);
                }
            }
        }
    }
}
