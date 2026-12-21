use super::ops::{self, Config, FILES_SHOWN, Kind};
use super::view::WorktreeView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::fetch::Fetch;
use crate::vm::status::Status;
use gpui::{AnyElement, Context, SharedString, div, prelude::*};

impl WorktreeView {
    pub(super) fn create_form(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (input, _) = self.branch_input.as_ref()?;
        let branch = self.new_branch(cx);
        let ready = self.can_create(cx);
        let busy = self.busy() == Some(&super::view::Busy::Create);
        let path = ops::new_path(&self.repo, &branch);
        let hint = match path {
            Some(p) => kit::caption(t_args(cx, "w8.wt.new.at", &[("path", p)]), cx),
            None => kit::caption(t(cx, "w8.wt.new.rule"), cx),
        };
        let actions = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .child(div().flex_1())
            .child(kit::button("w8-wt-new-cancel", None, t(cx, "w8.wt.new.cancel"), ButtonKind::Ghost, !busy, cx).when(!busy, |b| b.on_click(cx.listener(|this, _, _, cx| this.cancel_create(cx)))))
            .child(kit::button("w8-wt-new-submit", Some(Icon::Plus), t(cx, if busy { "w8.wt.new.creating" } else { "w8.wt.new.submit" }), ButtonKind::Primary, ready, cx).debug_selector(|| "w8-wt-new-submit".to_owned()).when(ready, |b| b.on_click(cx.listener(|this, _, _, cx| this.create_worktree(cx)))));
        Some(div().flex().flex_col().gap(Space::SM).px(Space::SM).child(kit::menu_section(t(cx, "w8.wt.new.head"), cx)).child(input.clone()).child(hint).child(actions).into_any_element())
    }

    pub(super) fn config_section(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let state = self.config()?;
        let body: AnyElement = match state {
            Fetch::Failed(e) => kit::caption(t(cx, super::data::error_key(&e.code)), cx).p(Space::SM).into_any_element(),
            Fetch::Ready(c) => self.config_body(c, cx),
            _ => kit::caption(t(cx, "w8.loading"), cx).p(Space::SM).into_any_element(),
        };
        Some(div().flex().flex_col().gap(Space::SM).px(Space::SM).child(kit::menu_section(t(cx, "w8.wt.cfg.head"), cx)).child(body).into_any_element())
    }

    fn config_body(&self, c: &Config, cx: &mut Context<Self>) -> AnyElement {
        let free = self.busy().is_none();
        let mut col = div().flex().flex_col().gap(Space::XS);
        if !c.exists {
            let suggest = kit::button("w8-wt-cfg-suggest", Some(Icon::Plus), t(cx, "w8.wt.cfg.suggest"), ButtonKind::Secondary, free, cx).when(free, |b| b.on_click(cx.listener(|this, _, _, cx| this.suggest(cx))));
            return col.child(kit::caption(t(cx, "w8.wt.cfg.none"), cx)).children((!c.suggest.is_empty()).then(|| kit::caption(SharedString::from(c.suggest.join(", ")), cx))).child(div().flex().child(suggest)).into_any_element();
        }
        col = col.child(kit::caption(SharedString::from(c.path.clone()), cx).truncate());
        for e in &c.errors {
            col = col.child(div().flex().items_start().gap(Space::SM).child(kit::icon(Icon::Error, Tone::Status(Status::Error), cx).flex_none()).child(kit::body(SharedString::from(e.clone()), cx)));
        }
        for (kind, list, approved) in [(Kind::Setup, &c.setup, c.setup_approved), (Kind::Cleanup, &c.cleanup, c.cleanup_approved)] {
            if list.is_empty() {
                continue;
            }
            col = col.child(self.commands_block(kind, list, approved, free, cx));
        }
        if c.setup.is_empty() && c.cleanup.is_empty() && c.errors.is_empty() {
            col = col.child(kit::caption(t(cx, "w8.wt.cfg.noCommands"), cx));
        }
        col.into_any_element()
    }

    fn commands_block(&self, kind: Kind, list: &[String], approved: bool, free: bool, cx: &mut Context<Self>) -> AnyElement {
        let (label, id) = match kind {
            Kind::Setup => ("w8.wt.cfg.setup", "w8-wt-cfg-approve-setup"),
            Kind::Cleanup => ("w8.wt.cfg.cleanup", "w8-wt-cfg-approve-cleanup"),
        };
        let state = if approved { kit::status_label(Status::Done, t(cx, "w8.wt.cfg.approved"), cx) } else { kit::status_label(Status::Waiting, t(cx, "w8.wt.cfg.pending"), cx) };
        let cmds: Vec<AnyElement> = list.iter().map(|c| kit::mono(SharedString::from(c.clone()), Tone::Secondary, cx).into_any_element()).collect();
        let button = (!approved).then(|| kit::button(id, Some(Icon::Check), t(cx, "w8.wt.cfg.approve"), ButtonKind::Secondary, free, cx).debug_selector(move || id.to_owned()).when(free, |b| b.on_click(cx.listener(move |this, _, _, cx| this.approve(kind, cx)))));
        div().flex().flex_col().gap(Space::XXS).child(div().flex().items_center().gap(Space::SM).child(kit::strong(t(cx, label), Tone::Primary, cx)).child(div().flex_1()).child(state)).children(cmds).children(button).into_any_element()
    }

    pub(super) fn files_list(&self, cx: &mut Context<Self>) -> AnyElement {
        match &self.diff {
            Fetch::Failed(e) => kit::caption(t(cx, super::data::error_key(&e.code)), cx).into_any_element(),
            Fetch::Ready(b) if b.files.is_empty() => kit::caption(t(cx, "w8.wt.files.none"), cx).into_any_element(),
            Fetch::Ready(b) => {
                let rows: Vec<AnyElement> = b
                    .files
                    .iter()
                    .take(FILES_SHOWN)
                    .map(|f| {
                        let stat = if f.binary { t(cx, "w8.wt.files.binary") } else { t_args(cx, "w8.wt.files.stat", &[("added", f.added.to_string()), ("removed", f.removed.to_string())]) };
                        div()
                            .flex()
                            .items_center()
                            .gap(Space::SM)
                            .child(kit::caption(t(cx, ops::status_key(&f.status)), cx).flex_none())
                            .child(kit::mono(SharedString::from(f.path.clone()), Tone::Secondary, cx).flex_1().min_w_0().truncate())
                            .child(kit::caption(stat, cx).flex_none())
                            .into_any_element()
                    })
                    .collect();
                let more = (b.files.len() > FILES_SHOWN || b.truncated).then(|| kit::caption(t(cx, "w8.wt.files.more"), cx));
                div().id("w8-wt-files").flex().flex_col().gap(Space::XXS).max_h(Size::PALETTE_LIST / 2.0).overflow_y_scroll().children(rows).children(more).into_any_element()
            }
            _ => kit::caption(t(cx, "w8.loading"), cx).into_any_element(),
        }
    }
}
