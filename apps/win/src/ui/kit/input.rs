use super::text::{Tone, icon};
use crate::ui::icons::Icon;
use crate::ui::text_edit::TextEdit;
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space, Type};
use gpui::{
    App, Bounds, ClipboardItem, Context, ElementInputHandler, EntityInputHandler, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Pixels, Point, Render,
    SharedString, UTF16Selection, Window, canvas, div, prelude::*,
};
use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum InputEvent {
    Changed(String),
}

pub struct TextInput {
    edit: TextEdit,
    placeholder: SharedString,
    lead: Option<Icon>,
    focus: FocusHandle,
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

impl EventEmitter<InputEvent> for TextInput {}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl TextInput {
    pub fn new(placeholder: SharedString, lead: Option<Icon>, cx: &mut Context<Self>) -> TextInput {
        TextInput { edit: TextEdit::default(), placeholder, lead, focus: cx.focus_handle(), bounds: Rc::new(Cell::new(Bounds::default())) }
    }

    pub fn text(&self) -> &str {
        self.edit.text()
    }

    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.edit.set(text);
        self.changed(cx);
    }

    pub fn set_placeholder(&mut self, placeholder: SharedString) {
        self.placeholder = placeholder;
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        cx.emit(InputEvent::Changed(self.edit.text().to_owned()));
        cx.notify();
    }

    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        if self.edit.is_composing() {
            return;
        }
        let ks = &ev.keystroke;
        let secondary = if cfg!(target_os = "macos") { ks.modifiers.platform } else { ks.modifiers.control };
        let edited = match ks.key.as_str() {
            "backspace" => self.edit.backspace(),
            "delete" => self.edit.delete(),
            "left" => {
                self.edit.left();
                false
            }
            "right" => {
                self.edit.right();
                false
            }
            "home" => {
                self.edit.home();
                false
            }
            "end" => {
                self.edit.end();
                false
            }
            "v" if secondary => match cx.read_from_clipboard().and_then(|c| c.text()) {
                Some(t) => {
                    self.edit.commit(None, &t.replace(['\r', '\n'], " "));
                    true
                }
                None => false,
            },
            "c" if secondary && ks.modifiers.shift => {
                cx.write_to_clipboard(ClipboardItem::new_string(self.edit.text().to_owned()));
                false
            }
            _ => return,
        };
        cx.stop_propagation();
        if edited {
            self.changed(cx);
        } else {
            cx.notify();
        }
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = theme(cx).clone();
        let focused = self.focus.is_focused(window);
        let caret = div().w(Size::CARET).h(Type::MD).flex_none().bg(if focused { th.ink } else { gpui::transparent_black() });
        let (before, after) = self.edit.split();
        let empty = before.is_empty() && after.is_empty() && !self.edit.is_composing();
        let mut row = div().flex().flex_1().min_w_0().items_center().overflow_hidden().whitespace_nowrap().text_color(th.ink);
        if empty {
            row = row.child(caret).child(div().text_color(th.ink_faint).child(self.placeholder.clone()));
        } else {
            row = row.child(SharedString::from(before.to_owned()));
            if self.edit.is_composing() {
                row = row.child(div().border_b_1().border_color(th.ink).child(SharedString::from(self.edit.marked().to_owned())));
            }
            row = row.child(caret).child(SharedString::from(after.to_owned()));
        }
        let (focus, slot, entity) = (self.focus.clone(), self.bounds.clone(), cx.entity());
        let hook = canvas(
            |bounds, _, _| bounds,
            move |bounds, _, window, cx| {
                slot.set(bounds);
                if focus.is_focused(window) {
                    window.handle_input(&focus, ElementInputHandler::new(bounds, entity.clone()), cx);
                }
            },
        )
        .absolute()
        .size_full();
        let mut d = div()
            .id("text-input")
            .track_focus(&self.focus)
            .relative()
            .flex()
            .items_center()
            .gap(Space::MD)
            .h(Size::CONTROL)
            .text_size(Type::MD)
            .cursor_text()
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, window, cx| window.focus(&this.focus, cx)));
        if let Some(i) = self.lead {
            d = d.child(icon(i, Tone::Tertiary, cx));
        }
        d.child(row).child(hook)
    }
}

impl EntityInputHandler for TextInput {
    fn text_for_range(&mut self, range: Range<usize>, adjusted: &mut Option<Range<usize>>, _: &mut Window, _: &mut Context<Self>) -> Option<String> {
        let (text, got) = self.edit.text_for_range(range);
        *adjusted = Some(got);
        Some(text)
    }

    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        let c = self.edit.caret_utf16();
        Some(UTF16Selection { range: c..c, reversed: false })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.edit.marked_range()
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.edit.unmark();
        self.changed(cx);
    }

    fn replace_text_in_range(&mut self, range: Option<Range<usize>>, text: &str, _: &mut Window, cx: &mut Context<Self>) {
        if text.chars().any(char::is_control) {
            return;
        }
        self.edit.commit(range, text);
        self.changed(cx);
    }

    fn replace_and_mark_text_in_range(&mut self, _: Option<Range<usize>>, text: &str, _: Option<Range<usize>>, _: &mut Window, cx: &mut Context<Self>) {
        self.edit.mark(text);
        cx.notify();
    }

    fn bounds_for_range(&mut self, _: Range<usize>, _: Bounds<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<Bounds<Pixels>> {
        Some(self.bounds.get())
    }

    fn character_index_for_point(&mut self, _: Point<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.edit.caret_utf16())
    }
}
