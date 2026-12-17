use gpui::{AnyElement, App, Bounds, Context, IntoElement, Pixels, Render, TestAppContext, VisualTestContext, Window, div, prelude::*, px, size};
use orrery_win::ui::theme::{Theme, ThemeId};

pub type Draw = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

pub struct Stage(pub Draw);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let el = (self.0)(window, cx);
        div().size_full().relative().child(el)
    }
}

pub fn stage(theme: ThemeId, cx: &mut TestAppContext, draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> &mut VisualTestContext {
    cx.update(|cx| cx.set_global(Theme::load(theme)));
    let (_, vcx) = cx.add_window_view(|_, _| Stage(Box::new(draw)));
    vcx.simulate_resize(size(px(1000.0), px(700.0)));
    vcx.run_until_parked();
    vcx
}

pub fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).unwrap_or_else(|| panic!("{selector} is not on screen"))
}

pub fn near(what: &str, got: Pixels, want: f32) {
    let got = f32::from(got);
    assert!((got - want).abs() <= 0.5, "{what}: {got} is not {want}");
}

pub fn wh(cx: &mut VisualTestContext, selector: &'static str) -> (f32, f32) {
    let b = bounds(cx, selector);
    (f32::from(b.size.width), f32::from(b.size.height))
}
