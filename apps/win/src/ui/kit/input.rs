use super::e2e::{e2e_id, e2e_part, mark};
use super::form::{FieldSize, field_look};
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
    name: Option<SharedString>,
    search: bool,
    invalid: bool,
    disabled: bool,
    all: bool,
    frame: Option<FieldSize>,
    secret: bool,
}

impl EventEmitter<InputEvent> for TextInput {}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl TextInput {
    pub fn new(placeholder: SharedString, lead: Option<Icon>, cx: &mut Context<Self>) -> TextInput {
        TextInput {
            edit: TextEdit::default(),
            placeholder,
            lead,
            focus: cx.focus_handle(),
            bounds: Rc::new(Cell::new(Bounds::default())),
            name: None,
            search: false,
            invalid: false,
            disabled: false,
            all: false,
            frame: None,
            secret: false,
        }
    }

    pub fn search(placeholder: SharedString, name: impl Into<SharedString>, cx: &mut Context<Self>) -> TextInput {
        let mut i = TextInput::new(placeholder, Some(Icon::Search), cx);
        i.search = true;
        i.name = Some(name.into());
        i
    }

    pub fn named(mut self, name: impl Into<SharedString>) -> TextInput {
        self.name = Some(name.into());
        self
    }

    pub fn set_invalid(&mut self, on: bool, cx: &mut Context<Self>) {
        self.invalid = on;
        cx.notify();
    }

    pub fn set_disabled(&mut self, on: bool, cx: &mut Context<Self>) {
        self.disabled = on;
        cx.notify();
    }

    pub fn is_invalid(&self) -> bool {
        self.invalid
    }

    pub fn is_composing(&self) -> bool {
        self.edit.is_composing()
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub fn secret(mut self) -> TextInput {
        self.secret = true;
        self
    }

    pub fn is_secret(&self) -> bool {
        self.secret
    }

    fn shown(&self, text: &str) -> String {
        if self.secret { crate::vm::setup_secret::dots(text) } else { text.to_owned() }
    }

    pub fn framed(mut self, size: FieldSize) -> TextInput {
        self.frame = Some(size);
        self
    }

    pub fn is_all_selected(&self) -> bool {
        self.all
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.all = false;
        self.edit.set("");
        self.changed(cx);
    }

    pub fn text(&self) -> &str {
        self.edit.text()
    }

    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.all = false;
        self.edit.set(text);
        self.changed(cx);
    }

    pub fn set_placeholder(&mut self, placeholder: SharedString) {
        self.placeholder = placeholder;
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        cx.emit(InputEvent::Changed(if self.secret { String::new() } else { self.edit.text().to_owned() }));
        cx.notify();
    }

    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        if self.edit.is_composing() || self.disabled {
            return;
        }
        let ks = &ev.keystroke;
        if ks.key == "escape" && self.search && !self.edit.text().is_empty() {
            cx.stop_propagation();
            self.clear(cx);
            return;
        }
        let secondary = if cfg!(target_os = "macos") { ks.modifiers.platform } else { ks.modifiers.control };
        let all = std::mem::take(&mut self.all);
        let edited = match ks.key.as_str() {
            "a" if secondary && !ks.modifiers.shift => {
                self.all = !self.edit.text().is_empty();
                false
            }
            "backspace" | "delete" if all => {
                self.edit.set("");
                true
            }
            "backspace" => self.edit.backspace(),
            "delete" => self.edit.delete(),
            "left" => {
                if all {
                    self.edit.home();
                } else {
                    self.edit.left();
                }
                false
            }
            "right" => {
                if all {
                    self.edit.end();
                } else {
                    self.edit.right();
                }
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
                    if all {
                        self.edit.set("");
                    }
                    self.edit.commit(None, &t.replace(['\r', '\n'], " "));
                    true
                }
                None => {
                    self.all = all;
                    false
                }
            },
            "c" if secondary && !self.secret && (ks.modifiers.shift || all) => {
                self.all = all;
                cx.write_to_clipboard(ClipboardItem::new_string(self.edit.text().to_owned()));
                false
            }
            _ => {
                self.all = all;
                return;
            }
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
            if self.all {
                row = row.child(div().bg(th.accent.opacity(0.35)).child(SharedString::from(self.shown(&format!("{before}{after}"))))).child(caret);
            } else {
                row = row.child(SharedString::from(self.shown(before)));
                if self.edit.is_composing() {
                    row = row.child(div().border_b_1().border_color(th.ink).child(SharedString::from(self.shown(self.edit.marked()))));
                }
                row = row.child(caret).child(SharedString::from(self.shown(after)));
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
        let id = self.name.as_ref().map_or_else(|| SharedString::from("text-input"), |n| e2e_id("input", n));
        let node = mark(e2e_id("input", self.name.as_deref().unwrap_or("text-input")), "textfield").value(self.shown(self.edit.text())).enabled(!self.disabled).focused(self.focus.is_focused(window));
        let show_clear = self.search && !self.edit.text().is_empty() && !self.disabled;
        let mut d = div()
            .id(id.clone())
            .debug_selector(|| id.to_string())
            .track_focus(&self.focus)
            .relative()
            .flex()
            .items_center()
            .gap(Space::MD)
            .h(Size::CONTROL)
            .text_size(Type::MD)
            .cursor_text()
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, window, cx| if !this.disabled { window.focus(&this.focus, cx) }));
        if let Some(size) = self.frame {
            d = field_look(d.w_full().h(size.height()).px(size.pad_x()).text_size(size.text()).line_height(size.line()), focused && !self.disabled, self.invalid, cx);
        } else if self.invalid {
            d = d.border_b_1().border_color(th.error);
        }
        if self.disabled {
            d = d.opacity(0.5).cursor_not_allowed();
        }
        if let Some(i) = self.lead {
            d = d.child(icon(i, Tone::Tertiary, cx));
        }
        d = d.child(row);
        if show_clear {
            let clear = div()
                .id(e2e_part("input", self.name.as_deref().unwrap_or("text-input"), "clear"))
                .flex_none()
                .size(Size::KBD)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.clear(cx)))
                .child(icon(Icon::Close, Tone::Tertiary, cx));
            d = d.child(clear);
        }
        d.child(hook).children(node)
    }
}

impl EntityInputHandler for TextInput {
    fn text_for_range(&mut self, range: Range<usize>, adjusted: &mut Option<Range<usize>>, _: &mut Window, _: &mut Context<Self>) -> Option<String> {
        if self.secret {
            return None;
        }
        let (text, got) = self.edit.text_for_range(range);
        *adjusted = Some(got);
        Some(text)
    }

    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        let c = self.edit.caret_utf16();
        Some(UTF16Selection { range: c..c, reversed: false })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        if self.secret {
            return None;
        }
        self.edit.marked_range()
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.edit.unmark();
        self.changed(cx);
    }

    fn replace_text_in_range(&mut self, range: Option<Range<usize>>, text: &str, _: &mut Window, cx: &mut Context<Self>) {
        if self.disabled || text.chars().any(char::is_control) {
            return;
        }
        if std::mem::take(&mut self.all) {
            self.edit.set("");
        }
        self.edit.commit(range, text);
        self.changed(cx);
    }

    fn replace_and_mark_text_in_range(&mut self, _: Option<Range<usize>>, text: &str, _: Option<Range<usize>>, _: &mut Window, cx: &mut Context<Self>) {
        if self.disabled || self.secret {
            return;
        }
        if std::mem::take(&mut self.all) {
            self.edit.set("");
        }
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
