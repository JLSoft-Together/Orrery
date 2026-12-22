use super::data::{self, MergeMode, WtRow, reason_key};
use super::view::{Busy, Note, WorktreeView};
use crate::vm::fetch::Fetch;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use crate::vm::status::Status;
use gpui::{AnyElement, Context, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Window, deferred, div, prelude::*};

impl Render for WorktreeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.focus_pending) && (self.is_open() || self.branch_input.is_some()) {
            let h = match self.creating_input() {
                Some(i) => i.focus_handle(cx),
                None => self.focus.clone(),
            };
            window.focus(&h, cx);
        }
        if self.hidden() && !self.is_open() {
            return div().into_any_element();
        }
        let n = self.rows().len();
        let button = kit::toggle_button("w8-wt", Icon::FolderOpen, self.is_open(), cx).debug_selector(|| "w8-wt".to_owned()).tooltip(kit::tip(t(cx, "w8.wt.title"))).on_click(cx.listener(|this, _, _, cx| this.toggle(cx)));
        let count = (n > 0).then(|| kit::tag(n.to_string(), cx));
        div().relative().flex().flex_none().items_center().gap(Space::XS).child(button).children(count).children(self.panel(cx)).into_any_element()
    }
}

impl WorktreeView {
    fn panel(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.is_open() {
            return None;
        }
        let eligible = data::eligible_paths(self.rows()).len();
        let free = self.busy().is_none() && self.offer().is_none();
        let sweep = kit::button("w8-wt-sweep", Some(Icon::Trash), t_args(cx, "w8.wt.sweep", &[("count", eligible.to_string())]), ButtonKind::Secondary, free && eligible > 0, cx).when(free && eligible > 0, |b| b.on_click(cx.listener(|this, _, _, cx| this.sweep(cx))));
        let new_btn = kit::icon_button("w8-wt-new", Icon::Plus, cx).debug_selector(|| "w8-wt-new".to_owned()).tooltip(kit::tip(t(cx, "w8.wt.new.open"))).on_click(cx.listener(|this, _, _, cx| this.open_create(cx)));
        let cfg_btn = kit::toggle_button("w8-wt-cfg", Icon::Gear, self.config().is_some(), cx).debug_selector(|| "w8-wt-cfg".to_owned()).tooltip(kit::tip(t(cx, "w8.wt.cfg.head"))).on_click(cx.listener(|this, _, _, cx| this.toggle_config(cx)));
        let head = div().flex().items_center().gap(Space::SM).px(Space::SM).child(kit::strong(t(cx, "w8.wt.title"), Tone::Primary, cx)).child(div().flex_1()).child(new_btn).child(cfg_btn).child(sweep);
        let body: AnyElement = match &self.rows {
            Fetch::Failed(e) => self.error_row(&e.code, cx),
            Fetch::Ready(rows) if rows.is_empty() => kit::caption(t(cx, "w8.wt.empty"), cx).p(Space::SM).into_any_element(),
            Fetch::Ready(rows) => {
                let items: Vec<AnyElement> = rows.iter().enumerate().map(|(i, r)| self.row_card(i, r, cx)).collect();
                div().id("w8-wt-list").flex().flex_col().gap(Space::XS).max_h(Size::PALETTE_LIST).overflow_y_scroll().children(items).into_any_element()
            }
            _ => kit::caption(t(cx, "w8.loading"), cx).p(Space::SM).into_any_element(),
        };
        let panel = kit::popover(cx)
            .id("w8-wt-panel")
            .absolute()
            .top(Size::CHIP + Space::SM)
            .right(Size::NONE)
            .w(Size::TOAST_W * 1.2)
            .gap(Space::SM)
            .occlude()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    cx.stop_propagation();
                    this.close(cx);
                }
            }))
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close(cx)))
            .child(head)
            .children(self.create_form(cx))
            .children(self.config_section(cx))
            .children(self.offer_card(cx))
            .child(body)
            .children(self.note().map(|n| self.note_line(n, cx)));
        Some(deferred(panel).with_priority(1).into_any_element())
    }

    fn error_row(&self, code: &str, cx: &mut Context<Self>) -> AnyElement {
        div().flex().items_start().gap(Space::SM).p(Space::SM).child(kit::icon(Icon::Error, Tone::Status(Status::Error), cx).flex_none()).child(kit::body(t(cx, data::error_key(code)), cx)).into_any_element()
    }

    fn row_card(&self, ix: usize, r: &WtRow, cx: &mut Context<Self>) -> AnyElement {
        let th = theme(cx).clone();
        let cmp = self.compare_of(&r.path).cloned();
        let busy_here = matches!(self.busy(), Some(Busy::Merge(p) | Busy::Remove(p)) if *p == r.path);
        let free = self.busy().is_none() && self.offer().is_none();
        let state = match r.clean {
            Some(true) => kit::status_label(Status::Done, t(cx, "w8.wt.clean"), cx),
            Some(false) => kit::status_label(Status::Error, t(cx, "w8.wt.dirty"), cx),
            None => kit::status_label(Status::Unknown, t(cx, "w8.wt.unknownState"), cx),
        };
        let stats = cmp.as_ref().map(|c| t_args(cx, "w8.wt.compare", &[("ahead", c.ahead.unwrap_or(0).to_string()), ("behind", c.behind.unwrap_or(0).to_string()), ("files", c.files.to_string())]));
        let why: Vec<String> = if r.can_remove() { Vec::new() } else { r.reasons.iter().map(|k| t(cx, reason_key(k)).to_string()).collect() };
        let (path_a, path_b, path_c, path_d) = (r.path.clone(), r.path.clone(), r.path.clone(), r.path.clone());
        let files_open = self.expanded() == Some(r.path.as_str());
        let can_files = r.branch.is_some() && (cmp.is_some() || r.base.is_some());
        let can_merge = free && r.can_merge(cmp.as_ref());
        let can_remove = free && r.can_remove();
        let merged = r.merged_into.clone();
        let act = |id: &'static str, label: SharedString, kind: ButtonKind, on: bool, cx: &mut Context<Self>| kit::button((id, ix), None, label, kind, on, cx).debug_selector(move || format!("{id}-{ix}")).h(Size::SEG).px(Space::MD);
        let buttons = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .child(act("w8-wt-merge", t(cx, "w8.wt.merge"), ButtonKind::Secondary, can_merge, cx).when(can_merge, |b| b.on_click(cx.listener(move |this, _, _, cx| this.merge(&path_a, MergeMode::Ff, cx)))))
            .child(act("w8-wt-squash", t(cx, "w8.wt.squash"), ButtonKind::Secondary, can_merge, cx).when(can_merge, |b| b.on_click(cx.listener(move |this, _, _, cx| this.merge(&path_b, MergeMode::Squash, cx)))))
            .child(act("w8-wt-files", t(cx, if files_open { "w8.wt.files.hide" } else { "w8.wt.files.show" }), ButtonKind::Ghost, can_files, cx).when(can_files, |b| b.on_click(cx.listener(move |this, _, _, cx| this.toggle_files(&path_d, cx)))))
            .child(div().flex_1())
            .child(act("w8-wt-remove", t(cx, "w8.wt.remove"), ButtonKind::Ghost, can_remove, cx).when(can_remove, |b| b.text_color(th.error).on_click(cx.listener(move |this, _, _, cx| this.remove(&path_c, cx)))));
        div()
            .id(("w8-wt-row", ix))
            .flex()
            .flex_col()
            .flex_none()
            .gap(Space::XS)
            .p(Space::MD)
            .rounded(crate::ui::shape::radius(crate::ui::shape::Corner::Control, cx))
            .bg(th.fill)
            .child(div().flex().items_center().gap(Space::SM).child(kit::icon(Icon::Branch, Tone::Tertiary, cx)).child(kit::strong(SharedString::from(r.name().to_owned()), Tone::Primary, cx).flex_1().min_w_0().truncate()).children(busy_here.then(|| kit::icon(Icon::Working, Tone::Status(Status::Working), cx))).child(state))
            .child(kit::caption(SharedString::from(r.path.clone()), cx).truncate())
            .children(stats.map(|s| kit::caption(s, cx)))
            .children(merged.map(|b| kit::caption(t_args(cx, "w8.wt.mergedInto", &[("base", b)]), cx)))
            .children((!why.is_empty()).then(|| kit::caption(SharedString::from(why.join(", ")), cx)))
            .child(buttons)
            .children(files_open.then(|| self.files_list(cx)))
            .into_any_element()
    }

    fn note_line(&self, n: &Note, cx: &mut Context<Self>) -> AnyElement {
        let (icon, tone, text): (Icon, Tone, SharedString) = match n {
            Note::Merged { branch, hash } => (Icon::Done, Tone::Status(Status::Done), t_args(cx, "w8.wt.merged", &[("branch", branch.clone()), ("sha", hash.chars().take(7).collect())])),
            Note::Removed(count) => (Icon::Done, Tone::Status(Status::Done), t_args(cx, "w8.wt.removed", &[("count", count.to_string())])),
            Note::Skipped(codes) => {
                let list = codes.iter().map(|c| t(cx, reason_key(c)).to_string()).collect::<Vec<_>>().join(", ");
                (Icon::Error, Tone::Status(Status::Error), t_args(cx, "w8.wt.skipped", &[("why", list)]))
            }
            Note::Created { branch } => (Icon::Done, Tone::Status(Status::Done), t_args(cx, "w8.wt.new.done", &[("branch", branch.clone())])),
            Note::Suggested { path, existed } => (Icon::Done, Tone::Status(Status::Done), t_args(cx, if *existed { "w8.wt.cfg.existed" } else { "w8.wt.cfg.written" }, &[("path", path.clone())])),
            Note::Approved(n) => (Icon::Done, Tone::Status(Status::Done), t_args(cx, "w8.wt.cfg.approvedN", &[("count", n.to_string())])),
            Note::Cleanup { path, error } => Self::cleanup_note(path, error, cx),
            Note::Failed(e) => (Icon::Error, Tone::Status(Status::Error), SharedString::from(format!("{} {}", t(cx, data::error_key(&e.code)), e.detail.clone().unwrap_or_default()))),
        };
        div()
            .flex()
            .items_start()
            .gap(Space::SM)
            .px(Space::SM)
            .child(kit::icon(icon, tone, cx).flex_none())
            .child(div().flex_1().min_w_0().child(kit::body(text, cx)))
            .child(kit::icon_button("w8-wt-note-x", Icon::Close, cx).on_click(cx.listener(|this, _, _, cx| this.dismiss_note(cx))))
            .into_any_element()
    }
}
