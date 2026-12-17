use gpui::{TestAppContext, VisualTestContext, px, size};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::palette::{PaletteItem, PaletteView, Scope, Section};
use orrery_win::ui::icons::Icon;
use orrery_win::window::main_win::install_globals;

fn open(w: f32, n: usize, cx: &mut TestAppContext) -> &mut VisualTestContext {
    open_in(w, n, Scope::All, cx)
}

fn open_in(w: f32, n: usize, scope: Scope, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let items = (0..n).map(|i| PaletteItem { label: format!("Command {i}").into(), icon: Icon::Plus, hint: None, section: Section::Commands, rank: 0 }).collect();
    let (view, vcx) = cx.add_window_view(|_, cx| PaletteView::new(items, "x".into(), cx));
    view.update(vcx, |p, cx| p.set_tab(scope, cx));
    vcx.simulate_resize(size(px(w), px(900.0)));
    vcx.run_until_parked();
    vcx
}

fn b(cx: &mut VisualTestContext, s: &'static str) -> gpui::Bounds<gpui::Pixels> {
    cx.debug_bounds(s).unwrap_or_else(|| panic!("{s} is not on screen"))
}

fn near(what: &str, got: gpui::Pixels, want: f32) {
    let got = f32::from(got);
    assert!((got - want).abs() <= 0.5, "{what}: {got} is not {want}");
}

#[gpui::test]
fn frame_is_660_with_a_48_field_and_44_rows(cx: &mut TestAppContext) {
    let cx = open(1400.0, 6, cx);
    near("frame", b(cx, "pal-frame").size.width, 660.0);
    near("field", b(cx, "pal-field").size.height, 48.0);
    near("row", b(cx, "pal-row").size.height, 44.0);
}

#[gpui::test]
fn list_is_capped_at_600_and_frame_shrinks_to_90_percent(cx: &mut TestAppContext) {
    let cx = open_in(1400.0, 40, Scope::Commands, cx);
    near("list", b(cx, "pal-list").size.height, 600.0);
    let cx = open(500.0, 3, cx);
    near("narrow frame", b(cx, "pal-frame").size.width, 450.0);
}
