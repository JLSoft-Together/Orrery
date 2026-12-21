use super::data::Fetch;
use super::view::GitRemoteView;
use super::view_ops::{CreateForm, LogState};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use gpui::{AnyElement, Context, SharedString, div, prelude::*};

impl GitRemoteView {
    pub(super) fn no_pr(&self, cx: &mut Context<Self>) -> AnyElement {
        let head = self.branch.clone().unwrap_or_default();
        let create = self.can_open_create();
        let can_delete = self.can_delete_branch();
        let closed = self.closed_pr().map(|p| (p.number, p.title.clone()));
        div()
            .flex()
            .flex_col()
            .gap(Space::SM)
            .p(Space::SM)
            .child(kit::caption(t_args(cx, "w8.pr.none", &[("branch", head)]), cx))
            .children(closed.map(|(n, text)| div().flex().flex_col().gap(Space::SM).child(kit::caption(t_args(cx, "w8.pr.lastClosed", &[("number", n.to_string()), ("title", text)]), cx)).child(div().flex().child(kit::button("w8-del-branch", Some(Icon::Trash), t(cx, "w8.pr.delBranch"), ButtonKind::Danger, can_delete, cx).debug_selector(|| "w8-del-branch".to_owned()).when(can_delete, |b| b.on_click(cx.listener(|this, _, _, cx| this.delete_branch(cx))))))))
            .child(div().flex().child(kit::button("w8-create-open", Some(Icon::Plus), t(cx, "w8.create.open"), ButtonKind::Primary, create, cx).debug_selector(|| "w8-create-open".to_owned()).when(create, |b| b.on_click(cx.listener(|this, _, _, cx| this.open_create(cx))))))
            .into_any_element()
    }

    pub(super) fn create_view(&self, form: &CreateForm, cx: &mut Context<Self>) -> AnyElement {
        let head = self.branch.clone().unwrap_or_default();
        let th = theme(cx).clone();
        let ready = self.create_ready(cx);
        let bases: AnyElement = match &form.bases {
            Fetch::Failed(e) => self.error_line(&e.code, e.detail.as_deref(), cx),
            Fetch::Ready(b) => {
                let chips: Vec<AnyElement> = b
                    .choices(&head)
                    .into_iter()
                    .enumerate()
                    .map(|(i, name)| {
                        let pick = name.clone();
                        let on = form.base() == Some(name.as_str());
                        kit::chip(("w8-base", i), Some(Icon::Branch), SharedString::from(name), cx).cursor_pointer().when(on, |c| c.bg(th.fill_strong)).on_click(cx.listener(move |this, _, _, cx| this.pick_base(&pick, cx))).into_any_element()
                    })
                    .collect();
                div().flex().flex_wrap().gap(Space::SM).children(chips).into_any_element()
            }
            _ => kit::caption(t(cx, "w8.loading"), cx).into_any_element(),
        };
        let base_name = form.base().unwrap_or_default().to_owned();
        let confirm = kit::caption(t_args(cx, "w8.create.confirm", &[("head", head), ("base", base_name)]), cx);
        let busy = form.creating();
        let actions = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .child(div().flex_1())
            .child(kit::button("w8-create-cancel", None, t(cx, "w8.create.cancel"), ButtonKind::Ghost, !busy, cx).when(!busy, |b| b.on_click(cx.listener(|this, _, _, cx| this.cancel_create(cx)))))
            .child(kit::button("w8-create-submit", Some(Icon::Plus), t(cx, if busy { "w8.create.creating" } else { "w8.create.submit" }), ButtonKind::Primary, ready, cx).debug_selector(|| "w8-create-submit".to_owned()).when(ready, |b| b.on_click(cx.listener(|this, _, _, cx| this.create_pr(cx)))));
        div()
            .flex()
            .flex_col()
            .gap(Space::SM)
            .px(Space::SM)
            .child(kit::strong(t(cx, "w8.create.head"), Tone::Primary, cx))
            .child(kit::menu_section(t(cx, "w8.create.titleLabel"), cx))
            .child(form.title.clone())
            .child(kit::menu_section(t(cx, "w8.create.bodyLabel"), cx))
            .child(form.body.clone())
            .child(kit::menu_section(t(cx, "w8.create.baseLabel"), cx))
            .child(bases)
            .child(confirm)
            .children(form.error().map(|e| self.error_line(&e.code, e.detail.as_deref(), cx)))
            .child(actions)
            .into_any_element()
    }

    pub(super) fn log_view(&self, log: &LogState, cx: &mut Context<Self>) -> AnyElement {
        let head = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .px(Space::SM)
            .child(kit::icon_button("w8-log-back", Icon::ArrowLeft, cx).tooltip(kit::tip(t(cx, "w8.log.back"))).on_click(cx.listener(|this, _, _, cx| this.close_log(cx))))
            .child(kit::strong(SharedString::from(log.name.clone()), Tone::Primary, cx).flex_1().min_w_0().truncate());
        let body: AnyElement = match log.log() {
            Fetch::Failed(e) => self.error_line(&e.code, e.detail.as_deref(), cx),
            Fetch::Ready(l) if l.lines.is_empty() => kit::caption(t(cx, "w8.log.empty"), cx).p(Space::SM).into_any_element(),
            Fetch::Ready(l) => {
                let rows: Vec<AnyElement> = l.lines.iter().map(|line| kit::mono(SharedString::from(line.clone()), Tone::Secondary, cx).w_full().truncate().into_any_element()).collect();
                div()
                    .flex()
                    .flex_col()
                    .gap(Space::XS)
                    .children((l.cut).then(|| kit::caption(t(cx, "w8.log.cut"), cx).px(Space::SM)))
                    .child(div().id("w8-log-lines").flex().flex_col().px(Space::SM).max_h(Size::PALETTE_LIST).overflow_y_scroll().children(rows))
                    .into_any_element()
            }
            _ => kit::caption(t(cx, "w8.loading"), cx).p(Space::SM).into_any_element(),
        };
        div().flex().flex_col().gap(Space::SM).child(head).child(body).into_any_element()
    }
}
