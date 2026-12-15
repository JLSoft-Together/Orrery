use super::filter::rank;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::tokens::{Size, Space};
use gpui::{App, Context, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Commands,
    Sessions,
}

#[derive(Clone, Debug)]
pub struct PaletteItem {
    pub label: SharedString,
    pub icon: Icon,
    pub hint: Option<SharedString>,
    pub section: Section,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaletteEvent {
    Pick(usize),
    Dismiss,
}

pub struct PaletteView {
    items: Vec<PaletteItem>,
    query: String,
    visible: Vec<usize>,
    selected: usize,
    focus: FocusHandle,
}

impl EventEmitter<PaletteEvent> for PaletteView {}

impl Focusable for PaletteView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl PaletteView {
    pub fn new(items: Vec<PaletteItem>, cx: &mut Context<Self>) -> PaletteView {
        let visible = (0..items.len()).collect();
        PaletteView { items, query: String::new(), visible, selected: 0, focus: cx.focus_handle() }
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn visible(&self) -> &[usize] {
        &self.visible
    }

    pub fn set_query(&mut self, q: &str, cx: &mut Context<Self>) {
        self.query = q.to_owned();
        self.visible = rank(&self.query, &self.items, |i| i.label.as_ref());
        self.selected = 0;
        cx.notify();
    }

    pub fn confirm(&mut self, cx: &mut Context<Self>) {
        match self.visible.get(self.selected) {
            Some(&ix) => cx.emit(PaletteEvent::Pick(ix)),
            None => cx.emit(PaletteEvent::Dismiss),
        }
    }

    fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let n = self.visible.len() as isize;
        if n > 0 {
            self.selected = (self.selected as isize + delta).rem_euclid(n) as usize;
            cx.notify();
        }
    }

    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let ks = &ev.keystroke;
        match ks.key.as_str() {
            "escape" => cx.emit(PaletteEvent::Dismiss),
            "enter" => self.confirm(cx),
            "up" => self.step(-1, cx),
            "down" => self.step(1, cx),
            "backspace" => {
                let mut q = self.query.clone();
                q.pop();
                self.set_query(&q, cx);
            }
            _ if !ks.modifiers.control && !ks.modifiers.platform => {
                if let Some(ch) = ks.key_char.as_deref().filter(|c| !c.chars().any(char::is_control)) {
                    let q = format!("{}{ch}", self.query);
                    self.set_query(&q, cx);
                }
            }
            _ => return,
        }
        cx.stop_propagation();
    }
}

impl Render for PaletteView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus.is_focused(window);
        let mut list = div().id("palette-list").max_h(Size::PALETTE_LIST).overflow_y_scroll().flex().flex_col();
        let mut last: Option<Section> = None;
        for (pos, &ix) in self.visible.iter().enumerate() {
            let item = &self.items[ix];
            if last != Some(item.section) {
                let key = if item.section == Section::Commands { "palette.commands" } else { "palette.sessions" };
                list = list.child(kit::menu_section(t(cx, key), cx));
                last = Some(item.section);
            }
            let row = kit::menu_item(("palette-item", ix), pos == self.selected, cx)
                .child(kit::icon(item.icon, Tone::Secondary, cx))
                .child(kit::truncate(item.label.clone()))
                .when_some(item.hint.clone(), |r, h| r.child(kit::kbd(h, cx)))
                .on_click(cx.listener(move |_, _, _, cx| cx.emit(PaletteEvent::Pick(ix))));
            list = list.child(row);
        }
        if self.visible.is_empty() {
            list = list.child(kit::caption(t(cx, "palette.empty"), cx).p(Space::MD));
        }
        kit::popover(cx)
            .id("palette")
            .key_context("Palette")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(Size::PALETTE_W)
            .child(div().px(Space::MD).child(kit::text_field(&self.query, t(cx, "palette.placeholder"), focused, cx)))
            .child(kit::rule(cx).my(Space::XS))
            .child(list)
    }
}
