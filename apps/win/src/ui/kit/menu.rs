use super::e2e::{e2e_id, e2e_part, mark};
use super::surface::{menu_item, menu_rule, menu_section, popover};
use super::text::{Tone, icon};
use crate::ui::icons::Icon;
use crate::ui::theme::theme;
use crate::ui::tokens::parts::Menu as Spec;
use crate::ui::tokens::{Size, Space};
use super::menu_model::{ItemKind, MenuEntry, MenuModel, MenuOutcome};
use gpui::{App, Context, Div, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Stateful, Window, div, prelude::*};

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

    fn row(&self, id: &SharedString, label: &SharedString, on: bool, lead: Option<Option<Icon>>, disabled: bool, cx: &App) -> Stateful<Div> {
        let name = e2e_part("menu", &self.name, id);
        menu_item(name.clone(), on, cx)
            .debug_selector(|| name.to_string())
            .children(mark(name, "menuitem").label(label.clone()).enabled(!disabled))
            .children(lead.map(|l| div().size(Size::ICON).flex_none().children(l.map(|l| icon(l, Tone::Primary, cx)))))
            .child(div().flex_auto().min_w_0().truncate().child(label.clone()))
            .when(disabled, |d| d.opacity(Spec::DISABLED).cursor_not_allowed())
    }

    fn column(&self, depth: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let name = e2e_part("menu", &self.name, &format!("level{depth}"));
        let mut col = popover(cx).debug_selector(|| name.to_string()).min_w(Spec::MIN_W).max_w(Size::PEEK_W);
        let active = self.model.active.get(depth).copied().flatten();
        let marks = self.model.level(depth).iter().any(|e| matches!(e, MenuEntry::Item { kind: ItemKind::Check(_) | ItemKind::Radio(_), .. }));
        for (i, e) in self.model.level(depth).iter().enumerate() {
            let on = active == Some(i);
            col = match e {
                MenuEntry::Separator => col.child(menu_rule(cx)),
                MenuEntry::Section(l) => col.child(menu_section(l.clone(), cx)),
                MenuEntry::Item { id, label, keys, disabled, kind } => {
                    let tick = matches!(kind, ItemKind::Check(true) | ItemKind::Radio(true)).then_some(Icon::Check);
                    let row = self.row(id, label, on, marks.then_some(tick), *disabled, cx);
                    let row = row.children(keys.clone().map(|k| div().flex_none().pl(Space::PAD).text_color(theme(cx).ink_muted).child(k)));
                    if *disabled {
                        col.child(row)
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
                MenuEntry::Sub { id, label, disabled, .. } => {
                    let row = self.row(id, label, on, marks.then_some(None), *disabled, cx).child(icon(Icon::ChevronRight, Tone::Tertiary, cx));
                    if *disabled {
                        col.child(row)
                    } else {
                        col.child(row.on_click(cx.listener(move |this, _, _, cx| {
                            this.model.path.truncate(depth);
                            this.model.active.truncate(depth + 1);
                            this.model.active[depth] = Some(i);
                            this.model.open_sub();
                            cx.notify();
                        })))
                    }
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
            .gap(Spec::GAP)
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
