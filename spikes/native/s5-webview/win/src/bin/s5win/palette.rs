use std::rc::Rc;

use gpui::{
    AppContext, Bounds, Context, Entity, Focusable, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    Render, Styled, Window, WindowBounds, WindowKind, WindowOptions, div, point, px, rgb, size,
};
use gpui_kit::component::input::{Input, InputState};

use crate::ui::{COLOR_OVERLAY, Shared};
use crate::web::raw_hwnd;

pub struct Palette {
    sh: Rc<Shared>,
    focus: FocusHandle,
    input: Entity<InputState>,
}

impl Palette {
    pub fn new(sh: Rc<Shared>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        let input = cx.new(|cx| InputState::new(window, cx));
        Self { sh, focus, input }
    }
}

impl Render for Palette {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = self.sh.popup_text.borrow().clone();
        if self.sh.popup_focus_input.get() {
            let f = self.input.read(cx).focus_handle(cx);
            window.focus(&f, cx);
            self.sh.popup_focus_input.set(false);
        } else if !window.is_window_active() || self.sh.popup_focus_self.get() {
            window.focus(&self.focus, cx);
            self.sh.popup_focus_self.set(false);
        }
        self.sh.popup_frames.set(self.sh.popup_frames.get() + 1);
        div()
            .id("palette")
            .size_full()
            .bg(rgb(COLOR_OVERLAY))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, _| {
                if ev.keystroke.key == "escape" {
                    this.sh.popup_closed.set(true);
                    window.remove_window();
                } else if let Some(c) = &ev.keystroke.key_char {
                    this.sh.popup_text.borrow_mut().push_str(c);
                }
            }))
            .text_color(rgb(0xffffff))
            .child(div().p_2().child(format!("palette popup: {text}")))
            .child(div().p_2().child(Input::new(&self.input)))
    }
}

pub fn options(x: f64, y: f64, w: f64, h: f64) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(x as f32), px(y as f32)), size(px(w as f32), px(h as f32))))),
        titlebar: None,
        kind: WindowKind::PopUp,
        focus: true,
        show: true,
        is_movable: false,
        is_resizable: false,
        inactive_frame_interval: None,
        ..Default::default()
    }
}

pub fn build(sh: Rc<Shared>) -> impl FnOnce(&mut Window, &mut gpui::App) -> Entity<Palette> {
    move |window, cx| {
        sh.popup_hwnd.set(raw_hwnd(&*window));
        cx.new(|cx| Palette::new(sh.clone(), window, cx))
    }
}
