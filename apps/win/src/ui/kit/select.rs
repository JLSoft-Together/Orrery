use super::e2e::{e2e_id, e2e_part, mark};
use super::form::{FieldSize, field_look};
use super::surface::popover;
use super::text::{Tone, icon};
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::shape::{self, Corner};
use crate::ui::tokens::parts::Field;
use crate::ui::tokens::{Size, Space, Type};
use core_vm::focus::wrap_index;
use gpui::{App, Context, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Window, deferred, div, prelude::*};

pub const TYPEAHEAD_RESET_MS: u64 = 700;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectOption {
    pub value: SharedString,
    pub label: SharedString,
    pub disabled: bool,
}

impl SelectOption {
    pub fn new(value: &str, label: impl Into<SharedString>) -> SelectOption {
        SelectOption { value: SharedString::from(value.to_owned()), label: label.into(), disabled: false }
    }

    pub fn disabled(mut self) -> SelectOption {
        self.disabled = true;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectModel {
    pub options: Vec<SelectOption>,
    pub selected: Option<usize>,
    pub open: bool,
    pub active: Option<usize>,
    pub filter: String,
    pub searchable: bool,
    typeahead: String,
    typeahead_at: u64,
}

impl SelectModel {
    pub fn new(options: Vec<SelectOption>, selected: Option<usize>, searchable: bool) -> SelectModel {
        SelectModel { options, selected, open: false, active: None, filter: String::new(), searchable, typeahead: String::new(), typeahead_at: 0 }
    }

    pub fn visible(&self) -> Vec<usize> {
        let f = self.filter.to_lowercase();
        (0..self.options.len()).filter(|&i| f.is_empty() || self.options[i].label.to_lowercase().contains(&f)).collect()
    }

    pub fn no_results(&self) -> bool {
        self.open && self.visible().is_empty()
    }

    fn enabled(&self) -> Vec<usize> {
        self.visible().into_iter().filter(|&i| !self.options[i].disabled).collect()
    }

    pub fn open(&mut self) {
        self.open = true;
        self.filter.clear();
        let en = self.enabled();
        self.active = self.selected.filter(|s| en.contains(s)).or_else(|| en.first().copied());
    }

    pub fn close(&mut self) {
        self.open = false;
        self.filter.clear();
        self.typeahead.clear();
    }

    pub fn move_active(&mut self, step: i64) -> bool {
        let en = self.enabled();
        let pos = self.active.and_then(|a| en.iter().position(|&i| i == a)).map_or(-1, |p| p as i64);
        let next = wrap_index(pos, step, en.len() as i64);
        let Some(&at) = usize::try_from(next).ok().and_then(|n| en.get(n)) else { return false };
        let changed = self.active != Some(at);
        self.active = Some(at);
        changed
    }

    pub fn edge(&mut self, last: bool) {
        let en = self.enabled();
        self.active = if last { en.last().copied() } else { en.first().copied() };
    }

    pub fn type_char(&mut self, c: char, now_ms: u64) {
        if self.searchable {
            self.filter.push(c);
            self.active = self.enabled().first().copied();
            return;
        }
        if now_ms.saturating_sub(self.typeahead_at) > TYPEAHEAD_RESET_MS {
            self.typeahead.clear();
        }
        self.typeahead_at = now_ms;
        let fresh = self.typeahead.is_empty();
        self.typeahead.extend(c.to_lowercase());
        let en = self.enabled();
        let from = self.active.and_then(|a| en.iter().position(|&i| i == a)).map_or(0, |p| if fresh { p + 1 } else { p });
        let hit = (0..en.len()).map(|k| en[(from + k) % en.len().max(1)]).find(|&i| self.options[i].label.to_lowercase().starts_with(&self.typeahead));
        if let Some(i) = hit {
            self.active = Some(i);
            if !self.open {
                self.selected = Some(i);
            }
        }
    }

    pub fn backspace(&mut self) {
        self.filter.pop();
        self.active = self.enabled().first().copied();
    }

    pub fn commit(&mut self) -> Option<usize> {
        let at = self.active.filter(|&i| !self.options[i].disabled && self.visible().contains(&i))?;
        self.selected = Some(at);
        self.close();
        Some(at)
    }

    pub fn selected_label(&self) -> Option<&SharedString> {
        self.selected.and_then(|i| self.options.get(i)).map(|o| &o.label)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SelectEvent {
    Changed(SharedString),
}

pub struct Select {
    size: FieldSize,
    name: SharedString,
    placeholder: SharedString,
    model: SelectModel,
    focus: FocusHandle,
    clock: u64,
}

impl EventEmitter<SelectEvent> for Select {}

impl Focusable for Select {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Select {
    pub fn new(name: impl Into<SharedString>, placeholder: impl Into<SharedString>, model: SelectModel, cx: &mut Context<Self>) -> Select {
        Select { size: FieldSize::Lg, name: name.into(), placeholder: placeholder.into(), model, focus: cx.focus_handle(), clock: 0 }
    }

    pub fn sized(mut self, size: FieldSize) -> Select {
        self.size = size;
        self
    }

    pub fn model(&self) -> &SelectModel {
        &self.model
    }

    pub fn value(&self) -> Option<SharedString> {
        self.model.selected.map(|i| self.model.options[i].value.clone())
    }

    pub fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if open { self.model.open() } else { self.model.close() }
        cx.notify();
    }

    fn commit(&mut self, cx: &mut Context<Self>) {
        if let Some(i) = self.model.commit() {
            cx.emit(SelectEvent::Changed(self.model.options[i].value.clone()));
        }
        cx.notify();
    }

    pub fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let ks = &ev.keystroke;
        let key = ks.key.as_str();
        self.clock += 1000;
        if !self.model.open {
            if matches!(key, "enter" | "space" | "down" | "up") {
                self.model.open();
            } else if let Some(c) = printable(ev) {
                self.model.type_char(c, self.clock);
                if let Some(i) = self.model.selected {
                    cx.emit(SelectEvent::Changed(self.model.options[i].value.clone()));
                }
            } else {
                return;
            }
            cx.stop_propagation();
            cx.notify();
            return;
        }
        match key {
            "escape" => self.model.close(),
            "tab" => self.model.close(),
            "down" => {
                self.model.move_active(1);
            }
            "up" => {
                self.model.move_active(-1);
            }
            "home" => self.model.edge(false),
            "end" => self.model.edge(true),
            "enter" => self.commit(cx),
            "space" if !self.model.searchable => self.commit(cx),
            "backspace" if self.model.searchable => self.model.backspace(),
            _ => match printable(ev) {
                Some(c) => self.model.type_char(c, self.clock),
                None => return,
            },
        }
        cx.stop_propagation();
        cx.notify();
    }
}

fn printable(ev: &KeyDownEvent) -> Option<char> {
    let m = ev.keystroke.modifiers;
    if m.control || m.platform || m.alt {
        return None;
    }
    let s = ev.keystroke.key_char.as_deref()?;
    let mut it = s.chars();
    let c = it.next()?;
    (it.next().is_none() && !c.is_control()).then_some(c)
}

impl Render for Select {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let th = theme(cx).clone();
        let focused = self.focus.is_focused(window);
        let label = self.model.selected_label().cloned();
        let node = mark(e2e_id("select", &self.name), "button").value(label.clone().unwrap_or_default()).focused(focused);
        let (id, size) = (e2e_id("select", &self.name), self.size);
        let trigger = div()
            .id(id.clone())
            .debug_selector(|| id.to_string())
            .track_focus(&self.focus)
            .flex()
            .items_center()
            .justify_between()
            .gap(Space::MD)
            .h(size.height())
            .px(size.pad_x())
            .text_size(size.text())
            .line_height(size.line())
            .cursor_pointer()
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_click(cx.listener(|this, _, window, cx| {
                window.focus(&this.focus, cx);
                let open = !this.model.open;
                this.set_open(open, cx);
            }))
            .child(div().flex_1().min_w_0().truncate().text_color(if label.is_some() { th.ink } else { th.ink_faint }).child(label.unwrap_or_else(|| self.placeholder.clone())))
            .child(icon(if self.model.open { Icon::ChevronUp } else { Icon::ChevronDown }, Tone::Tertiary, cx))
            .children(node);
        let trigger = field_look(trigger, focused, false, cx);
        let mut root = div().relative().w_full().child(trigger);
        if self.model.open {
            let mut list = popover(cx).id(e2e_part("select", &self.name, "list")).p(Space::XS).rounded(shape::radius(Corner::Control, cx)).absolute().top(size.height() + Space::XS).left_0().w_full().max_h(Size::LOG_MAX).overflow_y_scroll().on_mouse_down_out(cx.listener(|this, _, _, cx| this.set_open(false, cx)));
            if !self.model.filter.is_empty() {
                list = list.child(div().px(Space::MD).py(Space::XS).text_size(Type::SM).text_color(th.ink_muted).child(SharedString::from(self.model.filter.clone())));
            }
            for i in self.model.visible() {
                let o = self.model.options[i].clone();
                let mut row = div()
                    .id(e2e_part("select", &self.name, &o.value))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(Space::MD)
                    .flex_none()
                    .px(Space::MD)
                    .py(Field::SELECT_ROW_PAD_Y)
                    .rounded(shape::radius(Corner::Tag, cx))
                    .text_size(Field::SELECT_ROW_TEXT)
                    .line_height(Type::MD_LINE)
                    .debug_selector(|| e2e_part("select", &self.name, &o.value).to_string())
                    .child(div().min_w_0().truncate().child(o.label.clone()))
                    .children(mark(e2e_part("select", &self.name, &o.value), "menuitem").label(o.label.clone()).enabled(!o.disabled));
                if self.model.selected == Some(i) {
                    row = row.child(icon(Icon::Check, Tone::Primary, cx));
                }
                row = if o.disabled {
                    row.text_color(th.ink_faint).cursor_not_allowed()
                } else {
                    let hover = th.extra.menu_hover;
                    let row = row.text_color(th.ink).cursor_pointer().hover(move |s| s.bg(hover)).on_click(cx.listener(move |this, _, _, cx| {
                        this.model.active = Some(i);
                        this.commit(cx);
                    }));
                    if self.model.active == Some(i) { row.bg(hover) } else { row }
                };
                list = list.child(row);
            }
            root = root.child(deferred(list).with_priority(1));
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(searchable: bool) -> SelectModel {
        let o = vec![SelectOption::new("a", "Alpha"), SelectOption::new("b", "Beta").disabled(), SelectOption::new("c", "Charlie"), SelectOption::new("d", "Bravo")];
        SelectModel::new(o, None, searchable)
    }

    #[test]
    fn arrows_skip_disabled_and_wrap() {
        let mut m = model(false);
        m.open();
        assert_eq!(m.active, Some(0));
        m.move_active(1);
        assert_eq!(m.active, Some(2));
        m.move_active(1);
        m.move_active(1);
        assert_eq!(m.active, Some(0));
        m.move_active(-1);
        assert_eq!(m.active, Some(3));
        m.edge(false);
        assert_eq!(m.active, Some(0));
    }

    #[test]
    fn commit_selects_and_closes() {
        let mut m = model(false);
        m.open();
        m.move_active(1);
        assert_eq!(m.commit(), Some(2));
        assert!(!m.open);
        assert_eq!(m.selected_label().map(|l| l.as_ref()), Some("Charlie"));
        m.open();
        assert_eq!(m.active, Some(2));
    }

    #[test]
    fn typeahead_jumps_and_resets_after_pause() {
        let mut m = model(false);
        m.open();
        m.type_char('b', 0);
        assert_eq!(m.active, Some(3));
        m.type_char('c', 5000);
        assert_eq!(m.active, Some(2));
    }

    #[test]
    fn combobox_filters_and_reports_no_results() {
        let mut m = model(true);
        m.open();
        m.type_char('r', 0);
        m.type_char('a', 1);
        assert_eq!(m.visible(), vec![3]);
        assert_eq!(m.active, Some(3));
        m.type_char('z', 2);
        assert!(m.no_results());
        assert_eq!(m.commit(), None);
        m.backspace();
        assert!(!m.no_results());
    }

    #[test]
    fn closed_typeahead_changes_selection() {
        let mut m = model(false);
        m.type_char('c', 0);
        assert_eq!(m.selected, Some(2));
    }
}
