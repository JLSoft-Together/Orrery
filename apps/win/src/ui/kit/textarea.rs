use super::e2e::{e2e_id, mark};
use super::form::field_look;
use crate::ui::text_edit::TextEdit;
use crate::ui::theme::theme;
use crate::ui::tokens::parts::Field;
use crate::ui::tokens::{Space, Type};
use gpui::{
    App, Bounds, ClipboardItem, Context, ElementInputHandler, EntityInputHandler, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Pixels, Point, Render, ScrollHandle, SharedString,
    TextLayout, UTF16Selection, Window, canvas, div, prelude::*,
};
#[path = "textarea_chat.rs"]
mod chat;

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

pub const DEFAULT_MAX_LINES: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextAreaEvent {
    Changed(String),
    Submit,
}

pub fn visible_window(total: usize, caret_line: usize, max_lines: usize) -> Range<usize> {
    let shown = total.min(max_lines.max(1));
    let start = (caret_line + 1).saturating_sub(shown).min(total - shown);
    start..start + shown
}

pub struct TextArea {
    name: SharedString,
    edit: TextEdit,
    placeholder: SharedString,
    max_lines: usize,
    chat: bool,
    scroll: ScrollHandle,
    layout: Option<TextLayout>,
    focus: FocusHandle,
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

impl EventEmitter<TextAreaEvent> for TextArea {}

impl Focusable for TextArea {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl TextArea {
    pub fn new(name: impl Into<SharedString>, placeholder: SharedString, cx: &mut Context<Self>) -> TextArea {
        TextArea { name: name.into(), edit: TextEdit::default(), placeholder, max_lines: DEFAULT_MAX_LINES, chat: false, scroll: ScrollHandle::new(), layout: None, focus: cx.focus_handle(), bounds: Rc::new(Cell::new(Bounds::default())) }
    }

    pub fn max_lines(mut self, n: usize) -> TextArea {
        self.max_lines = n.max(1);
        self
    }

    pub fn chat(mut self) -> TextArea {
        self.chat = true;
        self
    }

    pub fn set_placeholder(&mut self, text: SharedString) {
        self.placeholder = text;
    }

    pub fn text(&self) -> &str {
        self.edit.text()
    }

    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.edit.set(text);
        self.scroll.scroll_to_bottom();
        self.changed(cx);
    }

    pub fn is_composing(&self) -> bool {
        self.edit.is_composing()
    }

    pub fn line_count(&self) -> usize {
        self.edit.text().split('\n').count()
    }

    pub fn shown_lines(&self) -> usize {
        self.line_count().min(self.max_lines)
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        cx.emit(TextAreaEvent::Changed(self.edit.text().to_owned()));
        cx.notify();
    }

    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        if self.edit.is_composing() {
            return;
        }
        let ks = &ev.keystroke;
        let secondary = if cfg!(target_os = "macos") { ks.modifiers.platform } else { ks.modifiers.control };
        let edited = match ks.key.as_str() {
            "enter" if self.chat && !secondary && !ks.modifiers.shift => {
                cx.stop_propagation();
                cx.emit(TextAreaEvent::Submit);
                return;
            }
            "enter" if secondary && !self.chat => {
                cx.stop_propagation();
                cx.emit(TextAreaEvent::Submit);
                return;
            }
            "enter" => {
                self.edit.commit(None, "\n");
                true
            }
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
            "up" => {
                self.edit.up();
                false
            }
            "down" => {
                self.edit.down();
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
                    self.edit.commit(None, &t.replace('\r', ""));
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
        if edited { self.changed(cx) } else { cx.notify() }
    }
}

impl Render for TextArea {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.chat {
            return self.render_chat(window, cx).into_any_element();
        }
        let th = theme(cx).clone();
        let focused = self.focus.is_focused(window);
        let (caret_line, _) = self.edit.line_col();
        let (before, after) = self.edit.split();
        let composing = self.edit.marked().to_owned();
        let full = format!("{before}{composing}{after}");
        let lines: Vec<&str> = full.split('\n').collect();
        let empty = full.is_empty();
        let win = visible_window(lines.len(), caret_line, self.max_lines);
        let mut col = div().flex().flex_col().w_full().min_w_0().overflow_hidden().text_color(th.ink);
        if empty {
            col = col.child(div().min_h(Type::MD_LINE).flex().items_center().text_color(th.ink_faint).child(self.placeholder.clone()));
        } else {
            for line in &lines[win.clone()] {
                col = col.child(div().min_h(Type::MD_LINE).whitespace_nowrap().child(SharedString::from((*line).to_owned())));
            }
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
        let node = mark(e2e_id("textarea", &self.name), "textfield").value(self.edit.text().to_string()).focused(focused);
        let id = e2e_id("textarea", &self.name);
        let d = div()
            .id(id.clone())
            .debug_selector(|| id.to_string())
            .track_focus(&self.focus)
            .relative()
            .w_full()
            .min_h(Field::AREA_MIN_H)
            .px(Field::PAD_X)
            .py(Space::MD)
            .text_size(Field::TEXT)
            .line_height(Type::MD_LINE)
            .cursor_text()
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, window, cx| window.focus(&this.focus, cx)))
            .child(col)
            .child(hook)
            .children(node);
        field_look(d, focused, false, cx).into_any_element()
    }
}

impl EntityInputHandler for TextArea {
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
        self.edit.commit(range, &text.replace('\r', ""));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_follows_caret_and_is_capped() {
        assert_eq!(visible_window(3, 2, 8), 0..3);
        assert_eq!(visible_window(20, 19, 8), 12..20);
        assert_eq!(visible_window(20, 0, 8), 0..8);
        assert_eq!(visible_window(20, 10, 8), 3..11);
        assert_eq!(visible_window(1, 0, 8), 0..1);
    }
}
