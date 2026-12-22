use super::view::OrbitView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, TextInput, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::marks::NOTE_MAX;
use crate::vm::status::Status;
use gpui::{AnyElement, Context, Entity, Focusable, IntoElement, Pixels, Point, SharedString, Window, div, point, prelude::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditKind {
    Rename,
    Note,
}

pub struct Edit {
    pub target: crate::vm::machines::SessionRef,
    pub kind: EditKind,
    pub input: Entity<TextInput>,
    pub at: Point<Pixels>,
    pub focused: bool,
}

pub fn note_len(text: &str) -> usize {
    text.chars().count()
}

impl OrbitView {
    pub(super) fn edit_composing(&self, cx: &gpui::App) -> bool {
        self.ui.edit.as_ref().is_some_and(|e| e.input.read(cx).is_composing())
    }

    pub fn editing(&self) -> Option<(&crate::vm::machines::SessionRef, EditKind)> {
        self.ui.edit.as_ref().map(|e| (&e.target, e.kind))
    }

    pub fn edit_input(&self) -> Option<Entity<TextInput>> {
        self.ui.edit.as_ref().map(|e| e.input.clone())
    }

    pub(super) fn rename_input_for(&self, r: &crate::vm::machines::SessionRef) -> Option<Entity<TextInput>> {
        self.ui.edit.as_ref().filter(|e| e.kind == EditKind::Rename && &e.target == r).map(|e| e.input.clone())
    }

    fn begin_edit(&mut self, r: crate::vm::machines::SessionRef, kind: EditKind, text: String, hint: &str, cx: &mut Context<Self>) {
        let input = cx.new(|cx| TextInput::new(t(cx, hint), None, cx));
        input.update(cx, |i, cx| i.set_text(&text, cx));
        let at = self.ui.bounds.borrow().get(&r).map_or(self.ui.mouse, |b| point(b.origin.x, b.origin.y + b.size.height));
        self.menu = None;
        self.ui.edit = Some(Edit { target: r, kind, input, at, focused: false });
        cx.notify();
    }

    pub(super) fn row_visible(&self, r: &crate::vm::machines::SessionRef) -> bool {
        if self.compact {
            return false;
        }
        let Some(si) = self.data.sessions.iter().position(|s| s.id == r.id && s.machine == r.machine) else { return false };
        if !self.board_mode() {
            return self.data.rows.iter().any(|row| matches!(row, crate::vm::orbit_lanes::OrbitRow::Session(i) if *i == si));
        }
        self.nav_order().iter().any(|c| c.contains(&si)) || self.data.bview.rows.contains(&super::board_model::LaneRow::Card(si))
    }

    pub fn start_rename(&mut self, r: crate::vm::machines::SessionRef, cx: &mut Context<Self>) {
        if !r.is_local() || crate::vm::share::is_on(cx) {
            return;
        }
        let Some(title) = self.session_at(&r).map(|s| s.title.clone()) else { return };
        if !self.row_visible(&r) {
            return;
        }
        self.begin_edit(r, EditKind::Rename, title, "rail.renameHint", cx);
    }

    pub fn start_note(&mut self, r: crate::vm::machines::SessionRef, cx: &mut Context<Self>) {
        if !r.is_local() || self.session_at(&r).is_none() || crate::vm::share::is_on(cx) {
            return;
        }
        let text = self.vm.read(cx).note_of(&r.id).unwrap_or_default().to_owned();
        self.begin_edit(r, EditKind::Note, text, "rail.noteHint", cx);
    }

    pub fn commit_edit(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.ui.edit.as_ref() else { return };
        let text = e.input.read(cx).text().to_owned();
        if e.kind == EditKind::Note && note_len(&text) > NOTE_MAX {
            return;
        }
        let Some(e) = self.ui.edit.take() else { return };
        self.ui.refocus = true;
        let id = e.target.id.clone();
        let current = self.session_at(&e.target).map(|s| s.title.clone());
        if current.is_none() {
            cx.notify();
            return;
        }
        match e.kind {
            EditKind::Rename => {
                if current.as_deref() == Some(text.trim()) {
                    cx.notify();
                    return;
                }
                if !self.vm.update(cx, |m, cx| m.rename(&id, &text, cx)) {
                    let msg = t(cx, "card.renameFailed");
                    self.flash(msg, true, cx);
                }
            }
            EditKind::Note => {
                self.vm.update(cx, |m, cx| m.set_note(&id, &text, cx));
            }
        }
        self.refresh(cx);
    }

    pub(super) fn prune_edit(&mut self) {
        let Some(e) = &self.ui.edit else { return };
        let gone = self.session_at(&e.target).is_none() || (e.kind == EditKind::Rename && !self.row_visible(&e.target));
        if gone {
            self.ui.edit = None;
            self.ui.refocus = true;
        }
    }

    pub fn remove_note(&mut self, cx: &mut Context<Self>) {
        if let Some(e) = &self.ui.edit {
            e.input.update(cx, |i, cx| i.clear(cx));
        }
        self.commit_edit(cx);
    }

    pub fn cancel_edit(&mut self, cx: &mut Context<Self>) {
        if self.ui.edit.take().is_some() {
            self.ui.refocus = true;
            cx.notify();
        }
    }

    pub(super) fn sync_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(e) = self.ui.edit.as_mut().filter(|e| !e.focused) {
            e.focused = true;
            let h = e.input.focus_handle(cx);
            window.focus(&h, cx);
        } else if self.ui.edit.is_none() && self.ui.refocus {
            self.ui.refocus = false;
            window.focus(&self.focus, cx);
        }
    }

    pub(super) fn note_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let e = self.ui.edit.as_ref().filter(|e| e.kind == EditKind::Note && !crate::vm::share::is_on(cx))?;
        let title = self.session_at(&e.target)?.title.clone();
        let had = self.vm.read(cx).note_of(&e.target.id).is_some();
        let len = note_len(e.input.read(cx).text());
        let over = len > NOTE_MAX;
        let counter = kit::text(
            t_args(cx, "note.count", &[("now", len.to_string()), ("max", NOTE_MAX.to_string())]),
            crate::ui::tokens::Type::SM,
            if over { Tone::Status(Status::Error) } else { Tone::Tertiary },
            cx,
        );
        let mut buttons = kit::button_row();
        if had {
            buttons = buttons.child(kit::button("note-remove", Some(Icon::Trash), t(cx, "note.remove"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.remove_note(cx))));
        }
        buttons = buttons
            .child(div().flex_1())
            .child(kit::button("note-cancel", None, t(cx, "note.cancel"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.cancel_edit(cx))))
            .child(kit::button("note-save", Some(Icon::Check), t(cx, "note.save"), ButtonKind::Primary, !over, cx).on_click(cx.listener(|this, _, _, cx| this.commit_edit(cx))));
        let body = div()
            .id("board-note")
            .w(Size::ORBIT_EDIT_W)
            .flex()
            .flex_col()
            .gap(Space::MD)
            .p(Space::MD)
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(kit::strong(SharedString::from(title), Tone::Primary, cx))
            .child(kit::field_box(cx).child(div().flex_1().min_w_0().child(e.input.clone())))
            .child(counter)
            .child(buttons);
        Some(kit::context_menu(e.at, body, cx))
    }
}

impl OrbitView {
    pub(super) fn card_title(&self, r: &crate::vm::machines::SessionRef, title: &str, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let id = SharedString::from(format!("board-name-{}-{}", r.machine, r.id));
        if let Some(input) = self.rename_input_for(r).filter(|_| !crate::vm::share::is_on(cx)) {
            return div().id(id).child(input);
        }
        let th = crate::ui::theme::theme(cx);
        let name = div().id(id).overflow_hidden().text_ellipsis().whitespace_nowrap().text_color(th.ink).font_weight(gpui::FontWeight::MEDIUM).child(SharedString::from(crate::vm::share::name(cx, title)));
        if !r.is_local() {
            return name;
        }
        let r = r.clone();
        name.on_click(cx.listener(move |this, _, _, cx| {
            if this.selected.as_ref() == Some(&r) {
                cx.stop_propagation();
                this.start_rename(r.clone(), cx);
            }
        }))
    }
}

impl OrbitView {
    pub(super) fn detail_title(&self, r: &crate::vm::machines::SessionRef, title: &str, cx: &mut Context<Self>) -> AnyElement {
        let head = kit::heading(SharedString::from(crate::vm::share::name(cx, title)), cx);
        if !r.is_local() {
            return head.into_any_element();
        }
        let r = r.clone();
        head.id("orbit-d-title")
            .cursor_text()
            .tooltip(kit::tip(t(cx, "rail.menu.rename")))
            .on_click(cx.listener(move |this, _, _, cx| this.start_rename(r.clone(), cx)))
            .into_any_element()
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_length_counts_chars_not_bytes() {
        assert_eq!(note_len("ghi chú"), 7);
        assert_eq!(note_len(""), 0);
    }
}
