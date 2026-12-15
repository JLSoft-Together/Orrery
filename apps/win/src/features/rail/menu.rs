use super::view::{RailEvent, RailView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, TextInput, Tone};
use crate::vm::machines::LOCAL_ID;
use gpui::{AnyElement, AppContext, Context, Focusable, KeyDownEvent, Pixels, Point, SharedString, Window, div, prelude::*};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuFacts {
    pub local: bool,
    pub pinned: bool,
    pub ended: bool,
    pub open: bool,
    pub diff_files: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuItem {
    Open,
    Rename,
    Pin,
    Unpin,
    ViewChanges,
    ShowInOrbit,
    ClosePane,
    Remove,
}

impl MenuItem {
    pub fn key(self) -> &'static str {
        match self {
            MenuItem::Open => "rail.menu.open",
            MenuItem::Rename => "rail.menu.rename",
            MenuItem::Pin => "rail.menu.pin",
            MenuItem::Unpin => "rail.menu.unpin",
            MenuItem::ViewChanges => "rail.menu.viewChanges",
            MenuItem::ShowInOrbit => "rail.menu.orbit",
            MenuItem::ClosePane => "rail.menu.close",
            MenuItem::Remove => "rail.menu.remove",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            MenuItem::Open => Icon::Terminal,
            MenuItem::Rename => Icon::Edit,
            MenuItem::Pin | MenuItem::Unpin => Icon::Pin,
            MenuItem::ViewChanges => Icon::Diff,
            MenuItem::ShowInOrbit => Icon::Orbit,
            MenuItem::ClosePane => Icon::Close,
            MenuItem::Remove => Icon::Trash,
        }
    }
}

pub fn menu_items(f: &MenuFacts) -> Vec<MenuItem> {
    let mut v = vec![MenuItem::Open];
    if f.local {
        v.push(MenuItem::Rename);
    }
    v.push(if f.pinned { MenuItem::Unpin } else { MenuItem::Pin });
    if f.local && f.diff_files > 0 {
        v.push(MenuItem::ViewChanges);
    }
    v.push(MenuItem::ShowInOrbit);
    if f.open && !f.ended {
        v.push(MenuItem::ClosePane);
    }
    if f.ended && f.local {
        v.push(MenuItem::Remove);
    }
    v
}

impl RailView {
    pub fn facts(&self, id: &str, cx: &gpui::App) -> Option<MenuFacts> {
        let vm = self.vm.read(cx);
        let (m, s) = vm.state_of(id)?;
        let term = s.terminal(id)?;
        Some(MenuFacts {
            local: m.id == LOCAL_ID,
            pinned: vm.pinned.contains(id),
            ended: term.ended_at.is_some(),
            open: self.open.contains(id),
            diff_files: term.diff.map_or(0, |d| d.files),
        })
    }

    pub fn open_menu(&mut self, id: &str, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.menu = Some((id.to_owned(), at));
        cx.notify();
    }

    pub fn close_menu(&mut self, cx: &mut Context<Self>) {
        if self.menu.take().is_some() {
            cx.notify();
        }
    }

    pub fn pick(&mut self, id: &str, item: MenuItem, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        let id = id.to_owned();
        match item {
            MenuItem::Open => self.open(id, cx),
            MenuItem::Rename => self.start_rename(&id, window, cx),
            MenuItem::Pin | MenuItem::Unpin => {
                self.vm.update(cx, |m, cx| m.toggle_pin(&id, cx));
            }
            MenuItem::ViewChanges => cx.emit(RailEvent::ViewDiff(id)),
            MenuItem::ShowInOrbit => cx.emit(RailEvent::ShowInOrbit(id)),
            MenuItem::ClosePane | MenuItem::Remove => cx.emit(RailEvent::CloseSession(id)),
        }
        cx.notify();
    }

    pub fn start_rename(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(title) = self.vm.read(cx).state.terminal(id).map(crate::vm::tree::session_title) else { return };
        let input = cx.new(|cx| TextInput::new(t(cx, "rail.renameHint"), None, cx));
        input.update(cx, |i, cx| i.set_text(&title, cx));
        let h = input.focus_handle(cx);
        window.focus(&h, cx);
        self.renaming = Some((id.to_owned(), input));
        cx.notify();
    }

    pub fn commit_rename(&mut self, cx: &mut Context<Self>) {
        let Some((id, input)) = self.renaming.take() else { return };
        let text = input.read(cx).text().to_owned();
        self.vm.update(cx, |m, cx| m.rename(&id, &text, cx));
        cx.notify();
    }

    pub fn cancel_rename(&mut self, cx: &mut Context<Self>) {
        if self.renaming.take().is_some() {
            cx.notify();
        }
    }

    pub fn renaming(&self) -> Option<&str> {
        self.renaming.as_ref().map(|(id, _)| id.as_str())
    }

    pub(super) fn on_key(&mut self, ev: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        match ev.keystroke.key.as_str() {
            "enter" if self.renaming.is_some() => self.commit_rename(cx),
            "escape" if self.renaming.is_some() => self.cancel_rename(cx),
            "escape" if self.menu.is_some() => self.close_menu(cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    pub(super) fn menu_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (id, at) = self.menu.clone()?;
        let facts = self.facts(&id, cx)?;
        let title = self.vm.read(cx).state_of(&id).and_then(|(_, s)| s.terminal(&id)).map(crate::vm::tree::session_title).unwrap_or_default();
        let mut col = div().flex().flex_col().child(kit::menu_section(SharedString::from(title), cx));
        for (i, item) in menu_items(&facts).into_iter().enumerate() {
            let pick = id.clone();
            let label = match item {
                MenuItem::ViewChanges => t_args(cx, item.key(), &[("count", facts.diff_files.to_string())]),
                _ => t(cx, item.key()),
            };
            let tone = if matches!(item, MenuItem::ClosePane | MenuItem::Remove) { Tone::Status(crate::vm::status::Status::Error) } else { Tone::Secondary };
            col = col.child(
                kit::menu_item(("rail-menu", i), false, cx)
                    .child(kit::icon(item.icon(), tone, cx))
                    .child(kit::truncate(label))
                    .on_click(cx.listener(move |this, _, window, cx| this.pick(&pick, item, window, cx))),
            );
        }
        Some(kit::context_menu(at, col, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_depends_on_session_facts() {
        let f = MenuFacts { local: true, pinned: false, ended: false, open: true, diff_files: 3 };
        assert_eq!(menu_items(&f), [MenuItem::Open, MenuItem::Rename, MenuItem::Pin, MenuItem::ViewChanges, MenuItem::ShowInOrbit, MenuItem::ClosePane]);
        let peer = MenuFacts { local: false, pinned: true, ended: true, open: false, diff_files: 3 };
        assert_eq!(menu_items(&peer), [MenuItem::Open, MenuItem::Unpin, MenuItem::ShowInOrbit]);
        let ended = MenuFacts { local: true, pinned: false, ended: true, open: false, diff_files: 0 };
        assert!(menu_items(&ended).contains(&MenuItem::Remove));
    }
}
