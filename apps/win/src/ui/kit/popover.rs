use super::e2e::e2e_id;
use super::overlay::OverlayModel;
use super::surface::popover as panel_base;
use crate::ui::tokens::parts::Menu;
use crate::ui::tokens::{Size, Space};
use gpui::{AnyElement, App, FocusHandle, IntoElement, KeyDownEvent, MouseButton, Pixels, RenderOnce, SharedString, Window, deferred, div, prelude::*};
use std::rc::Rc;

type Dismiss = Rc<dyn Fn(Option<String>, &mut Window, &mut App)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopoverSide {
    Below,
    Above,
}

#[derive(IntoElement)]
pub struct Popover {
    name: SharedString,
    content: AnyElement,
    side: PopoverSide,
    width: Pixels,
    return_to: Option<String>,
    focus: Option<FocusHandle>,
    on_dismiss: Option<Dismiss>,
}

impl Popover {
    pub fn new(name: impl Into<SharedString>, content: impl IntoElement) -> Popover {
        Popover { name: name.into(), content: content.into_any_element(), side: PopoverSide::Below, width: Size::MENU_W, return_to: None, focus: None, on_dismiss: None }
    }

    pub fn side(mut self, side: PopoverSide) -> Popover {
        self.side = side;
        self
    }

    pub fn width(mut self, w: Pixels) -> Popover {
        self.width = w;
        self
    }

    pub fn return_to(mut self, target: &str) -> Popover {
        self.return_to = Some(target.to_owned());
        self
    }

    pub fn focus(mut self, handle: FocusHandle) -> Popover {
        self.focus = Some(handle);
        self
    }

    pub fn on_dismiss(mut self, f: impl Fn(Option<String>, &mut Window, &mut App) + 'static) -> Popover {
        self.on_dismiss = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Popover {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut d = panel_base(cx).id(e2e_id("popover", &self.name)).absolute().left_0().w(self.width);
        d = match self.side {
            PopoverSide::Below => d.top_full().mt(Space::XS),
            PopoverSide::Above => d.bottom_full().mb(Space::XS),
        };
        if let Some(f) = &self.focus {
            d = d.track_focus(f);
        }
        if let Some(h) = self.on_dismiss {
            let (esc, out) = (h.clone(), h);
            let (target_esc, target_out) = (self.return_to.clone(), self.return_to);
            d = d
                .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    if ev.keystroke.key == "escape" {
                        let mut m = OverlayModel::floating("popover");
                        m.open(target_esc.as_deref());
                        if let super::overlay::OverlayOutcome::Closed(t) = m.escape() {
                            cx.stop_propagation();
                            esc(t, window, cx);
                        }
                    }
                })
                .on_mouse_down_out(move |_, window, cx| {
                    let mut m = OverlayModel::floating("popover");
                    m.open(target_out.as_deref());
                    if let super::overlay::OverlayOutcome::Closed(t) = m.outside_click(false) {
                        out(t, window, cx);
                    }
                });
        }
        deferred(d.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(self.content)).with_priority(1)
    }
}

#[derive(IntoElement)]
pub struct FloatingMenu {
    width: Pixels,
    margin: Pixels,
    content: AnyElement,
}

impl FloatingMenu {
    pub fn new(width: Pixels, margin: Pixels, content: impl IntoElement) -> FloatingMenu {
        FloatingMenu { width, margin, content: content.into_any_element() }
    }
}

impl RenderOnce for FloatingMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chrome = (self.margin + Menu::PAD + Size::HAIRLINE) * 2.0;
        let room = (window.viewport_size().height - chrome).max(Menu::ROW_H);
        panel_base(cx)
            .w(self.width)
            .debug_selector(|| "kit.floating".into())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(div().id("kit.floating.scroll").flex().flex_col().max_h(room).overflow_y_scroll().child(div().flex_none().child(self.content)))
    }
}
