use super::appdata::{AppDataView, Detail, Listing, Stage, valid_pkg};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Dismiss, RowFn, Tone, VirtualList};
use crate::ui::tokens::parts::Dialog;
use crate::ui::tokens::{Size, Space};
use crate::vm::disk_fmt::format_size;
use crate::vm::status::Status;
use gpui::{AnyElement, Context, Div, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*};
use std::rc::Rc;

pub(super) fn failed_box(id: &'static str, message: SharedString, retry: impl Fn(&mut AppDataView, &mut Context<AppDataView>) + 'static, cx: &mut Context<AppDataView>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(Space::SM)
        .child(kit::banner(Icon::Error, Status::Error, cx).child(message))
        .child(div().flex().child(kit::button(id, Some(Icon::Refresh), t(cx, "devices.data.retry"), ButtonKind::Secondary, true, cx).on_click(cx.listener(move |this, _, _, cx| retry(this, cx)))))
}

impl AppDataView {
    fn file_list(&self, l: &Listing, cx: &mut Context<Self>) -> AnyElement {
        if l.files.is_empty() {
            return kit::empty_state(Icon::FileData, t(cx, "devices.appdata.emptyTitle"), t(cx, "devices.appdata.emptyBody"), cx).into_any_element();
        }
        let files = Rc::new(l.files.clone());
        let labels = Rc::new((t(cx, "devices.appdata.dbs"), t(cx, "devices.appdata.prefs"), t(cx, "devices.appdata.wal")));
        let shown = files.clone();
        let row: RowFn = Rc::new(move |ix, _, _, _, cx| {
            let Some(f) = shown.get(ix) else { return div().into_any_element() };
            div()
                .flex()
                .flex_1()
                .items_center()
                .gap(Space::MD)
                .child(kit::icon(if f.prefs { Icon::File } else { Icon::FileData }, Tone::Secondary, cx))
                .child(kit::truncate(SharedString::from(f.name.clone())))
                .children(f.wal.then(|| kit::tag(labels.2.clone(), cx)))
                .child(kit::tag(if f.prefs { labels.1.clone() } else { labels.0.clone() }, cx))
                .children(f.size.map(|s| kit::caption(SharedString::from(format_size(Some(s))), cx).flex_none()))
                .into_any_element()
        });
        let view = cx.entity().downgrade();
        let list = VirtualList::new("appdata-files", files.len(), Size::ROW, self.list_scroll.clone(), row).on_pick(move |ix, _, _, cx| {
            let Some(name) = files.get(ix).map(|f| f.name.clone()) else { return };
            let _ = view.update(cx, |v, cx| v.open_file(&name, cx));
        });
        div()
            .flex()
            .flex_col()
            .gap(Space::XS)
            .child(div().h(Size::SHOT_H).child(list))
            .children((l.skipped > 0).then(|| kit::caption(t_args(cx, "devices.data.skipped", &[("count", l.skipped.to_string())]), cx)))
            .into_any_element()
    }

    fn detail_area(&self, cx: &mut Context<Self>) -> AnyElement {
        let head = div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(kit::button("appdata-back", Some(Icon::ArrowLeft), t(cx, "devices.data.back"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.close_detail(cx))))
            .child(kit::truncate(SharedString::from(self.open.clone().unwrap_or_default())));
        let body = match &self.detail {
            Stage::Idle | Stage::Loading => kit::shimmer(5, cx).into_any_element(),
            Stage::Failed(e) => failed_box("appdata-detail-retry", e.clone(), |v, cx| v.reopen(cx), cx).into_any_element(),
            Stage::Ready(Detail::Db(d)) => self.db_area(d, cx),
            Stage::Ready(Detail::Prefs(p)) => self.prefs_area(p, cx),
        };
        div().flex().flex_col().gap(Space::MD).child(head).child(body).into_any_element()
    }

    fn list_area(&self, cx: &mut Context<Self>) -> AnyElement {
        match &self.listing {
            Stage::Idle => kit::empty_state(Icon::FileData, t(cx, "devices.data.pickTitle"), t(cx, "devices.data.pickBody"), cx).into_any_element(),
            Stage::Loading => kit::shimmer(5, cx).into_any_element(),
            Stage::Failed(e) => failed_box("appdata-list-retry", e.clone(), |v, cx| v.load(cx), cx).into_any_element(),
            Stage::Ready(_) if self.open.is_some() => self.detail_area(cx),
            Stage::Ready(l) => self.file_list(l, cx),
        }
    }

    fn body(&self, cx: &mut Context<Self>) -> Div {
        let can_load = valid_pkg(&self.typed_pkg(cx)) && self.listing != Stage::Loading && !self.working;
        div()
            .flex()
            .flex_col()
            .gap(Space::MD)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::MD)
                    .child(div().flex_1().min_w_0().child(kit::field_box(cx).child(div().flex_1().child(self.pkg_input.clone()))))
                    .child(kit::button("appdata-load", Some(Icon::Refresh), t(cx, "devices.data.load"), ButtonKind::Primary, can_load, cx).on_click(cx.listener(|this, _, _, cx| this.load(cx)))),
            )
            .child(kit::caption(t(cx, "devices.data.writeHint"), cx))
            .child(kit::caption(t(cx, "devices.data.exportHint"), cx))
            .children(self.note.as_ref().map(|n| {
                let (ic, st) = if n.error { (Icon::Error, Status::Error) } else { (Icon::Done, Status::Done) };
                kit::banner(ic, st, cx).child(n.text.clone())
            }))
            .children(self.working.then(|| kit::banner(Icon::Working, Status::Working, cx).child(t(cx, "devices.data.working"))))
            .child(self.list_area(cx))
    }

    fn foot(&self, cx: &mut Context<Self>) -> Div {
        let ready = self.pkg.is_some() && !self.working;
        kit::modal_foot(cx)
            .child(kit::button("appdata-clear", Some(Icon::Trash), t(cx, "devices.data.clear"), ButtonKind::Danger, ready, cx).on_click(cx.listener(|this, _, _, cx| this.clear_data(cx))))
            .child(div().flex_1())
            .child(kit::button("appdata-export", Some(Icon::Download), t(cx, "devices.appdata.export"), ButtonKind::Secondary, ready, cx).on_click(cx.listener(|this, _, _, cx| this.export(cx))))
            .child(kit::button("appdata-import", Some(Icon::Upload), t(cx, "devices.appdata.import"), ButtonKind::Danger, ready, cx).on_click(cx.listener(|this, _, _, cx| this.import(cx))))
            .child(kit::button("appdata-close", None, t(cx, "devices.data.close"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(Dismiss))))
    }

    fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match ev.keystroke.key.as_str() {
            "escape" if self.prefs().is_some_and(|p| p.edit.is_some()) => self.cancel_edit(cx),
            "escape" => cx.emit(Dismiss),
            "enter" if self.pkg_input.focus_handle(cx).is_focused(window) => self.load(cx),
            "enter" if self.sql_input.focus_handle(cx).is_focused(window) => self.run_query(cx),
            "enter" if self.value_input.focus_handle(cx).is_focused(window) => self.write_pref(cx),
            _ => return,
        }
        cx.stop_propagation();
    }
}

impl Render for AppDataView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        kit::modal(cx)
            .id("appdata-dialog")
            .debug_selector(|| "appdata.dialog".into())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(Dialog::W_XL)
            .max_h(Size::MODAL_H)
            .child(kit::modal_head(Icon::FileData, t_args(cx, "devices.appdata.title", &[("name", self.name.clone())]), cx))
            .child(div().id("appdata-body").flex_1().min_h_0().overflow_y_scroll().px(Dialog::PAD).py(Space::SM).child(self.body(cx)))
            .child(self.foot(cx))
    }
}
