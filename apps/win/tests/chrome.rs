use gpui::TestAppContext;
use orrery_win::ui::chrome::{hairline, pane, ring, tints};
use orrery_win::ui::kit::{Elevation, shadow};
use orrery_win::ui::theme::{Theme, ThemeId, hsla_of, set_theme, theme};
use ui_base::theme::elevation::{Chrome, Level};
use ui_base::theme::generated::{self, frame};
use ui_base::theme::resolve::{ThemeInputs, resolve_default};

fn expected(id: ThemeId) -> Chrome {
    let (src, scheme) = id.source();
    let map = resolve_default(src, scheme, &ThemeInputs::default()).expect("resolve");
    Chrome::of_map(&map, scheme).expect("chrome")
}

#[test]
fn theme_loads_chrome_from_resolved_tokens_for_every_variant() {
    for id in ThemeId::ALL {
        assert_eq!(Theme::load(id).elev, expected(id), "{}", id.as_str());
    }
}

#[gpui::test]
fn three_levels_follow_chrome_in_every_theme(cx: &mut TestAppContext) {
    cx.update(|cx| {
        for id in ThemeId::ALL {
            set_theme(id, cx);
            let th = theme(cx);
            assert!(shadow(Elevation::Hairline, cx).is_empty(), "{}", id.as_str());
            for (e, level) in [(Elevation::Raised, Level::Raised), (Elevation::Floating, Level::Floating)] {
                let got = shadow(e, cx);
                let spec = th.elev.shadow(level).expect("spec");
                assert_eq!(got.len(), 1, "{}", id.as_str());
                assert_eq!(f32::from(got[0].offset.y), f32::from(spec.dy), "{}", id.as_str());
                assert_eq!(f32::from(got[0].blur_radius), f32::from(spec.blur), "{}", id.as_str());
                assert_eq!(f32::from(got[0].spread_radius), f32::from(spec.spread), "{}", id.as_str());
                assert_eq!(got[0].color, hsla_of(spec.color), "{}", id.as_str());
            }
            assert!(ring(th, Level::Raised).is_none());
            assert_eq!(ring(th, Level::Hairline).map(|r| r.1), Some(hairline(th)));
            assert_eq!(ring(th, Level::Floating).map(|r| r.1), Some(hairline(th)));
            assert_eq!(Level::ALL.len(), 3);
        }
    });
}

#[gpui::test]
fn floating_is_deeper_than_raised(cx: &mut TestAppContext) {
    cx.update(|cx| {
        for id in ThemeId::ALL {
            set_theme(id, cx);
            let (r, f) = (&shadow(Elevation::Raised, cx)[0], &shadow(Elevation::Floating, cx)[0]);
            assert!(f.blur_radius > r.blur_radius && f.offset.y > r.offset.y, "{}", id.as_str());
        }
    });
}

#[gpui::test]
fn tints_come_from_chrome(cx: &mut TestAppContext) {
    cx.update(|cx| {
        for id in ThemeId::ALL {
            set_theme(id, cx);
            let th = theme(cx);
            let t = tints(th);
            assert_eq!(t.hover, hsla_of(th.elev.tint_hover));
            assert_eq!(t.selected, hsla_of(th.elev.tint_selected));
            assert_eq!(t.accent, hsla_of(th.elev.tint_accent));
        }
    });
}

#[gpui::test]
fn pane_geometry_follows_shape_without_id_branch(cx: &mut TestAppContext) {
    cx.update(|cx| {
        for id in ThemeId::ALL {
            set_theme(id, cx);
            let th = theme(cx);
            let p = pane(th);
            let shape = *generated::shape(id.source().0);
            let radius = if shape.is_frame() { frame::PANE_CARD_RADIUS_NEXT } else { shape.radius_card };
            assert_eq!(p.geom.card_radius, radius, "{}", id.as_str());
            assert_eq!(p.geom.head_h, shape.pane_head, "{}", id.as_str());
            assert_eq!(p.geom.tab_h, shape.tab, "{}", id.as_str());
            assert_eq!(p.geom.tab_radius, shape.tab / 2, "{}", id.as_str());
            assert_eq!(p.geom.seam_w, frame::PANE_SEAM_W);
            assert_eq!(p.colors.border, hairline(th));
            assert_eq!(p.colors.tab_hover, tints(th).hover);
            assert_eq!(p.colors.tab_active, tints(th).selected);
            assert_eq!(p.colors.tab_active_accent, tints(th).accent);
        }
    });
}
