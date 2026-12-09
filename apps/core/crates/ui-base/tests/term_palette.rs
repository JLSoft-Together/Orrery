use ui_base::term_palette::xterm::indexed_extended;
use ui_base::term_palette::{minimum_contrast, Rgba8, Role, TermColor, TermPalette, MIN_CONTRAST};
use ui_base::theme::resolve::{db, ThemeInputs};
use ui_base::theme::Scheme;

fn all_ids() -> Vec<String> {
    let d = db();
    d.ids().chain(d.alias_ids()).map(|s| s.to_string()).collect()
}

fn palettes(sky: bool) -> Vec<(String, Scheme, TermPalette)> {
    let mut out = Vec::new();
    for id in all_ids() {
        for sc in [Scheme::Light, Scheme::Dark] {
            let p = TermPalette::for_theme(&id, sc, &ThemeInputs::default(), sky);
            out.push((id.clone(), sc, p.unwrap_or_else(|| panic!("{id} {sc:?} no palette"))));
        }
    }
    out
}

#[test]
fn palette_every_theme_and_alias_resolves() {
    let n = palettes(false).len();
    assert_eq!(n, 26 * 2);
}

#[test]
fn palette_default_fg_bg_meets_contrast_after_adjust() {
    for (id, sc, p) in palettes(false) {
        let (fg, bg) = p.cell_colors(TermColor::Default, TermColor::Default, false);
        assert!(fg.contrast_with(bg) >= MIN_CONTRAST, "{id} {sc:?} {}", fg.contrast_with(bg));
    }
}

#[test]
fn palette_every_ansi_on_bg_meets_contrast_after_adjust() {
    for (id, sc, p) in palettes(false) {
        for i in 0..16u8 {
            let (fg, bg) = p.cell_colors(TermColor::Indexed(i), TermColor::Default, false);
            assert!(fg.contrast_with(bg) >= MIN_CONTRAST, "{id} {sc:?} ansi {i} {}", fg.contrast_with(bg));
        }
    }
}

#[test]
fn palette_inverse_swaps_and_stays_readable() {
    for (id, sc, p) in palettes(true) {
        let (fg, bg) = p.cell_colors(TermColor::Indexed(1), TermColor::Indexed(4), true);
        assert_eq!(bg, p.ansi[1], "{id} {sc:?}");
        assert!(fg.contrast_with(bg) >= MIN_CONTRAST, "{id} {sc:?}");
    }
}

#[test]
fn palette_sky_well_makes_bg_transparent_only_there() {
    let a = TermPalette::for_theme("galaxy", Scheme::Dark, &ThemeInputs::default(), true).unwrap();
    let b = TermPalette::for_theme("galaxy", Scheme::Dark, &ThemeInputs::default(), false).unwrap();
    assert_eq!(a.bg.a, 0);
    assert_eq!(b.bg.a, 255);
    assert_eq!(a.bg.opaque(), b.bg);
    assert_eq!(a.cursor_text, b.bg);
}

#[test]
fn palette_maps_tokens_per_spec_table() {
    let d = db();
    let t = d.tokens("mist", Scheme::Dark).unwrap();
    let p = TermPalette::for_theme("mist", Scheme::Dark, &ThemeInputs::default(), false).unwrap();
    let hex = |k: &str| Rgba8::parse(&t[k]).unwrap();
    assert_eq!(p.bg, hex("well"));
    assert_eq!(p.fg, hex("well-ink"));
    assert_eq!(p.cursor, hex("accent"));
    assert_eq!(p.cursor_text, hex("well"));
    assert_eq!(p.selection, hex("well-selection"));
    assert_eq!(p.selection_inactive, hex("well-selection"));
    assert_eq!(p.find_match, hex("well-selection"));
    assert_eq!(p.find_active, hex("ansi-3").opaque());
    assert_eq!(p.mark_ok, hex("ansi-10").opaque());
    assert_eq!(p.mark_fail, hex("ansi-9").opaque());
    for i in 0..16 {
        assert_eq!(p.ansi[i], hex(&format!("ansi-{i}")).opaque());
    }
}

#[test]
fn palette_256_and_truecolor_pass_through() {
    let p = TermPalette::for_theme("mist", Scheme::Dark, &ThemeInputs::default(), false).unwrap();
    assert_eq!(indexed_extended(16), Rgba8::rgb(0, 0, 0));
    assert_eq!(indexed_extended(21), Rgba8::rgb(0, 0, 255));
    assert_eq!(indexed_extended(196), Rgba8::rgb(255, 0, 0));
    assert_eq!(indexed_extended(231), Rgba8::rgb(255, 255, 255));
    assert_eq!(indexed_extended(232), Rgba8::rgb(8, 8, 8));
    assert_eq!(indexed_extended(255), Rgba8::rgb(238, 238, 238));
    assert_eq!(indexed_extended(67), Rgba8::rgb(95, 135, 175));
    for i in 16..=255u8 {
        assert_eq!(p.resolve(TermColor::Indexed(i), Role::Fg), indexed_extended(i));
    }
    assert_eq!(p.resolve(TermColor::Rgb(1, 2, 3), Role::Bg), Rgba8::rgb(1, 2, 3));
    assert_eq!(p.resolve(TermColor::Indexed(7), Role::Fg), p.ansi[7]);
}

#[test]
fn palette_bold_does_not_brighten_is_caller_contract() {
    let p = TermPalette::for_theme("mist", Scheme::Dark, &ThemeInputs::default(), false).unwrap();
    assert_ne!(p.resolve(TermColor::Indexed(1), Role::Fg), p.resolve(TermColor::Indexed(9), Role::Fg));
}

#[test]
fn minimum_contrast_leaves_good_pairs_and_fixes_bad_ones() {
    let black = Rgba8::rgb(0, 0, 0);
    let white = Rgba8::rgb(255, 255, 255);
    assert_eq!(minimum_contrast(white, black, 4.5), white);
    let grey = Rgba8::rgb(60, 60, 60);
    let fixed = minimum_contrast(grey, black, 4.5);
    assert!(fixed.contrast_with(black) >= 4.5);
    assert!(fixed.r > grey.r);
    let fixed_light = minimum_contrast(Rgba8::rgb(200, 200, 200), white, 4.5);
    assert!(fixed_light.contrast_with(white) >= 4.5);
    assert!(fixed_light.r < 200);
}

#[test]
fn minimum_contrast_mid_bg_picks_best_direction() {
    let bg = Rgba8::rgb(119, 119, 119);
    let fixed = minimum_contrast(Rgba8::rgb(125, 125, 125), bg, 4.5);
    assert!(fixed.contrast_with(bg) >= 4.4);
}
