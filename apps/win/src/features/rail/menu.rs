use super::view::{RailEvent, RailView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, TextInput, Tone};
use crate::vm::machines::LOCAL_ID;
use crate::vm::marks::{SNOOZE_LONG_MIN, SNOOZE_SHORT_MIN};
use crate::vm::status::Status;
use gpui::{AnyElement, AppContext, Context, Focusable, Pixels, Point, SharedString, Window, div, prelude::*};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuFacts {
    pub local: bool,
    pub pinned: bool,
    pub ended: bool,
    pub open: bool,
    pub diff_files: u32,
    pub needs: bool,
    pub snoozed: bool,
    pub has_cwd: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuItem {
    Open,
    Rename,
    Note,
    Pin,
    Unpin,
    Snooze15,
    Snooze60,
    Unsnooze,
    ViewChanges,
    CopyCwd,
    Reveal,
    ShowInOrbit,
    ClosePane,
    Remove,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulkItem {
    Pin,
    Unpin,
    Close,
    Clear,
}

impl MenuItem {
    pub fn key(self) -> &'static str {
        match self {
            MenuItem::Open => "rail.menu.open",
            MenuItem::Rename => "rail.menu.rename",
            MenuItem::Note => "rail.menu.note",
            MenuItem::Pin => "rail.menu.pin",
            MenuItem::Unpin => "rail.menu.unpin",
            MenuItem::Snooze15 => "rail.menu.snooze15",
            MenuItem::Snooze60 => "rail.menu.snooze60",
            MenuItem::Unsnooze => "rail.menu.unsnooze",
            MenuItem::ViewChanges => "rail.menu.viewChanges",
            MenuItem::CopyCwd => "rail.menu.copyCwd",
            MenuItem::Reveal => "rail.menu.reveal",
            MenuItem::ShowInOrbit => "rail.menu.orbit",
            MenuItem::ClosePane => "rail.menu.close",
            MenuItem::Remove => "rail.menu.remove",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            MenuItem::Open => Icon::Terminal,
            MenuItem::Rename => Icon::Edit,
            MenuItem::Note => Icon::Comment,
            MenuItem::Pin | MenuItem::Unpin => Icon::Pin,
            MenuItem::Snooze15 | MenuItem::Snooze60 | MenuItem::Unsnooze => Icon::Snooze,
            MenuItem::ViewChanges => Icon::Diff,
            MenuItem::CopyCwd => Icon::Copy,
            MenuItem::Reveal => Icon::Folder,
            MenuItem::ShowInOrbit => Icon::Orbit,
            MenuItem::ClosePane => Icon::Close,
            MenuItem::Remove => Icon::Trash,
        }
    }
}

impl BulkItem {
    pub const ALL: [BulkItem; 4] = [BulkItem::Pin, BulkItem::Unpin, BulkItem::Close, BulkItem::Clear];

    pub fn key(self) -> &'static str {
        match self {
            BulkItem::Pin => "rail.bulk.pin",
            BulkItem::Unpin => "rail.bulk.unpin",
            BulkItem::Close => "rail.bulk.close",
            BulkItem::Clear => "rail.bulk.clear",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            BulkItem::Pin | BulkItem::Unpin => Icon::Pin,
            BulkItem::Close => Icon::Close,
            BulkItem::Clear => Icon::Minus,
        }
    }
}

pub fn menu_items(f: &MenuFacts) -> Vec<MenuItem> {
    let mut v = vec![MenuItem::Open];
    if f.local {
        v.push(MenuItem::Rename);
    }
    v.push(MenuItem::Note);
    v.push(if f.pinned { MenuItem::Unpin } else { MenuItem::Pin });
    if f.local && f.snoozed {
        v.push(MenuItem::Unsnooze);
    } else if f.local && f.needs {
        v.extend([MenuItem::Snooze15, MenuItem::Snooze60]);
    }
    if f.local && f.diff_files > 0 {
        v.push(MenuItem::ViewChanges);
    }
    if f.has_cwd {
        v.push(MenuItem::CopyCwd);
        if f.local {
            v.push(MenuItem::Reveal);
        }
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
            pinned: vm.is_pinned_of(&self.ref_of(id)),
            ended: term.ended_at.is_some(),
            open: self.open.contains(id),
            diff_files: term.diff.map_or(0, |d| d.files),
            needs: crate::vm::tree::session_status(term).needs_owner(),
            snoozed: vm.is_snoozed(id),
            has_cwd: term.cwd.as_deref().is_some_and(|c| !c.is_empty()),
        })
    }

    pub fn open_menu(&mut self, id: &str, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.menu = Some((id.to_owned(), at));
        self.peek = None;
        cx.notify();
    }

    pub fn menu_row(&self) -> Option<&str> {
        self.menu.as_ref().map(|(id, _)| id.as_str())
    }

    pub fn close_menu(&mut self, cx: &mut Context<Self>) {
        let had = self.menu.take().is_some() | self.pmenu.take().is_some() | self.peek.take().is_some();
        if had {
            cx.notify();
        }
    }

    pub fn pick(&mut self, id: &str, item: MenuItem, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        window.focus(&self.focus, cx);
        let id = id.to_owned();
        match item {
            MenuItem::Open => self.open(id, cx),
            MenuItem::Rename => self.start_edit(&id, false, window, cx),
            MenuItem::Note => self.start_edit(&id, true, window, cx),
            MenuItem::Pin | MenuItem::Unpin => {
                let r = self.ref_of(&id);
                self.vm.update(cx, |m, cx| m.toggle_pin_of(&r, cx));
            }
            MenuItem::Snooze15 | MenuItem::Snooze60 | MenuItem::Unsnooze => {
                let min = match item {
                    MenuItem::Snooze15 => Some(SNOOZE_SHORT_MIN),
                    MenuItem::Snooze60 => Some(SNOOZE_LONG_MIN),
                    _ => None,
                };
                self.vm.update(cx, |m, cx| m.snooze(&id, min, cx));
            }
            MenuItem::ViewChanges => cx.emit(RailEvent::ViewDiff(id)),
            MenuItem::CopyCwd | MenuItem::Reveal => {
                let cwd = self.vm.read(cx).state.terminal(&id).and_then(|t| t.cwd.clone());
                if let Some(cwd) = cwd {
                    if item == MenuItem::CopyCwd {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(cwd));
                    } else {
                        cx.reveal_path(std::path::Path::new(&cwd));
                    }
                }
            }
            MenuItem::ShowInOrbit => cx.emit(RailEvent::ShowInOrbit(id)),
            MenuItem::ClosePane | MenuItem::Remove => cx.emit(RailEvent::CloseSession(id)),
        }
        cx.notify();
    }

    pub fn start_rename(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.start_edit(id, false, window, cx);
    }

    fn start_edit(&mut self, id: &str, note: bool, window: &mut Window, cx: &mut Context<Self>) {
        let vm = self.vm.read(cx);
        let text = if note {
            vm.note_of(id).unwrap_or_default().to_owned()
        } else {
            let Some(title) = vm.state.terminal(id).map(crate::vm::tree::session_title) else { return };
            title
        };
        let hint = t(cx, if note { "rail.noteHint" } else { "rail.renameHint" });
        let input = cx.new(|cx| TextInput::new(hint, None, cx));
        input.update(cx, |i, cx| i.set_text(&text, cx));
        let h = input.focus_handle(cx);
        window.focus(&h, cx);
        self.renaming = Some((id.to_owned(), input));
        self.noting = note;
        cx.notify();
    }

    pub fn commit_rename(&mut self, cx: &mut Context<Self>) {
        let Some((id, input)) = self.renaming.take() else { return };
        let text = input.read(cx).text().to_owned();
        if self.noting {
            self.vm.update(cx, |m, cx| m.set_note(&id, &text, cx));
        } else {
            self.vm.update(cx, |m, cx| m.rename(&id, &text, cx));
        }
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

    fn bulk_layer(&self, at: Point<Pixels>, cx: &mut Context<Self>) -> AnyElement {
        let n = self.multi.len().to_string();
        let mut col = div().flex().flex_col().child(kit::menu_section(t_args(cx, "rail.bulk.title", &[("count", n)]), cx));
        for (i, item) in BulkItem::ALL.into_iter().enumerate() {
            let tone = if item == BulkItem::Close { Tone::Status(Status::Error) } else { Tone::Secondary };
            col = col.child(
                kit::menu_item(("rail-bulk", i), false, cx)
                    .child(kit::icon(item.icon(), tone, cx))
                    .child(kit::truncate(t(cx, item.key())))
                    .on_click(cx.listener(move |this, _, _, cx| this.bulk(item, cx))),
            );
        }
        kit::context_menu(at, col, cx)
    }

    pub(super) fn menu_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (id, at) = self.menu.clone()?;
        if self.multi.len() >= 2 && self.multi.contains(&id) {
            return Some(self.bulk_layer(at, cx));
        }
        let facts = self.facts(&id, cx)?;
        let title = self.vm.read(cx).state_of(&id).and_then(|(_, s)| s.terminal(&id)).map(crate::vm::tree::session_title).unwrap_or_default();
        let mut col = div().flex().flex_col().child(kit::menu_section(SharedString::from(title), cx));
        for (i, item) in menu_items(&facts).into_iter().enumerate() {
            let pick = id.clone();
            let label = match item {
                MenuItem::ViewChanges => t_args(cx, item.key(), &[("count", facts.diff_files.to_string())]),
                _ => t(cx, item.key()),
            };
            let tone = if matches!(item, MenuItem::ClosePane | MenuItem::Remove) { Tone::Status(Status::Error) } else { Tone::Secondary };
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

    fn facts(local: bool, pinned: bool, ended: bool, open: bool, diff_files: u32) -> MenuFacts {
        MenuFacts { local, pinned, ended, open, diff_files, needs: false, snoozed: false, has_cwd: false }
    }

    #[test]
    fn menu_depends_on_session_facts() {
        let f = facts(true, false, false, true, 3);
        assert_eq!(menu_items(&f), [MenuItem::Open, MenuItem::Rename, MenuItem::Note, MenuItem::Pin, MenuItem::ViewChanges, MenuItem::ShowInOrbit, MenuItem::ClosePane]);
        let peer = facts(false, true, true, false, 3);
        assert_eq!(menu_items(&peer), [MenuItem::Open, MenuItem::Note, MenuItem::Unpin, MenuItem::ShowInOrbit]);
        assert!(menu_items(&facts(true, false, true, false, 0)).contains(&MenuItem::Remove));
        let needs = MenuFacts { needs: true, ..facts(true, false, false, false, 0) };
        assert!(menu_items(&needs).contains(&MenuItem::Snooze15) && menu_items(&needs).contains(&MenuItem::Snooze60));
        let snoozed = MenuFacts { snoozed: true, ..needs };
        assert!(menu_items(&snoozed).contains(&MenuItem::Unsnooze) && !menu_items(&snoozed).contains(&MenuItem::Snooze15));
        let cwd = MenuFacts { has_cwd: true, ..facts(true, false, false, false, 0) };
        assert!(menu_items(&cwd).contains(&MenuItem::CopyCwd) && menu_items(&cwd).contains(&MenuItem::Reveal));
        let peer_cwd = MenuFacts { has_cwd: true, ..facts(false, false, false, false, 0) };
        assert!(menu_items(&peer_cwd).contains(&MenuItem::CopyCwd) && !menu_items(&peer_cwd).contains(&MenuItem::Reveal));
    }
}
