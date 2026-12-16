use gpui::TestAppContext;
use orrery_win::ui::kit::{Elevation, shadow};
use orrery_win::ui::shape::{self, Corner, parse_shadow};
use orrery_win::ui::theme::{ThemeId, set_theme, theme};
use orrery_win::ui::tokens::Radius;
use std::fs;
use std::path::Path;
use ui_base::theme::generated;
use ui_base::theme::shape::has_own_shape;

fn legacy() -> Vec<ThemeId> {
    ThemeId::ALL.into_iter().filter(|id| has_own_shape(id.source().0)).collect()
}

#[test]
fn fifteen_legacy_themes_carry_their_own_shape() {
    let mut sources: Vec<&str> = legacy().iter().map(|id| id.source().0).collect();
    sources.sort_unstable();
    sources.dedup();
    assert_eq!(sources.len(), 15);
}

#[gpui::test]
fn theme_shape_equals_generated_for_every_theme(cx: &mut TestAppContext) {
    cx.update(|cx| {
        for id in ThemeId::ALL {
            set_theme(id, cx);
            assert_eq!(theme(cx).shape, *generated::shape(id.source().0), "{}", id.as_str());
        }
    });
}

#[gpui::test]
fn corners_and_density_follow_shape(cx: &mut TestAppContext) {
    cx.update(|cx| {
        for id in ThemeId::ALL {
            set_theme(id, cx);
            let s = theme(cx).shape;
            let want = if s.is_frame() {
                [Radius::TAG, Radius::CONTROL, Radius::CARD, Radius::DIALOG].map(f32::from)
            } else {
                [s.radius_inner, s.radius_control, s.radius_card, s.radius_window].map(f32::from)
            };
            assert_eq!(f32::from(shape::radius(Corner::Tag, cx)), want[0]);
            assert_eq!(f32::from(shape::radius(Corner::Control, cx)), want[1]);
            assert_eq!(f32::from(shape::radius(Corner::Card, cx)), want[2]);
            assert_eq!(f32::from(shape::radius(Corner::Dialog, cx)), want[3]);
            assert_eq!(f32::from(shape::row_h(cx)), f32::from(s.row));
            assert_eq!(f32::from(shape::tab_h(cx)), f32::from(s.tab));
            assert_eq!(f32::from(shape::pane_head_h(cx)), f32::from(s.pane_head));
        }
    });
}

#[gpui::test]
fn console_is_square_mono_upper_and_others_are_not(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let console = ThemeId::parse("console").expect("console");
        set_theme(console, cx);
        let s = theme(cx).shape;
        assert!(s.label_mono && s.label_upper);
        assert_eq!(s.label_tracking_milli_em, 80);
        assert_eq!(shape::label_text("abc", cx).as_ref(), "ABC");
        let dracula = ThemeId::parse("dracula").expect("dracula");
        set_theme(dracula, cx);
        assert!(!theme(cx).shape.label_mono && !theme(cx).shape.label_upper);
        assert_eq!(shape::label_text("abc", cx).as_ref(), "abc");
        assert!(f32::from(shape::radius(Corner::Card, cx)) > 6.0);
    });
}

#[gpui::test]
fn raised_shadow_uses_card_shadow_when_theme_has_one(cx: &mut TestAppContext) {
    cx.update(|cx| {
        for id in ThemeId::ALL {
            set_theme(id, cx);
            let raised = shadow(Elevation::Raised, cx);
            match theme(cx).shape.card_shadow {
                Some(css) => assert_eq!(raised.len(), parse_shadow(css).len(), "{}", id.as_str()),
                None => assert_eq!(raised.len(), 1, "{}", id.as_str()),
            }
            assert!(shape::card_shadow(cx).is_some() == theme(cx).shape.card_shadow.is_some());
        }
    });
}

#[test]
fn every_legacy_card_shadow_parses() {
    for id in legacy() {
        let css = generated::shape(id.source().0).card_shadow.expect("legacy has shadow");
        let layers = parse_shadow(css);
        assert!(!layers.is_empty(), "{css}");
        assert!(layers.iter().all(|l| l.color.a > 0));
    }
}

fn rs_files(dir: &Path, out: &mut Vec<String>) {
    for e in fs::read_dir(dir).expect("dir").flatten() {
        let p = e.path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(fs::read_to_string(&p).expect("read"));
        }
    }
}

#[test]
fn components_never_branch_on_theme_id() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rs_files(&root.join("ui/kit"), &mut files);
    rs_files(&root.join("features"), &mut files);
    for text in files {
        for line in text.lines() {
            let l = line.trim_start();
            if l.starts_with("#[") {
                continue;
            }
            let compares = l.contains("==") || l.contains("!=") || l.contains("matches!");
            assert!(!(l.contains("ThemeId::") && compares), "{l}");
            assert!(!l.contains("theme(cx).id ==") && !l.contains("th.id ==") && !l.contains(".id == ThemeId"), "{l}");
        }
    }
}
