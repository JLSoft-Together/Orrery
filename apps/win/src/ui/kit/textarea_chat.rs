use super::*;
use crate::ui::tokens::Size;
use gpui::{MouseButton, MouseDownEvent, StyledText, fill, point, relative, size};

pub const LINE: f32 = 1.5;

impl TextArea {
    fn put_caret(&mut self, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        if self.edit.is_composing() || self.edit.text().is_empty() {
            return;
        }
        let at = self.layout.as_ref().map(|l| l.index_for_position(ev.position).unwrap_or_else(|near| near));
        if let Some(at) = at {
            self.edit.move_to(at);
            cx.notify();
        }
    }

    pub(super) fn render_chat(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = theme(cx).clone();
        let focused = self.focus.is_focused(window);
        let (before, after) = self.edit.split();
        let head = format!("{before}{}", self.edit.marked());
        let caret = head.len();
        let full = format!("{head}{after}");
        let empty = full.is_empty();
        let shown = if empty { self.placeholder.clone() } else { SharedString::from(full) };
        let text = StyledText::new(shown);
        let layout = text.layout().clone();
        self.layout = Some(layout.clone());
        let (focus, slot, entity) = (self.focus.clone(), self.bounds.clone(), cx.entity());
        let ink = th.ink;
        let hook = canvas(
            |_, _, _| (),
            move |bounds, _, window, cx| {
                if !focus.is_focused(window) {
                    return;
                }
                let line = layout.line_height();
                let at = layout.position_for_index(caret).unwrap_or(bounds.origin);
                let here = Bounds::new(at, size(Size::CARET, line));
                slot.set(here);
                window.paint_quad(fill(Bounds::new(point(at.x, at.y), size(Size::CARET, line)), ink));
                window.handle_input(&focus, ElementInputHandler::new(here, entity.clone()), cx);
            },
        )
        .absolute()
        .size_full();
        let id = e2e_id("textarea", &self.name);
        let node = mark(id.clone(), "textfield").value(self.edit.text().to_string()).focused(focused);
        div()
            .id(id.clone())
            .debug_selector(|| id.to_string())
            .track_focus(&self.focus)
            .track_scroll(&self.scroll)
            .w_full()
            .min_w_0()
            .max_h(Type::MD * LINE * (self.max_lines as f32))
            .overflow_y_scroll()
            .line_height(relative(LINE))
            .cursor_text()
            .text_color(if empty { th.ink_faint } else { th.ink })
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::put_caret))
            .child(div().relative().w_full().min_w_0().child(text).child(hook))
            .children(node)
    }
}
