use super::menu::{BulkItem, MenuFacts, MenuItem, bulk_gate, menu_groups, menu_items};
use super::shape::{Gate, RailAgent, RegroupOp};
use super::view::{RailEvent, RailView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::{Icon, sized};
use crate::ui::kit::{self, TextInput};
use crate::ui::theme::theme;
use crate::ui::tokens::parts::Menu;
use crate::vm::machines::{LOCAL_ID, SessionRef};
use crate::vm::marks::{SNOOZE_LONG_MIN, SNOOZE_SHORT_MIN};
use gpui::{AnyElement, App, AppContext, Context, Div, Focusable, Pixels, Point, SharedString, Stateful, Window, prelude::*};

const DISABLED_OPACITY: f32 = 0.5;

pub(super) fn menu_row(id: (&'static str, usize), icon: Icon, label: SharedString, danger: bool, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let (row, ink) = if danger { (kit::menu_item_danger(id, false, cx), th.extra.menu_danger) } else { (kit::menu_item(id, false, cx), th.ink_muted) };
    row.child(sized(icon, ink, Menu::ICON)).child(kit::truncate(label))
}

impl RailView {
    fn target_ref(&self, id: &str) -> SessionRef {
        self.menu_ref.clone().filter(|r| r.id == id).unwrap_or_else(|| self.ref_of(id))
    }

    pub fn facts(&self, id: &str, cx: &gpui::App) -> Option<MenuFacts> {
        self.facts_of(&self.target_ref(id), cx)
    }

    pub fn facts_of(&self, r: &SessionRef, cx: &gpui::App) -> Option<MenuFacts> {
        let vm = self.vm.read(cx);
        let term = vm.state_for(r)?.terminal(&r.id)?;
        let local = r.machine == LOCAL_ID;
        Some(MenuFacts {
            local,
            pinned: vm.is_pinned_of(r),
            ended: term.ended_at.is_some(),
            open: self.open.contains(&r.id),
            diff_files: term.diff.map_or(0, |d| d.files),
            needs: crate::vm::tree::session_status(term).needs_owner(),
            snoozed: local && vm.is_snoozed(&r.id),
            has_cwd: term.cwd.as_deref().is_some_and(|c| !c.is_empty()),
            external: local && self.external.contains(&r.id),
            orbit: self.orbit_menu,
        })
    }

    pub fn open_menu(&mut self, id: &str, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.menu_ref = None;
        self.menu = Some((id.to_owned(), at));
        self.peek = None;
        cx.notify();
    }

    pub fn open_menu_ref(&mut self, r: SessionRef, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.open_menu(&r.id.clone(), at, cx);
        self.menu_ref = Some(r);
    }

    pub fn menu_row(&self) -> Option<&str> {
        self.menu.as_ref().map(|(id, _)| id.as_str())
    }

    pub fn close_menu(&mut self, cx: &mut Context<Self>) {
        self.menu_ref = None;
        let had = self.menu.take().is_some() | self.pmenu.take().is_some() | self.peek.take().is_some();
        if had {
            cx.notify();
        }
    }

    pub fn pick(&mut self, id: &str, item: MenuItem, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        let target = self.target_ref(id);
        self.menu_ref = None;
        window.focus(&self.focus, cx);
        let id = id.to_owned();
        match item {
            MenuItem::Open => self.open(id, cx),
            MenuItem::OpenInOrrery => cx.emit(RailEvent::Adopt(id)),
            MenuItem::Rename => self.start_edit(&id, false, window, cx),
            MenuItem::Note => self.start_edit(&id, true, window, cx),
            MenuItem::Pin | MenuItem::Unpin => {
                self.vm.update(cx, |m, cx| m.toggle_pin_of(&target, cx));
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
            MenuItem::TurnReview => cx.emit(RailEvent::Agent(RailAgent::TurnReview, id)),
            MenuItem::Compact => cx.emit(RailEvent::Agent(RailAgent::Compact, id)),
            MenuItem::CtxSources => cx.emit(RailEvent::Agent(RailAgent::CtxSources, id)),
            MenuItem::CopyCwd | MenuItem::Reveal => {
                let cwd = self.vm.read(cx).state_for(&target).and_then(|s| s.terminal(&id)).and_then(|t| t.cwd.clone());
                if let Some(cwd) = cwd {
                    if item == MenuItem::CopyCwd {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(cwd));
                    } else {
                        cx.reveal_path(std::path::Path::new(&cwd));
                    }
                }
            }
            MenuItem::SplitRight => cx.emit(RailEvent::Regroup(RegroupOp::SplitBeside(id))),
            MenuItem::SplitDown => cx.emit(RailEvent::Regroup(RegroupOp::SplitBelow(id))),
            MenuItem::MoveTo(g) => cx.emit(RailEvent::Regroup(RegroupOp::MoveTo { id, group: usize::from(g) })),
            MenuItem::MoveOut => cx.emit(RailEvent::Regroup(RegroupOp::Detach(id))),
            MenuItem::CloseOthers => {
                let others = self.shape.peers(&id);
                if !others.is_empty() {
                    cx.emit(RailEvent::CloseMany(others));
                }
            }
            MenuItem::ShowInOrbit => cx.emit(RailEvent::ShowInOrbit(id)),
            MenuItem::ClosePane | MenuItem::Remove => cx.emit(RailEvent::CloseSession(id)),
            MenuItem::MoveToNone | MenuItem::Fork | MenuItem::Telegram => {}
        }
        cx.notify();
    }

    pub fn start_rename(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.start_edit(id, false, window, cx);
    }

    fn start_edit(&mut self, id: &str, note: bool, window: &mut Window, cx: &mut Context<Self>) {
        if crate::vm::share::is_on(cx) {
            return;
        }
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

    fn title_of(&self, id: &str, cx: &gpui::App) -> String {
        let r = self.target_ref(id);
        self.vm.read(cx).state_for(&r).and_then(|s| s.terminal(id)).map(crate::vm::tree::session_title).unwrap_or_default()
    }

    fn bulk_layer(&self, at: Point<Pixels>, cx: &mut Context<Self>) -> AnyElement {
        let n = self.multi.len().to_string();
        let ids = self.multi.clone();
        let all_local = ids.iter().all(|id| self.facts(id, cx).is_some_and(|f| f.local));
        let mut col = self.menu_column(t_args(cx, "rail.bulk.title", &[("count", n)]), cx);
        for (i, item) in BulkItem::ALL.into_iter().enumerate() {
            let row = menu_row(("rail-bulk", i), item.icon(), t(cx, item.key()), item == BulkItem::Close, cx);
            col = col.child(match bulk_gate(item, all_local, &ids, &self.shape) {
                Gate::On => row.on_click(cx.listener(move |this, _, _, cx| this.bulk(item, cx))),
                Gate::Off(why) => row.opacity(DISABLED_OPACITY).child(kit::caption(t(cx, why), cx)),
            });
        }
        kit::context_menu(at, col, cx)
    }

    pub(super) fn menu_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (id, at) = self.menu.clone()?;
        if self.multi.len() >= 2 && self.multi.contains(&id) {
            return Some(self.bulk_layer(at, cx));
        }
        let facts = self.facts(&id, cx)?;
        let title = self.title_of(&id, cx);
        let mut col = self.menu_column(SharedString::from(crate::vm::share::name(cx, &title)), cx);
        let shared = crate::vm::share::is_on(cx);
        let mut entries = menu_items(&facts, &self.shape, &id);
        entries.retain(|e| !(shared && matches!(e.item, MenuItem::Rename | MenuItem::Note)));
        let mut i = 0;
        for (n, group) in menu_groups(&entries).into_iter().enumerate() {
            if n > 0 {
                col = col.child(kit::menu_rule(cx));
            }
            for item in group {
                let label = match item {
                    MenuItem::ViewChanges => t_args(cx, item.key(), &[("count", facts.diff_files.to_string())]),
                    MenuItem::MoveTo(g) => {
                        let g = usize::from(g);
                        let name = self.shape.group_label(g).map(|sid| crate::vm::share::name(cx, &self.title_of(sid, cx))).unwrap_or_default();
                        t_args(cx, item.key(), &[("n", (g + 1).to_string()), ("title", name)])
                    }
                    _ => t(cx, item.key()),
                };
                let pick = id.clone();
                let row = menu_row(("rail-menu", i), item.icon(), label, item.danger(), cx);
                col = col.child(row.on_click(cx.listener(move |this, _, window, cx| this.pick(&pick, item, window, cx))));
                i += 1;
            }
        }
        Some(kit::context_menu(at, col, cx))
    }
}
