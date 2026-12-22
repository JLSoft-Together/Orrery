use super::appdata::AppDataView;
use super::appdata_prefs::{EditState, PrefsState};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, RowFn, VirtualList};
use crate::ui::tokens::{Size, Space};
use crate::vm::devices_data::masked;
use crate::vm::status::Status;
use gpui::{AnyElement, Context, Div, IntoElement, SharedString, div, prelude::*};
use std::rc::Rc;

impl AppDataView {
    pub(super) fn prefs_area(&self, p: &PrefsState, cx: &mut Context<Self>) -> AnyElement {
        if p.entries.is_empty() {
            return kit::empty_state(Icon::FileData, t(cx, "devices.data.noPrefsTitle"), t(cx, "devices.data.noPrefsBody"), cx).into_any_element();
        }
        let restorable = p.has_original && !self.working;
        let head = div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(kit::caption(t(cx, "devices.data.sensitiveHint"), cx).flex_1())
            .child(kit::button("appdata-restore", Some(Icon::Undo), t(cx, "devices.data.restore"), ButtonKind::Secondary, restorable, cx).on_click(cx.listener(|this, _, _, cx| this.restore_prefs(cx))));
        let entries = Rc::new(p.entries.clone());
        let (revealed, working) = (p.revealed.clone(), self.working);
        let (show, hide, edit) = (t(cx, "devices.data.show"), t(cx, "devices.data.hide"), t(cx, "devices.data.edit"));
        let view = cx.entity().downgrade();
        let count = entries.len();
        let row: RowFn = Rc::new(move |ix, _, _, _, cx| {
            let Some(e) = entries.get(ix) else { return div().into_any_element() };
            let open = revealed.contains(&e.key);
            let value: SharedString = if e.sensitive() && !open { masked().into() } else { e.shown().replace('\n', " ").into() };
            let action = if e.sensitive() {
                let (view, key) = (view.clone(), e.key.clone());
                Some(kit::button(("appdata-reveal", ix), None, if open { hide.clone() } else { show.clone() }, ButtonKind::Ghost, true, cx).on_click(move |_, _, cx| {
                    let _ = view.update(cx, |v, cx| v.toggle_reveal(&key, cx));
                }))
            } else if e.editable() {
                let (view, key) = (view.clone(), e.key.clone());
                Some(kit::button(("appdata-edit", ix), Some(Icon::Edit), edit.clone(), ButtonKind::Ghost, !working, cx).on_click(move |_, _, cx| {
                    let _ = view.update(cx, |v, cx| v.begin_edit(&key, cx));
                }))
            } else {
                None
            };
            div()
                .flex()
                .flex_1()
                .items_center()
                .gap(Space::MD)
                .child(div().w(Size::COL_LG).flex_none().min_w_0().flex().child(kit::truncate(SharedString::from(e.key.clone()))))
                .child(kit::tag(e.kind.clone(), cx))
                .child(kit::truncate(value))
                .children(action)
                .into_any_element()
        });
        let list = VirtualList::new("appdata-prefs", count, Size::ROW, p.scroll.clone(), row);
        let mut col = div().flex().flex_col().gap(Space::SM).child(head).child(div().h(Size::SHOT_H).child(list));
        if let Some(e) = &p.edit {
            col = col.child(self.editor(e, cx));
        }
        col.into_any_element()
    }

    fn editor(&self, e: &EditState, cx: &mut Context<Self>) -> Div {
        let after = self.edit_after(cx);
        let changed = after.as_ref().is_some_and(|a| *a != e.before);
        let input: AnyElement = match e.kind.as_str() {
            "set" => div().flex().flex_col().gap(Space::XXS).child(self.set_input.clone()).child(kit::caption(t(cx, "devices.data.setHint"), cx)).into_any_element(),
            "boolean" => {
                let now = self.value_input.read(cx).text().to_owned();
                let mut seg = kit::segmented(cx);
                for (id, v) in [("appdata-true", "true"), ("appdata-false", "false")] {
                    seg = seg.child(kit::segment(id, v, now == v, cx).on_click(cx.listener(move |this, _, _, cx| this.set_edit_text(v, cx))));
                }
                div().flex().child(seg).into_any_element()
            }
            _ => kit::field_box(cx).child(div().flex_1().child(self.value_input.clone())).into_any_element(),
        };
        kit::card(None, cx)
            .flex()
            .flex_col()
            .gap(Space::SM)
            .p(Space::MD)
            .child(kit::caption(t_args(cx, "devices.data.editKey", &[("key", e.key.clone())]), cx))
            .child(input)
            .children(after.is_none().then(|| kit::banner(Icon::Error, Status::Error, cx).child(t_args(cx, "devices.data.invalid", &[("type", e.kind.clone())]))))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(Space::MD)
                    .child(kit::button("appdata-edit-cancel", None, t(cx, "set.cancel"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.cancel_edit(cx))))
                    .child(kit::button("appdata-edit-save", Some(Icon::Check), t(cx, "devices.data.save"), ButtonKind::Primary, changed && !self.working, cx).on_click(cx.listener(|this, _, _, cx| this.write_pref(cx)))),
            )
    }
}
