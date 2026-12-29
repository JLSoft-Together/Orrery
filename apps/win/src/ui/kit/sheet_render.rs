use super::button::ButtonSize;
use super::controls::{ButtonKind, button, button_sized, segment, segmented};
use super::form::{Dismiss, checkbox, modal, modal_foot, modal_head, notice, progress, stat, switch_compact};
use super::list_row::list_row;
use super::sheet::{SheetModel, SheetRow, SheetState, SheetView};
use super::status::{status_label, tag};
use super::surface::{empty_state, shimmer};
use super::text::{Tone, caption, truncate};
use crate::ui::shape;
use crate::ui::theme::theme;
use crate::ui::tokens::parts::Dialog;
use crate::ui::tokens::{Size, Space};
use gpui::{AnyElement, Context, ExternalPaths, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*};

pub const SHEET_MAX_ROWS: usize = 400;

impl<M: SheetModel> SheetView<M> {
    fn row_el(&self, i: usize, r: &SheetRow, cx: &mut Context<Self>) -> AnyElement {
        let sel = self.selected.contains(&r.id);
        let mut row = list_row((SharedString::from(format!("sheet-row-{}", self.model.id())), i), sel, cx).gap(Space::MD);
        if r.detail.is_some() {
            row = row.h_auto().min_h(shape::row_h(cx)).py(Space::XS);
        }
        if r.switch.is_some() {
            row = row.h(Size::BOARD_STRIP).rounded_none().border_b_1().border_color(theme(cx).line);
        }
        if r.selectable {
            let id = r.id.clone();
            row = row.child(checkbox(("sheet-check", i), sel, !self.busy, cx).on_click(cx.listener(move |this, _, _, cx| this.toggle(&id, cx))));
        }
        if self.model.files().is_some() {
            row = row.child(self.thumb_el(&r.id, cx));
        }
        if let Some((st, label)) = &r.status {
            row = row.child(status_label(*st, label.clone(), cx));
        }
        let mut text = div().flex_1().min_w_0().flex().flex_col().child(truncate(SharedString::from(r.title.clone())));
        if let Some(d) = &r.detail {
            let line = caption(SharedString::from(d.clone()), cx);
            text = text.child(if r.wrap { line.whitespace_normal() } else { line.overflow_hidden().whitespace_nowrap().text_ellipsis() });
        }
        row = row.child(text);
        if let Some(b) = &r.badge {
            row = row.child(tag(b.clone(), cx));
        }
        if let Some(m) = &r.meta {
            row = row.child(caption(SharedString::from(m.clone()), cx).flex_none());
        }
        for (j, a) in r.actions.iter().enumerate() {
            let (act, rid) = (a.id, r.id.clone());
            let kind = if a.kind == ButtonKind::Primary { ButtonKind::Secondary } else { a.kind };
            row = row.child(
                button_sized((SharedString::from(format!("sheet-act-{i}")), j), a.icon, a.label.clone(), kind, ButtonSize::Xs, a.enabled && !self.busy, cx)
                    .on_click(cx.listener(move |this, _, window, cx| this.trigger(act, Some(&rid), Some(window), cx))),
            );
        }
        if let Some((on, free)) = r.switch {
            let rid = r.id.clone();
            row = row.child(switch_compact(("sheet-switch", i), on, free && !self.busy, cx).on_click(cx.listener(move |this, _, window, cx| {
                if free {
                    this.trigger("toggle", Some(&rid), Some(window), cx);
                }
            })));
        }
        row.into_any_element()
    }

    fn body(&self, cx: &mut Context<Self>) -> gpui::Div {
        let mut col = div().flex().flex_col().gap(Space::XXS);
        match &self.state {
            SheetState::Loading => return col.child(shimmer(4, cx).w_full()),
            SheetState::Failed(e) => return col.child(notice(e.clone(), cx)),
            SheetState::Ready => {}
        }
        let rows = self.model.rows(cx);
        if rows.is_empty() {
            let (title, body) = self.model.empty(cx);
            return col.child(empty_state(self.model.icon(), title, body, cx));
        }
        let mut group: Option<String> = None;
        for (i, r) in rows.iter().take(SHEET_MAX_ROWS).enumerate() {
            if r.group.is_some() && r.group != group {
                group.clone_from(&r.group);
                col = col.child(caption(SharedString::from(r.group.clone().unwrap_or_default()), cx).pt(Space::MD).pb(Space::XXS));
            }
            col = col.child(self.row_el(i, r, cx));
        }
        if rows.len() > SHEET_MAX_ROWS {
            col = col.child(caption(SharedString::from(format!("+{}", rows.len() - SHEET_MAX_ROWS)), cx).p(Space::MD));
        }
        col
    }

    fn head_extras(&self, cx: &mut Context<Self>) -> gpui::Div {
        let mut col = div().flex().flex_col().gap(Space::MD);
        let tabs = self.model.tabs(cx);
        if !tabs.is_empty() {
            let cur = self.model.tab();
            let mut seg = segmented(cx);
            for (id, label) in tabs {
                seg = seg.child(segment(SharedString::from(format!("sheet-tab-{id}")), label, id == cur, cx).on_click(cx.listener(move |this, _, _, cx| this.set_tab(id, cx))));
            }
            col = col.child(div().flex().child(seg));
        }
        if let Some(code) = self.model.qr()
            && let Some(q) = super::qr::qr(&code, cx)
        {
            col = col.child(div().flex().justify_center().child(q));
        }
        if let Some(path) = self.model.image() {
            col = col.child(div().flex().justify_center().child(gpui::img(path).max_h(Size::SHOT_H).max_w_full()));
        }
        let stats = self.model.stats(cx);
        if !stats.is_empty() {
            col = col.child(div().flex().flex_wrap().gap(Space::MD).children(stats.into_iter().map(|(l, v)| stat(l, v, cx))));
        }
        if let Some(h) = self.model.hint(cx) {
            col = col.child(caption(h, cx));
        }
        if let Some(i) = &self.input {
            col = col.child(super::dialog::field_box(cx).child(div().flex_1().child(i.clone())));
        }
        if let Some((f, label)) = &self.progress {
            col = col.child(caption(label.clone(), cx));
            if let Some(f) = f {
                col = col.child(progress(*f, Tone::Primary, cx));
            }
        }
        if let Some(n) = &self.note {
            col = col.child(notice(n.clone(), cx));
        }
        col
    }

    fn foot_el(&self, cx: &mut Context<Self>) -> gpui::Div {
        let sel = self.selected();
        let field = self.field_text(cx);
        let mut foot = modal_foot(cx);
        let selectable = self.model.rows(cx).iter().filter(|r| r.selectable).count();
        if selectable > 0 {
            foot = foot.child(
                div()
                    .flex()
                    .flex_1()
                    .items_center()
                    .gap(Space::SM)
                    .child(checkbox("sheet-all", sel.len() == selectable, !self.busy, cx).on_click(cx.listener(|this, _, _, cx| this.toggle_all(cx))))
                    .child(caption(SharedString::from(format!("{}/{}", sel.len(), selectable)), cx)),
            );
        } else {
            foot = foot.child(div().flex_1());
        }
        for (j, a) in self.model.foot(&sel, &field, cx).into_iter().enumerate() {
            let act = a.id;
            foot = foot.child(div().debug_selector(move || format!("sheet-foot-{act}")).child(
                button(("sheet-foot", j), a.icon, a.label, a.kind, a.enabled && !self.busy, cx)
                    .on_click(cx.listener(move |this, _, window, cx| this.trigger(act, None, Some(window), cx))),
            ));
        }
        foot
    }
}

impl<M: SheetModel> Render for SheetView<M> {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (files, focus) = (self.model.files().is_some(), theme(cx).focus);
        let width = if self.model.wide() { Dialog::W_XL } else { Dialog::W_LG };
        modal(cx)
            .id(SharedString::from(format!("sheet-{}", self.model.id())))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, window, cx| match ev.keystroke.key.as_str() {
                "escape" => cx.emit(Dismiss),
                "v" if files && ev.keystroke.modifiers.secondary(cx) => this.trigger("paste", None, Some(window), cx),
                "enter" if this.input.is_some() => this.trigger("enter", None, Some(window), cx),
                _ => {}
            }))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .when(files, |d| {
                d.drag_over::<ExternalPaths>(move |s, _, _, _| s.border_color(focus)).on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| this.drop_files(paths, cx)))
            })
            .w(width)
            .max_h(Size::MODAL_H)
            .child(modal_head(self.model.icon(), self.model.title(cx), cx))
            .child(
                div()
                    .id(SharedString::from(format!("sheet-body-{}", self.model.id())))
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(Dialog::PAD)
                    .py(Space::SM)
                    .flex()
                    .flex_col()
                    .gap(Space::XL)
                    .child(self.head_extras(cx))
                    .child(self.body(cx)),
            )
            .child(self.foot_el(cx))
    }
}
