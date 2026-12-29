use super::edit_model::{Confirm, EditNote};
use super::entry_model::name_of;
use super::view::FilesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::{Space, Type};
use crate::vm::status::Status;
use gpui::{AnyElement, Context, IntoElement, div, prelude::*};

impl FilesView {
    pub(super) fn can_start_edit(&self) -> bool {
        self.viewer == super::view::Viewer::Text && self.edit.is_none()
    }

    pub(super) fn edit_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(e) = self.edit.as_ref() else { return div().into_any_element() };
        let (editor, mini, visible, seek) = (e.editor.clone(), e.mini.clone(), e.editor.read(cx).visible(), e.editor.clone());
        let map = kit::Minimap::new("files-edit-minimap", mini, visible).on_seek(move |line, _, cx| seek.update(cx, |ed, cx| ed.seek(line, cx)));
        let split = self.split_panel(cx);
        let body = div().flex_1().min_h_0().flex().child(div().flex_1().min_w_0().h_full().relative().child(editor).children(self.browser_bar(cx))).child(map).children(split).children(self.right_panels(cx));
        let strip = self.edit_strip(cx);
        let banners = self.edit_banners(cx);
        let body = match self.draft_diff(cx) {
            Some(diff) => diff,
            None => body.into_any_element(),
        };
        div().size_full().flex().flex_col().child(strip).children(self.draft_banner(cx)).children(banners).child(body).into_any_element()
    }

    fn edit_strip(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(e) = self.edit.as_ref() else { return div().into_any_element() };
        let saving = e.session.saving.is_some();
        let dirty = e.session.is_dirty();
        let gone = matches!(e.note, Some(EditNote::Gone));
        let blocked = matches!(e.note, Some(EditNote::Conflict(_)));
        let (save_key, save_on) = if gone { ("files.edit.saveAgain", !saving) } else { ("files.edit.save", dirty && !saving && !blocked) };
        let (icon, status, key) = if saving {
            (Icon::Working, Status::Working, "files.edit.state.saving")
        } else if dirty {
            (Icon::Edit, Status::Waiting, "files.edit.state.dirty")
        } else {
            (Icon::Check, Status::Done, "files.edit.state.saved")
        };
        let mut row = div()
            .id("files-edit-strip")
            .debug_selector(|| "files-edit-strip".into())
            .flex_none()
            .flex()
            .items_center()
            .gap(Space::MD)
            .px(Space::LG)
            .py(Space::XS)
            .child(kit::icon(icon, Tone::Status(status), cx))
            .child(kit::text(t(cx, key), Type::SM, Tone::Status(status), cx))
            .child(div().flex_1());
        if self.split_supported() {
            row = row.child(kit::toggle_button("files-split-toggle", Icon::Split, self.split_open(), cx).tooltip(kit::tip(t(cx, "files.split.tip"))).on_click(cx.listener(|this, _, _, cx| this.toggle_split(cx))));
        }
        if self.outline_supported() {
            row = row.child(kit::toggle_button("files-outline-toggle", Icon::List, self.outline.open, cx).tooltip(kit::tip(t(cx, "files.outline.tip"))).on_click(cx.listener(|this, _, _, cx| this.toggle_outline(cx))));
        }
        if self.http_supported() {
            row = row.child(kit::toggle_button("files-http-toggle", Icon::Globe, self.http.open, cx).tooltip(kit::tip(t(cx, "files.http.tip"))).on_click(cx.listener(|this, _, _, cx| this.toggle_http(cx))));
        }
        row.child(kit::button("files-save", Some(Icon::Check), t(cx, save_key), ButtonKind::Primary, save_on, cx).on_click(cx.listener(|this, _, _, cx| this.save(cx))))
            .child(kit::button("files-done", None, t(cx, "files.edit.done"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.finish_edit(cx))))
            .into_any_element()
    }

    fn edit_banners(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out: Vec<AnyElement> = self.problem_bar(cx).into_iter().collect();
        let Some(e) = self.edit.as_ref() else { return Vec::new() };
        match e.note.clone() {
            Some(EditNote::Conflict(_)) if e.confirm.is_some() => out.push(self.confirm_banner(e.confirm, cx)),
            Some(EditNote::Conflict(_)) => out.push(
                kit::banner(Icon::Waiting, Status::Waiting, cx)
                    .id("files-conflict")
                    .debug_selector(|| "files-conflict".into())
                    .mx(Space::LG)
                    .mb(Space::XS)
                    .child(div().flex_1().min_w_0().child(t(cx, "files.edit.conflict")))
                    .child(kit::button("files-conflict-reload", Some(Icon::Refresh), t(cx, "files.edit.conflict.reload"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| this.conflict_reload(cx))))
                    .child(kit::button("files-conflict-keep", None, t(cx, "files.edit.conflict.keep"), ButtonKind::Danger, true, cx).on_click(cx.listener(|this, _, _, cx| this.conflict_keep(cx))))
                    .into_any_element(),
            ),
            Some(EditNote::Failed(key)) => out.push(self.note_banner(key, "files-failed", cx)),
            Some(EditNote::Gone) => out.push(self.note_banner("files.edit.gone", "files-gone", cx)),
            None => {}
        }
        if e.leave.is_some() {
            out.push(
                kit::banner(Icon::Waiting, Status::Waiting, cx)
                    .id("files-leave")
                    .debug_selector(|| "files-leave".into())
                    .mx(Space::LG)
                    .mb(Space::XS)
                    .child(div().flex_1().min_w_0().child(t(cx, if e.leave_blocked { "files.edit.leave.blocked" } else { "files.edit.leave" })))
                    .child(kit::button("files-leave-cancel", None, t(cx, "files.edit.leave.cancel"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.leave_cancel(cx))))
                    .child(kit::button("files-leave-discard", None, t(cx, "files.edit.leave.discard"), ButtonKind::Danger, true, cx).on_click(cx.listener(|this, _, _, cx| this.leave_discard(cx))))
                    .child(kit::button("files-leave-save", Some(Icon::Check), t(cx, "files.edit.leave.save"), ButtonKind::Primary, true, cx).on_click(cx.listener(|this, _, _, cx| this.leave_save(cx))))
                    .into_any_element(),
            );
        }
        out
    }

    fn confirm_banner(&self, what: Option<Confirm>, cx: &mut Context<Self>) -> AnyElement {
        let name = self.edit.as_ref().map(|e| name_of(&e.path).to_owned()).unwrap_or_default();
        let (ask, ok, kind) = match what {
            Some(Confirm::Keep(_)) => ("files.edit.confirm.keep", "files.edit.confirm.keepOk", ButtonKind::Danger),
            _ => ("files.edit.confirm.reload", "files.edit.confirm.reloadOk", ButtonKind::Danger),
        };
        kit::banner(Icon::Waiting, Status::Waiting, cx)
            .id("files-confirm")
            .debug_selector(|| "files-confirm".into())
            .mx(Space::LG)
            .mb(Space::XS)
            .child(div().flex_1().min_w_0().child(t_args(cx, ask, &[("name", name)])))
            .child(kit::button("files-confirm-cancel", None, t(cx, "files.edit.confirm.cancel"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.confirm_cancel(cx))))
            .child(kit::button("files-confirm-ok", None, t(cx, ok), kind, true, cx).on_click(cx.listener(|this, _, _, cx| this.confirm_accept(cx))))
            .into_any_element()
    }

    fn note_banner(&self, key: &'static str, id: &'static str, cx: &mut Context<Self>) -> AnyElement {
        kit::banner(Icon::Error, Status::Error, cx).id(id).debug_selector(move || id.into()).mx(Space::LG).mb(Space::XS).child(div().flex_1().min_w_0().child(t(cx, key))).into_any_element()
    }
}
