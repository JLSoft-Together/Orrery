use super::dialog::tab_trap;
use super::e2e::e2e_id;
use super::overlay::OverlayModel;
use super::surface::{Elevation, panel, scrim};
use super::text::{Tone, icon};
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::motion;
use crate::ui::tokens::parts::{Dialog, Sheet};
use crate::ui::tokens::{Size, Type};
use core_vm::motion::{Ease, Token};
use gpui::{AnimationExt, AnyElement, App, FocusHandle, FontWeight, IntoElement, KeyDownEvent, MouseButton, Pixels, RenderOnce, SharedString, Window, div, prelude::*};
use std::rc::Rc;

type Close = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct SideSheet {
    name: SharedString,
    title: SharedString,
    body: AnyElement,
    width: Pixels,
    busy: bool,
    focus: Option<FocusHandle>,
    stops: Vec<FocusHandle>,
    on_close: Option<Close>,
}

impl SideSheet {
    pub fn new(name: impl Into<SharedString>, title: impl Into<SharedString>, body: impl IntoElement) -> SideSheet {
        SideSheet { name: name.into(), title: title.into(), body: body.into_any_element(), width: Size::SHEET_W, busy: false, focus: None, stops: Vec::new(), on_close: None }
    }

    pub fn width(mut self, w: Pixels) -> SideSheet {
        self.width = w;
        self
    }

    pub fn busy(mut self, on: bool) -> SideSheet {
        self.busy = on;
        self
    }

    pub fn focus(mut self, handle: FocusHandle, stops: Vec<FocusHandle>) -> SideSheet {
        self.focus = Some(handle);
        self.stops = stops;
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> SideSheet {
        self.on_close = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for SideSheet {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx).clone();
        let busy = self.busy;
        let on_close = self.on_close;
        let mut close_btn = div().id(e2e_id("sheet.close", &self.name)).size(Size::KBD).flex().items_center().justify_center().cursor_pointer().child(icon(Icon::Close, Tone::Tertiary, cx));
        if let (Some(c), false) = (on_close.clone(), busy) {
            close_btn = close_btn.on_click(move |_, window, cx| c(window, cx));
        }
        let head = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .h(Size::PAGE_HEAD)
            .px(Dialog::PAD)
            .child(div().text_size(Type::LG).font_weight(FontWeight::SEMIBOLD).text_color(th.ink).child(self.title))
            .child(close_btn);
        let mut frame = panel(Elevation::Floating, cx)
            .id(e2e_id("sheet", &self.name))
            .absolute()
            .top_0()
            .bottom_0()
            .right_0()
            .w(self.width.min(Sheet::MAX_W))
            .bg(th.raised)
            .rounded(Size::NONE)
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(head)
            .child(div().flex_1().min_h_0().overflow_hidden().px(Dialog::PAD).pb(Dialog::PAD).child(self.body));
        if let Some(f) = &self.focus {
            frame = frame.track_focus(f);
        }
        let (stops, key_close) = (self.stops, on_close.clone());
        let frame = frame.on_key_down(move |ev: &KeyDownEvent, window, cx| match ev.keystroke.key.as_str() {
            "escape" => {
                cx.stop_propagation();
                if let (Some(c), false) = (&key_close, busy) {
                    c(window, cx);
                }
            }
            "tab" => {
                let mut m = OverlayModel::modal("sheet");
                m.open(None);
                if tab_trap(&stops, ev.keystroke.modifiers.shift, window, cx, &m) {
                    cx.stop_propagation();
                }
            }
            _ => {}
        });
        let mut shade = scrim(cx).id(e2e_id("sheet.scrim", &self.name));
        if let (Some(c), false) = (on_close, busy) {
            shade = shade.on_click(move |_, window, cx| c(window, cx));
        }
        let prefs = motion::prefs(cx);
        let slide = self.width * if prefs.shift() > 0.0 { 1.0 } else { 0.0 };
        let frame = match motion::animation_for(&prefs, Token::Slow, Ease::Enter) {
            Some(a) => frame.with_animation(e2e_id("sheet.enter", &self.name), a, move |d, t| d.right(slide * (t - 1.0)).opacity(t)).into_any_element(),
            None => frame.into_any_element(),
        };
        div().absolute().inset_0().overflow_hidden().child(shade).child(frame)
    }
}
