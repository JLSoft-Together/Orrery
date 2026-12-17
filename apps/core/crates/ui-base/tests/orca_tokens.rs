use ui_base::term_palette::{minimum_contrast, Rgba8, TermColor, TermPalette, MIN_CONTRAST};
use ui_base::theme::contrast::{contrast_report, contrast_report_rendered};
use ui_base::theme::extra::{native, Extra, EXTRA_KEYS};
use ui_base::theme::generated::{self, Kind};
use ui_base::theme::resolve::{db, resolve, ThemeInputs};
use ui_base::theme::rgba::Rgba;
use ui_base::theme::Scheme;

const SCHEMES: [Scheme; 2] = [Scheme::Light, Scheme::Dark];

const TOKENS: &[(&str, &str, &str)] = &[
    ("canvas", "#ffffff", "#0a0a0a"),
    ("side", "#f5f5f5", "#2a2a2a"),
    ("surface", "#ffffff", "#171717"),
    ("raised", "#ffffff", "#171717"),
    ("control", "#f5f5f5", "#262626"),
    ("ink", "#0a0a0a", "#f0f0f0"),
    ("ink-muted", "#696969", "#acacac"),
    ("ink-faint", "#696969", "#acacac"),
    ("line", "#e5e5e5", "#ffffff/7"),
    ("line-strong", "#e5e5e5", "#ffffff/15"),
    ("hover", "#f5f5f5", "#404040/50"),
    ("fill", "#eaeaea", "#353535"),
    ("fill-strong", "#dddddd", "#383838"),
    ("accent", "#171717", "#e5e5e5"),
    ("accent-ink", "#0a0a0a", "#f0f0f0"),
    ("on-accent", "#fafafa", "#171717"),
    ("focus", "#858585", "#838383"),
    ("selection", "#b5d2f4", "#284770"),
    ("working", "#bb4d00", "#fdc700"),
    ("waiting", "#ca3500", "#ffb86a"),
    ("idle", "#696969", "#acacac"),
    ("stale", "#696969", "#acacac"),
    ("done", "#147638", "#86efac"),
    ("error", "#e30014", "#ff6568"),
    ("warning", "#906406", "#eab308"),
    ("warning-soft", "#ca8a04/10", "#eab308/10"),
    ("working-soft", "#f0b100/10", "#f0b100/10"),
    ("waiting-soft", "#f54900/10", "#ff6900/10"),
    ("done-soft", "#147638/10", "#86efac/10"),
    ("error-soft", "#e30014/4", "#ff6568/10"),
    ("diff-add", "#587b0c", "#81b88b"),
    ("diff-del", "#ad0707", "#d47767"),
    ("diff-mod", "#895503", "#e2c08d"),
    ("diff-add-soft", "#587c0c/7", "#81b88b/16"),
    ("diff-del-soft", "#ad0707/11", "#c74e39/18"),
    ("well", "#ffffff", "#282c34"),
    ("well-ink", "#2e3434", "#ffffff"),
    ("well-selection", "#accef7", "#5a7898"),
    ("tab-on-bg", "#dddddd", "#383838"),
    ("cat-1", "#8ec5ff", "#8ec5ff"),
    ("cat-2", "#2b7fff", "#2b7fff"),
    ("cat-3", "#155dfc", "#155dfc"),
    ("cat-4", "#1447e6", "#1447e6"),
    ("cat-5", "#193cb8", "#193cb8"),
    ("bg-a", "#000000/0", "#000000/0"),
    ("bg-b", "#000000/0", "#000000/0"),
    ("bg-c", "#000000/0", "#000000/0"),
];

const EXTRAS: &[(&str, &str, &str)] = &[
    ("editor-surface", "#ffffff", "#1e1e1e"),
    ("app-canvas", "#fafafa", "#101010"),
    ("side-right", "#fafafa", "#171717"),
    ("toolbar-field", "#ebebeb", "#262626"),
    ("side-divider", "#d4d4d8", "#ffffff/14"),
    ("accent-fill", "#f5f5f5", "#404040"),
    ("tab-divider", "#e5e5e5", "#ffffff/16"),
    ("tab-active-unfocused", "#ececec", "#181818"),
    ("tab-hover", "#0a0a0a/5", "#f0f0f0/6"),
    ("seam", "#868690", "#71717a"),
    ("seam-hover", "#71717a", "#a1a1aa"),
    ("term-divider", "#d4d4d8", "#3f3f46"),
    ("floating-line", "#000000/14", "#ffffff/14"),
    ("panel-line", "#000000/22", "#ffffff/22"),
    ("menu-line", "#000000/7", "#ffffff/9"),
    ("menu-rule", "#000000/7", "#ffffff/10"),
    ("menu-hover", "#000000/8", "#ffffff/14"),
    ("menu-danger", "#b20010", "#ff6568"),
    ("notice-bg", "#ffffff", "#383838"),
    ("notice-line", "#0a0a0a/20", "#f0f0f0/22"),
    ("diff-add-bg", "#587c0c/13", "#81b88b/16"),
    ("diff-add-gutter", "#587c0c/26", "#81b88b/30"),
    ("diff-add-word", "#587c0c/15", "#81b88b/20"),
    ("diff-del-bg", "#ad0707/11", "#c74e39/18"),
    ("diff-del-gutter", "#ad0707/22", "#c74e39/32"),
    ("diff-del-word", "#ad0707/15", "#c74e39/20"),
    ("git-renamed", "#007acc", "#73c991"),
    ("git-untracked", "#007100", "#73c991"),
    ("git-ignored", "#737373", "#808080"),
    ("graph-ref", "#007acc", "#3794ff"),
    ("graph-remote", "#b66dff", "#b66dff"),
    ("graph-base", "#ea5c00", "#ea5c00"),
    ("graph-1", "#ffb000", "#ffb000"),
    ("graph-2", "#dc267f", "#dc267f"),
    ("graph-3", "#994f00", "#ce9178"),
    ("graph-4", "#40b0a6", "#40b0a6"),
    ("graph-5", "#b66dff", "#b66dff"),
    ("chat-bg", "#ffffff", "#151515"),
    ("chat-ink", "#272727", "#d6d6d6"),
    ("chat-strong", "#0f0f0f", "#ececec"),
    ("chat-faint", "#696969", "#929292"),
    ("chat-user", "#f5f5f5", "#242424"),
    ("chat-user-line", "#0a0a0a/7", "#f0f0f0/6"),
    ("chat-code", "#fafafa", "#f0f0f0/3.5"),
    ("chat-code-line", "#0a0a0a/7", "#f0f0f0/7"),
    ("composer", "#ffffff", "#f0f0f0/4"),
    ("composer-line", "#0a0a0a/11", "#f0f0f0/9"),
    ("link", "#094d9c", "#78aff6"),
    ("unread", "#2b7fff", "#51a2ff"),
    ("question", "#f54900", "#ff6900"),
    ("working-mark", "#bb4d00", "#fdc700"),
    ("rail-hover", "#0a0a0a/4.5", "#f0f0f0/5.5"),
    ("rail-selected", "#0a0a0a/7.5", "#f0f0f0/9"),
    ("palette-selected", "#dfdfdf", "#404040"),
    ("file-selected", "#e2e2e2", "#404040/70"),
    ("term-cursor", "#2e3434", "#ffffff"),
    ("window-close", "#c42b1c", "#c42b1c"),
    ("scroll-thumb", "#696969/28", "#acacac/28"),
    ("scroll-thumb-hover", "#696969/48", "#acacac/48"),
];

const ANSI_LIGHT: [&str; 16] = [
    "#2e3436", "#cc0000", "#4e9a06", "#8e7700", "#3465a4", "#75507b", "#05727e", "#6a6a6a", "#555753", "#ef2929", "#1b7a1b", "#6d5a00", "#204a87", "#ad7fa8", "#034b50", "#3d3d3d",
];
const ANSI_DARK: [&str; 16] = [
    "#1d1f21", "#cc6666", "#b5bd68", "#f0c674", "#81a2be", "#b294bb", "#8abeb7", "#c5c8c6", "#666666", "#d54e53", "#b9ca4a", "#e7c547", "#7aa6da", "#c397d8", "#70c0b1", "#eaeaea",
];

const DIFFERS_FROM_SOURCE: &[(&str, &str, &str, &str)] = &[
    ("error", "#e40014", "#ff6568", "4.47 tren side sang"),
    ("diff-add", "#587c0c", "#81b88b", "4.48 tren side sang"),
    ("diff-del", "#ad0707", "#c74e39", "3.13 tren side toi"),
    ("diff-add-soft", "#587c0c/13", "#81b88b/16", "4.13 chu tren nen soft sang"),
    ("focus", "#a1a1a1", "#737373", "vien focus can 3.0"),
];

fn spec(v: &str) -> Rgba {
    let (hex, pct) = v.split_once('/').map_or((v, 100.0), |(h, p)| (h, p.parse::<f64>().unwrap()));
    let c = Rgba::parse(hex).unwrap();
    Rgba::rgba8(c.r(), c.g(), c.b(), (pct * 255.0 / 100.0 + 1e-6).round() as u8)
}

fn side(s: Scheme, light: &'static str, dark: &'static str) -> Rgba {
    spec(if s.is_light() { light } else { dark })
}

#[test]
fn neutral_tokens_match_the_spec_byte_for_byte() {
    for s in SCHEMES {
        let t = generated::tokens("neutral", s).unwrap();
        for &(k, light, dark) in TOKENS {
            assert_eq!(t.color(k).unwrap_or_else(|| panic!("{k}")), side(s, light, dark), "{k} {s:?}");
        }
        for (i, hex) in if s.is_light() { ANSI_LIGHT } else { ANSI_DARK }.iter().enumerate() {
            assert_eq!(t.color(&format!("ansi-{i}")).unwrap(), spec(hex), "ansi-{i} {s:?}");
        }
        assert_eq!(t.bg_image, "none");
    }
}

#[test]
fn neutral_extras_match_the_spec_byte_for_byte() {
    assert_eq!(EXTRAS.len(), EXTRA_KEYS.len());
    for s in SCHEMES {
        let x = native("neutral", s).unwrap().extra;
        for &(k, light, dark) in EXTRAS {
            assert_eq!(x.get(k).unwrap_or_else(|| panic!("{k}")), side(s, light, dark), "{k} {s:?}");
        }
    }
}

#[test]
fn deliberate_differences_are_listed_and_still_needed() {
    for &(k, light, dark, why) in DIFFERS_FROM_SOURCE {
        let differs = SCHEMES.iter().any(|s| generated::tokens("neutral", *s).unwrap().color(k).unwrap() != side(*s, light, dark));
        assert!(differs, "{k}: {why}");
    }
}

#[test]
fn neutral_shape_and_corners() {
    let s = generated::shape("neutral");
    assert_eq!((s.radius_inner, s.radius_control, s.radius_card, s.radius_window), (6, 8, 14, 10));
    assert_eq!((s.row, s.tab, s.pane_head, s.gap_shell), (28, 26, 24, 6));
    assert!(!s.is_frame() && !s.label_mono && !s.label_upper);
    let c = native("neutral", Scheme::Dark).unwrap().corners;
    assert_eq!((c.menu, c.palette, c.toast), (12, 14, 10));
}

#[test]
fn neutral_passes_contrast_with_the_colour_the_user_sees() {
    for s in SCHEMES {
        let t = db().tokens("neutral", s).unwrap();
        let bad: Vec<_> = contrast_report_rendered(t).into_iter().filter(|c| !c.passes()).collect();
        assert!(bad.is_empty(), "{s:?} {bad:?}");
        let raw: Vec<_> = contrast_report(t).into_iter().filter(|c| !c.passes()).collect();
        assert!(raw.iter().all(|c| c.fg.starts_with("ansi-") && c.bg == "well"), "{s:?} {raw:?}");
        assert_eq!(contrast_report(t).len(), contrast_report_rendered(t).len());
    }
}

#[test]
fn neutral_terminal_keeps_source_palette_and_corrects_at_paint() {
    for s in SCHEMES {
        let p = TermPalette::for_theme("neutral", s, &ThemeInputs::default(), false).unwrap();
        let x = native("neutral", s).unwrap().extra;
        assert_eq!((p.cursor.r, p.cursor.g, p.cursor.b), (x.term_cursor.r(), x.term_cursor.g(), x.term_cursor.b()));
        for i in 0..16u8 {
            let (fg, bg) = p.cell_colors(TermColor::Indexed(i), TermColor::Default, false);
            assert_eq!(fg, minimum_contrast(p.ansi[i as usize], bg, MIN_CONTRAST));
            assert!(fg.contrast_with(bg) >= 4.5, "{s:?} ansi {i}");
        }
        let want = if s.is_light() { "#cc0000" } else { "#cc6666" };
        assert_eq!(p.ansi[1], Rgba8::parse(want).unwrap());
    }
}

#[test]
fn readable_text_on_extra_grounds() {
    use ui_base::theme::color::{contrast, over, parse_color};
    let flat = |c: Rgba, bg: [f64; 3]| {
        let p = parse_color(&c.to_hex()).unwrap();
        over(p.rgb, p.a, bg)
    };
    for s in SCHEMES {
        let t = generated::tokens("neutral", s).unwrap();
        let x = native("neutral", s).unwrap().extra;
        let canvas = flat(t.canvas, [0.0; 3]);
        let side = flat(t.side, canvas);
        let raised = flat(t.raised, canvas);
        let chat = flat(x.chat_bg, canvas);
        let pairs = [
            ("ink rail-hover", t.ink, flat(x.rail_hover, side)),
            ("ink rail-selected", t.ink, flat(x.rail_selected, side)),
            ("muted rail-hover", t.ink_muted, flat(x.rail_hover, side)),
            ("ink tab chon", t.ink, flat(t.tab_on_bg, canvas)),
            ("muted tab hover", t.ink_muted, flat(x.tab_hover, canvas)),
            ("ink menu-hover", t.ink, flat(x.menu_hover, raised)),
            ("danger menu", x.menu_danger, raised),
            ("ink palette-selected", t.ink, flat(x.palette_selected, raised)),
            ("ink file-selected", t.ink, flat(x.file_selected, flat(x.app_canvas, canvas))),
            ("ink notice", t.ink, flat(x.notice_bg, canvas)),
            ("ink diff add", t.ink, flat(x.diff_add_gutter, canvas)),
            ("ink diff del", t.ink, flat(x.diff_del_gutter, canvas)),
            ("chat ink", x.chat_ink, chat),
            ("chat faint", x.chat_faint, chat),
            ("chat ink user", x.chat_ink, flat(x.chat_user, chat)),
            ("link", x.link, chat),
        ];
        for (name, fg, bg) in pairs {
            let r = contrast(flat(fg, bg), bg);
            assert!(r >= 4.5, "{s:?} {name} {r:.2}");
        }
        for (name, fg, bg) in [("question", x.question, side), ("working-mark", x.working_mark, side), ("focus", t.focus, canvas)] {
            let r = contrast(flat(fg, bg), bg);
            assert!(r >= 3.0, "{s:?} {name} {r:.2}");
        }
    }
}

#[test]
fn native_kind_is_separate_from_web_palettes() {
    let def = generated::theme("neutral").unwrap();
    assert_eq!(def.kind, Kind::Native);
    assert!(!def.is_default && !def.stars);
    assert!(!db().is_palette("neutral"));
    assert!(!ui_base::theme::start::is_theme_id("neutral-dark"));
    assert_eq!(ui_base::theme::start::default_theme(true), "orrery-light");
    assert_eq!(ui_base::theme::start::default_theme(false), "galaxy");
}

#[test]
fn every_other_variant_derives_extras_from_its_own_tokens() {
    for v in generated::VARIANTS.iter().filter(|v| v.theme != "neutral") {
        let map = resolve(db(), v.theme, v.scheme, &ThemeInputs::default()).unwrap();
        let t = generated::Tokens::from_map(&map);
        let x = ui_base::theme::extra::extra(v.theme, v.scheme, &t);
        assert_eq!(x, Extra::derive(&t), "{}", v.key);
        assert_eq!((x.seam, x.menu_hover, x.chat_bg, x.term_cursor), (t.line_strong, t.hover, t.canvas, t.accent), "{}", v.key);
        assert!(native(v.theme, v.scheme).is_none());
    }
}
