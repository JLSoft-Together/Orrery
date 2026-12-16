use super::controls::kbd;
use super::e2e::{e2e_id, e2e_part, mark};
use super::surface::{menu_item, menu_section, popover};
use super::text::{Tone, icon};
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space, Type};
use super::menu_model::{ItemKind, MenuEntry, MenuModel, MenuOutcome};
use gpui::{App, Context, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuEvent {
    Activated(SharedString),
    Closed,
}

pub struct Menu {
    name: SharedString,
    model: MenuModel,
    focus: FocusHandle,
}

impl EventEmitter<MenuEvent> for Menu {}

impl Focusable for Menu {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Menu {
    pub fn new(name: impl Into<SharedString>, entries: Vec<MenuEntry>, cx: &mut Context<Self>) -> Menu {
        Menu { name: name.into(), model: MenuModel::new(entries), focus: cx.focus_handle() }
    }

    pub fn model(&self) -> &MenuModel {
        &self.model
    }

    fn apply(&mut self, out: MenuOutcome, cx: &mut Context<Self>) {
        match out {
            MenuOutcome::Activated(id) => cx.emit(MenuEvent::Activated(id)),
            MenuOutcome::Close => cx.emit(MenuEvent::Closed),
            MenuOutcome::None => {}
        }
        cx.notify();
    }

    fn column(&self, depth: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let th = theme(cx).clone();
        let mut col = popover(cx).w(Size::MENU_W).flex().flex_col();
        let active = self.model.active.get(depth).copied().flatten();
        for (i, e) in self.model.level(depth).iter().enumerate() {
            col = match e {
                MenuEntry::Separator => col.child(super::surface::rule(cx).my(Space::XS)),
                MenuEntry::Section(l) => col.child(menu_section(l.clone(), cx)),
                MenuEntry::Item { id, label, keys, disabled, kind } => {
                    let mut row = menu_item(e2e_part("menu", &self.name, id), active == Some(i), cx).flex().items_center().gap(Space::MD).px(Space::MD).text_size(Type::SM).children(mark(e2e_part("menu", &self.name, id), "menuitem").label(label.clone()).enabled(!*disabled));
                    let lead = match kind {
                        ItemKind::Check(true) | ItemKind::Radio(true) => Some(Icon::Check),
                        _ => None,
                    };
                    row = row.child(div().size(Size::ICON).flex_none().children(lead.map(|l| icon(l, Tone::Primary, cx))));
                    row = row.child(div().flex_1().min_w_0().truncate().text_color(if *disabled { th.ink_faint } else { th.ink }).child(label.clone()));
                    if let Some(k) = keys {
                        row = row.child(kbd(k.clone(), cx));
                    }
                    if *disabled {
                        col.child(row.cursor_not_allowed())
                    } else {
                        col.child(row.on_click(cx.listener(move |this, _, _, cx| {
                            this.model.path.truncate(depth);
                            this.model.active.truncate(depth + 1);
                            this.model.active[depth] = Some(i);
                            let out = this.model.activate();
                            this.apply(out, cx);
                        })))
                    }
                }
                MenuEntry::Sub { id, label, .. } => {
                    let row = menu_item(e2e_part("menu", &self.name, id), active == Some(i), cx)
                        .flex()
                        .items_center()
                        .gap(Space::MD)
                        .px(Space::MD)
                        .text_size(Type::SM)
                        .children(mark(e2e_part("menu", &self.name, id), "menuitem").label(label.clone()))
                        .child(div().size(Size::ICON).flex_none())
                        .child(div().flex_1().min_w_0().truncate().text_color(th.ink).child(label.clone()))
                        .child(icon(Icon::ChevronRight, Tone::Tertiary, cx));
                    col.child(row.on_click(cx.listener(move |this, _, _, cx| {
                        this.model.path.truncate(depth);
                        this.model.active.truncate(depth + 1);
                        this.model.active[depth] = Some(i);
                        this.model.open_sub();
                        cx.notify();
                    })))
                }
            };
        }
        col
    }
}

impl Render for Menu {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut row = div()
            .id(e2e_id("menu", &self.name))
            .track_focus(&self.focus)
            .flex()
            .items_start()
            .gap(Space::XXS)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                let ch = ev.keystroke.key_char.as_deref().and_then(|s| s.chars().next()).filter(|c| !c.is_control());
                let out = this.model.key(&ev.keystroke.key, ch);
                cx.stop_propagation();
                this.apply(out, cx);
            }));
        for d in 0..=self.model.depth() {
            row = row.child(self.column(d, cx));
        }
        row
    }
}
