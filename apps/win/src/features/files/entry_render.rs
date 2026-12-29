use super::entry::EntryOp;
use super::entry_model::{name_of, parent_of};
use super::view::FilesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::{Space, Type};
use crate::vm::doc_links::below;
use crate::vm::status::Status;
use crate::vm::tree::project_name;
use gpui::{AnyElement, Context, IntoElement, KeyDownEvent, div, prelude::*};

impl FilesView {
    pub(super) fn toolbar_actions(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        vec![
            kit::icon_button("files-new-file", Icon::Plus, cx)
                .debug_selector(|| "files-new-file".into())
                .tooltip(kit::tip(t(cx, "files.entry.newFile")))
                .on_click(cx.listener(|this, _, _, cx| this.start_new(false, None, cx)))
                .into_any_element(),
            kit::icon_button("files-new-dir", Icon::Folder, cx)
                .debug_selector(|| "files-new-dir".into())
                .tooltip(kit::tip(t(cx, "files.entry.newFolder")))
                .on_click(cx.listener(|this, _, _, cx| this.start_new(true, None, cx)))
                .into_any_element(),
        ]
    }

    fn dir_label(&self, dir: &str) -> String {
        if dir == self.tree.root { project_name(&self.tree.root).to_owned() } else { below(&self.tree.root, dir).unwrap_or(dir).to_owned() }
    }

    pub(super) fn entry_bar(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Some(ask) = self.entry.trash.clone() {
            return Some(self.trash_bar(&ask, cx));
        }
        let op = self.entry.op.clone()?;
        let (title, ok_key) = match &op {
            EntryOp::New { parent, .. } => (t_args(cx, "files.entry.createIn", &[("dir", self.dir_label(parent))]), "files.entry.create"),
            EntryOp::Rename { path, .. } => (t_args(cx, "files.entry.renameFrom", &[("name", name_of(path).to_owned())]), "files.entry.renameOk"),
        };
        let locked = self.entry.error == Some("files.entry.dirty");
        let error = self.entry.error.map(|k| kit::text(t(cx, k), Type::SM, Tone::Status(Status::Error), cx));
        let ok = kit::button("files-entry-ok", None, t(cx, ok_key), ButtonKind::Primary, !self.entry.busy && !locked, cx).on_click(cx.listener(|this, _, _, cx| this.commit_entry(cx)));
        let cancel = kit::button("files-entry-cancel", None, t(cx, "files.entry.cancel"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.cancel_entry(cx)));
        Some(
            div()
                .id("files-entry-bar")
                .debug_selector(|| "files-entry-bar".into())
                .flex_none()
                .flex()
                .flex_col()
                .gap(Space::XS)
                .px(Space::MD)
                .py(Space::XS)
                .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_entry_key(ev, cx)))
                .child(kit::caption(title, cx))
                .child(kit::field_box(cx).child(div().flex_1().min_w_0().child(self.entry.input.clone())))
                .children(error)
                .child(kit::button_row().child(cancel).child(ok))
                .into_any_element(),
        )
    }

    fn on_entry_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        match ev.keystroke.key.as_str() {
            "enter" => self.commit_entry(cx),
            "escape" => self.cancel_entry(cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn trash_bar(&self, ask: &super::entry::TrashAsk, cx: &mut Context<Self>) -> AnyElement {
        let key = if ask.dir { "files.entry.trashAskDir" } else { "files.entry.trashAsk" };
        let text = t_args(cx, key, &[("name", ask.name.clone())]);
        let error = self.entry.error.map(|k| kit::text(t(cx, k), Type::SM, Tone::Status(Status::Error), cx));
        div()
            .id("files-trash-bar")
            .debug_selector(|| "files-trash-bar".into())
            .flex_none()
            .flex()
            .flex_col()
            .gap(Space::XS)
            .px(Space::MD)
            .py(Space::XS)
            .child(kit::notice(text, cx))
            .children(error)
            .child(
                kit::button_row()
                    .child(kit::button("files-trash-cancel", None, t(cx, "files.entry.cancel"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.cancel_entry(cx))))
                    .child(kit::button("files-trash-ok", Some(Icon::Trash), t(cx, "files.entry.trashOk"), ButtonKind::Danger, !self.entry.busy && self.entry.error != Some("files.entry.dirty"), cx).on_click(cx.listener(|this, _, _, cx| this.confirm_trash(cx)))),
            )
            .into_any_element()
    }

    pub(super) fn entry_menu_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let m = self.entry.menu.clone()?;
        let parent = if m.dir { m.path.clone() } else { parent_of(&m.path).to_owned() };
        let item = |id: &'static str, icon: Icon, key: &str, cx: &mut Context<Self>| kit::menu_item(id, false, cx).child(kit::icon(icon, Tone::Tertiary, cx)).child(kit::truncate(t(cx, key)));
        let (p1, p2, p3, p4, p5) = (parent.clone(), parent, m.path.clone(), m.path.clone(), m.path.clone());
        let dir = m.dir;
        let danger = kit::menu_item_danger("files-m-trash", false, cx).child(kit::icon(Icon::Trash, Tone::Tertiary, cx)).child(kit::truncate(t(cx, "files.entry.trash")));
        let body = div()
            .flex()
            .flex_col()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_entry_menu(cx)))
            .child(item("files-m-new-file", Icon::Plus, "files.entry.newFile", cx).on_click(cx.listener(move |this, _, _, cx| this.start_new(false, Some(p1.clone()), cx))))
            .child(item("files-m-new-dir", Icon::Folder, "files.entry.newFolder", cx).on_click(cx.listener(move |this, _, _, cx| this.start_new(true, Some(p2.clone()), cx))))
            .child(kit::menu_rule(cx))
            .child(item("files-m-rename", Icon::Edit, "files.entry.rename", cx).on_click(cx.listener(move |this, _, _, cx| this.start_rename(&p3, dir, cx))))
            .child(danger.on_click(cx.listener(move |this, _, _, cx| this.start_trash(&p4, dir, cx))))
            .child(kit::menu_rule(cx))
            .child(
                item("files-m-reveal", Icon::Folder, "files.entry.reveal", cx)
                    .debug_selector(|| "files-m-reveal".into())
                    .on_click(cx.listener(move |this, _, _, cx| this.reveal_in_explorer(&p5, cx))),
            );
        Some(kit::context_menu(m.at, body, cx))
    }
}

