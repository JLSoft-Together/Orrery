use gpui::TestAppContext;
use orrery_win::boot::args::StartOpts;
use orrery_win::ui::chrome::{layer_shadow, level_for, level_shadow};
use orrery_win::ui::fonts;
use orrery_win::ui::shape::{self, Corner};
use orrery_win::ui::theme::{Theme, ThemeId, contrast_ratio, hsla_of, set_theme, theme, theme_label};
use orrery_win::ui::tokens::{parts, shell};
use orrery_win::vm::prefs::{Prefs, load_from};
use orrery_win::window::main_win::install_globals;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use ui_base::theme::extra::{Layer, native};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn opens_with(prefs: &Prefs, os_dark: bool) -> ThemeId {
    prefs.theme.as_deref().and_then(ThemeId::parse).unwrap_or_else(|| ThemeId::for_os(os_dark))
}

#[test]
fn saved_theme_wins_and_a_fresh_install_gets_neutral() {
    let dir = std::env::temp_dir().join(format!("orrery-win-orca-prefs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    for id in ThemeId::ALL {
        let mut p = Prefs { theme: Some(id.as_str().to_owned()), ..Default::default() };
        orrery_win::vm::prefs::save_to(&dir, &p).expect("save");
        p = load_from(&dir);
        assert_eq!((opens_with(&p, true), opens_with(&p, false)), (id, id), "{}", id.as_str());
    }
    let _ = std::fs::remove_dir_all(&dir);
    let fresh = load_from(&dir);
    assert_eq!(fresh.theme, None);
    assert_eq!(opens_with(&fresh, true), ThemeId::NeutralDark);
    assert_eq!(opens_with(&fresh, false), ThemeId::NeutralLight);
}

#[gpui::test]
fn first_start_installs_neutral_and_names_it(cx: &mut TestAppContext) {
    cx.update(|cx| {
        for (dark, want) in [(true, ThemeId::NeutralDark), (false, ThemeId::NeutralLight)] {
            install_globals(&StartOpts { prefs: false, ..Default::default() }, dark, cx);
            assert_eq!(theme(cx).id, want);
            assert!(theme_label(want, cx).starts_with("Neutral"));
        }
    });
}

#[gpui::test]
fn corners_follow_the_spec_only_on_neutral(cx: &mut TestAppContext) {
    cx.update(|cx| {
        for id in ThemeId::ALL {
            set_theme(id, cx);
            let r = |c| f32::from(shape::radius(c, cx));
            let got = [Corner::Tag, Corner::Control, Corner::Card, Corner::Dialog, Corner::Menu, Corner::Palette, Corner::Toast].map(r);
            if id.source().0 == "neutral" {
                assert_eq!(got, [6.0, 8.0, 14.0, 10.0, 12.0, 14.0, 10.0]);
            } else {
                assert_eq!((got[4], got[5], got[6]), (got[2], got[3], got[2]), "{}", id.as_str());
            }
        }
    });
}

#[test]
fn layered_shadows_on_neutral_and_single_level_elsewhere() {
    for id in ThemeId::ALL {
        let th = Theme::load(id);
        for layer in Layer::ALL {
            let got = layer_shadow(&th, layer);
            if id.source().0 == "neutral" {
                assert!(!got.is_empty(), "{layer:?}");
            } else {
                assert_eq!(got, level_shadow(&th.elev, level_for(layer)), "{} {layer:?}", id.as_str());
            }
        }
    }
    let shape = |id, layer| layer_shadow(&Theme::load(id), layer).iter().map(|s| (f32::from(s.offset.y), f32::from(s.blur_radius), f32::from(s.spread_radius), s.inset)).collect::<Vec<_>>();
    assert_eq!(shape(ThemeId::NeutralLight, Layer::Menu), [(1.0, 2.0, 0.0, false), (8.0, 24.0, 0.0, false)]);
    assert_eq!(shape(ThemeId::NeutralDark, Layer::Menu), [(12.0, 32.0, 0.0, false)]);
    assert_eq!(shape(ThemeId::NeutralDark, Layer::Dialog), [(24.0, 72.0, 0.0, false), (1.0, 0.0, 0.0, true)]);
    assert_eq!(shape(ThemeId::NeutralDark, Layer::Toast), [(18.0, 48.0, -8.0, false), (4.0, 12.0, 0.0, false), (1.0, 0.0, 0.0, true)]);
}

#[test]
fn theme_extras_come_from_ui_base_and_old_themes_keep_their_look() {
    for id in ThemeId::ALL {
        let th = Theme::load(id);
        let (src, scheme) = id.source();
        match native(src, scheme) {
            Some(n) => assert_eq!(th.extra, ui_base::theme::extra::Extra { app_canvas: th.canvas, side_right: th.chrome, ..n.extra.map(hsla_of) }),
            None => assert_eq!((th.extra.seam, th.extra.menu_hover, th.extra.link, th.extra.scroll_thumb), (th.line_strong, th.hover, th.accent, th.fill_strong), "{}", id.as_str()),
        }
    }
    let galaxy = Theme::load(ThemeId::Galaxy);
    assert_eq!((galaxy.extra.chat_bg, galaxy.extra.editor_surface), (galaxy.canvas, galaxy.canvas));
    for id in [ThemeId::NeutralLight, ThemeId::NeutralDark] {
        let th = Theme::load(id);
        for bg in [th.canvas, th.surface, th.chrome, th.raised] {
            assert!(contrast_ratio(th.ink, bg) >= 4.5 && contrast_ratio(th.ink_faint, bg) >= 4.5, "{}", id.as_str());
        }
    }
}

#[test]
fn region_sizes_match_the_measured_table() {
    use parts::{Button, Dialog, Menu, Palette, SettingsPage, Toast, Toggle};
    use shell::{AppRail, Changes, Files, Frame, PaneHead, SideRight, SideTree, StatusBar, Tabs};
    let table = [
        (Frame::TITLEBAR_H, 36.0),
        (Frame::WIN_BTN_W, 46.0),
        (AppRail::W, 40.0),
        (SideTree::W, 280.0),
        (SideTree::PROJECT_H, 28.0),
        (SideTree::AGENT_H, 24.0),
        (Tabs::STRIP_H, 36.0),
        (Tabs::H, 26.0),
        (Tabs::MIN, 88.0),
        (Tabs::MAX, 220.0),
        (PaneHead::H, 24.0),
        (StatusBar::H, 24.0),
        (SideRight::W, 350.0),
        (Changes::ROW_H, 24.0),
        (Files::ROW_H, 26.0),
        (Button::LG, 36.0),
        (Button::MD, 32.0),
        (Button::SM, 28.0),
        (Button::XS, 24.0),
        (Menu::ROW_H, 26.0),
        (Dialog::W_SM, 420.0),
        (Toast::W, 416.0),
        (Toggle::W, 36.0),
        (Palette::W, 660.0),
        (SettingsPage::COLUMN, 720.0),
    ];
    for (i, (got, want)) in table.into_iter().enumerate() {
        assert_eq!(f32::from(got), want, "row {i}");
    }
}

fn u16_at(b: &[u8], at: usize) -> usize {
    usize::from(u16::from_be_bytes([b[at], b[at + 1]]))
}

fn u32_at(b: &[u8], at: usize) -> usize {
    u32::from_be_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]) as usize
}

fn glyphs(b: &[u8]) -> BTreeSet<u32> {
    let mut out = BTreeSet::new();
    let cmap = (0..u16_at(b, 4)).map(|i| 12 + i * 16).find(|o| &b[*o..*o + 4] == b"cmap").map(|o| u32_at(b, o + 8)).expect("cmap");
    for i in 0..u16_at(b, cmap + 2) {
        let sub = cmap + u32_at(b, cmap + 4 + i * 8 + 4);
        match u16_at(b, sub) {
            12 => {
                for g in 0..u32_at(b, sub + 12) {
                    let o = sub + 16 + g * 12;
                    out.extend(u32_at(b, o) as u32..=u32_at(b, o + 4) as u32);
                }
            }
            4 => {
                let segs = u16_at(b, sub + 6) / 2;
                for s in 0..segs {
                    let (end, start) = (u16_at(b, sub + 14 + s * 2), u16_at(b, sub + 16 + (segs + s) * 2));
                    let (delta, ro) = (u16_at(b, sub + 16 + (segs * 2 + s) * 2), sub + 16 + (segs * 3 + s) * 2);
                    for c in start..=end.min(0xfffe) {
                        let off = u16_at(b, ro);
                        let glyph = if off == 0 { (c + delta) & 0xffff } else { u16_at(b, ro + off + (c - start) * 2) };
                        if glyph != 0 {
                            out.insert(c as u32);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    out
}

fn json_text(dir: &Path, out: &mut BTreeMap<char, String>) {
    for e in std::fs::read_dir(dir).expect("i18n dir").flatten() {
        let p = e.path();
        if p.is_dir() {
            json_text(&p, out);
        } else if p.file_name().is_some_and(|n| n == "en.json" || n == "vi.json") {
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p).expect("read")).expect("json");
            for (k, s) in v.as_object().expect("object") {
                for ch in s.as_str().unwrap_or_default().chars() {
                    out.entry(ch).or_insert_with(|| format!("{} {k}", p.display()));
                }
            }
        }
    }
}

#[test]
fn every_i18n_character_has_a_glyph_in_geist_or_a_fallback() {
    let geist = glyphs(&std::fs::read(root().join("assets/fonts/geist.ttf")).expect("geist"));
    for ch in "ẮắỢợỮữĐđẶặỆệỘộỰựỴỵ0123456789".chars() {
        assert!(geist.contains(&(ch as u32)), "{ch}");
    }
    let mut used = BTreeMap::new();
    json_text(&Path::new(env!("CARGO_MANIFEST_DIR")).join("i18n"), &mut used);
    assert!(used.len() > 150, "{}", used.len());
    used.entry('₫').or_insert_with(|| "tiền".into());
    let missing: Vec<(char, String)> = used.into_iter().filter(|(c, _)| !c.is_control() && !matches!(*c as u32, 0xfe00..=0xfe0f | 0x200b..=0x200d) && !geist.contains(&(*c as u32))).collect();
    for (c, at) in &missing {
        assert!(!c.is_alphabetic(), "{c} {at}");
    }
    if cfg!(windows) {
        let sys = ["segoeui.ttf", "seguisym.ttf", "seguiemj.ttf"].map(|f| glyphs(&std::fs::read(Path::new("C:/Windows/Fonts").join(f)).expect(f)));
        for (c, at) in &missing {
            assert!(sys.iter().any(|f| f.contains(&(*c as u32))), "{c} U+{:04X} {at}", *c as u32);
        }
    }
    let chain = fonts::ui().fallbacks.map(|f| f.fallback_list().to_vec()).unwrap_or_default();
    assert_eq!(fonts::ui().family.as_ref(), "Geist");
    if cfg!(windows) {
        assert_eq!(chain, ["Segoe UI", "Segoe UI Symbol", "Segoe UI Emoji"]);
    }
}
