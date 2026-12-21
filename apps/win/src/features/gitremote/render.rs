use super::data::{self, CiRun, MergeMethod, Pr, Tab, safe_url};
use super::view::{GitRemoteView, Note};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use crate::vm::status::Status;
use gpui::{AnyElement, App, Context, IntoElement, KeyDownEvent, MouseButton, Render, SharedString, Window, deferred, div, prelude::*};

pub(super) fn open_url(url: &str, cx: &mut App) {
    if safe_url(url) {
        cx.open_url(url);
    }
}

fn short(sha: &str) -> String {
    sha.chars().take(7).collect()
}

impl Render for GitRemoteView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.drawn = true;
        let focus = self.focus.get_or_insert_with(|| cx.focus_handle()).clone();
        if std::mem::take(&mut self.focus_pending) && self.tab.is_some() {
            window.focus(&focus, cx);
        }
        if self.branch.is_none() || self.pr.error().is_some_and(|e| data::quiet_code(&e.code)) {
            return div().into_any_element();
        }
        let th = theme(cx).clone();
        let ci_chip = self.ci().map(|ci| {
            let s = ci.state.status();
            kit::chip("w8-ci", Some(ci.state.icon()), t(cx, ci.state.key()), cx)
                .debug_selector(|| "w8-ci".to_owned())
                .text_color(s.color(&th))
                .tooltip(kit::tip(t(cx, "w8.ci.tip")))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.toggle(Tab::Pr, cx)))
        });
        let label = match self.pr() {
            Some(pr) => t_args(cx, "w8.pr.chipN", &[("number", pr.number.to_string())]),
            None => t(cx, "w8.pr.chip"),
        };
        let pr_chip = kit::chip("w8-pr", Some(Icon::Branch), label, cx).debug_selector(|| "w8-pr".to_owned()).cursor_pointer().when(self.tab == Some(Tab::Pr), |c| c.bg(th.fill_strong)).on_click(cx.listener(|this, _, _, cx| this.toggle(Tab::Pr, cx)));
        let issues = kit::icon_button("w8-issues", Icon::List, cx).tooltip(kit::tip(t(cx, "w8.issues.title"))).on_click(cx.listener(|this, _, _, cx| this.toggle(Tab::Issues, cx)));
        div().relative().flex().flex_none().items_center().gap(Space::SM).children(ci_chip).child(pr_chip).child(issues).children(self.panel(&focus, cx)).into_any_element()
    }
}

impl GitRemoteView {
    fn panel(&self, focus: &gpui::FocusHandle, cx: &mut Context<Self>) -> Option<AnyElement> {
        let tab = self.tab?;
        let tabs = kit::segmented(cx)
            .child(kit::segment("w8-tab-pr", t(cx, "w8.tab.pr"), tab == Tab::Pr, cx).on_click(cx.listener(|this, _, _, cx| this.show_tab(Tab::Pr, cx))))
            .child(kit::segment("w8-tab-issues", t(cx, "w8.tab.issues"), tab == Tab::Issues, cx).on_click(cx.listener(|this, _, _, cx| this.show_tab(Tab::Issues, cx))));
        let body = match tab {
            Tab::Pr => self.pr_tab(cx),
            Tab::Issues => self.issues_tab(cx),
        };
        let panel = kit::popover(cx)
            .id("w8-panel")
            .absolute()
            .top(Size::CHIP + Space::SM)
            .right(Size::NONE)
            .w(Size::TOAST_W)
            .max_h(Size::PALETTE_LIST * 1.6)
            .gap(Space::SM)
            .occlude()
            .track_focus(focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    cx.stop_propagation();
                    this.close(cx);
                }
            }))
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close(cx)))
            .child(div().flex().items_center().gap(Space::SM).px(Space::SM).child(tabs).child(div().flex_1()).child(kit::icon_button("w8-reload", Icon::Refresh, cx).tooltip(kit::tip(t(cx, "w8.reload"))).on_click(cx.listener(|this, _, _, cx| this.refresh_tab(cx)))))
            .child(body);
        Some(deferred(panel).with_priority(1).into_any_element())
    }

    fn show_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        if self.tab != Some(tab) {
            self.toggle(tab, cx);
        }
    }

    fn refresh_tab(&mut self, cx: &mut Context<Self>) {
        match self.tab {
            Some(Tab::Issues) => self.load_issues(cx),
            _ => self.reload(cx),
        }
    }

    pub(super) fn error_line(&self, code: &str, detail: Option<&str>, cx: &App) -> AnyElement {
        let text = match detail {
            Some(d) => SharedString::from(format!("{} {}", t(cx, data::error_key(code)), d.lines().take(2).collect::<Vec<_>>().join(" "))),
            None => t(cx, data::error_key(code)),
        };
        div().flex().items_start().gap(Space::SM).p(Space::SM).child(kit::icon(Icon::Error, Tone::Status(Status::Error), cx).flex_none()).child(div().flex_1().min_w_0().child(kit::body(text, cx))).into_any_element()
    }

    fn pr_tab(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(f) = &self.create {
            return self.create_view(f, cx);
        }
        if let Some(l) = &self.log {
            return self.log_view(l, cx);
        }
        if let Some(e) = self.pr.error() {
            return self.error_line(&e.code, e.detail.as_deref(), cx);
        }
        match self.pr() {
            Some(pr) => self.pr_body(pr, cx),
            None if self.pr.loading() => kit::caption(t(cx, "w8.loading"), cx).p(Space::SM).into_any_element(),
            None => self.no_pr(cx),
        }
    }

    fn pr_body(&self, pr: &Pr, cx: &mut Context<Self>) -> AnyElement {
        let gate = data::merge_gate(pr);
        let url = pr.url.clone();
        let head = div()
            .flex()
            .flex_col()
            .gap(Space::XS)
            .px(Space::SM)
            .child(div().flex().items_center().gap(Space::SM).child(kit::tag(format!("#{}", pr.number), cx)).child(kit::strong(SharedString::from(pr.title.clone()), Tone::Primary, cx).flex_1().min_w_0().truncate()))
            .child(kit::caption(t_args(cx, "w8.pr.branches", &[("head", pr.head.clone()), ("base", pr.base.clone())]), cx))
            .child(kit::status_label(gate.status(), t(cx, gate.key()), cx));
        let runs: Vec<AnyElement> = self.ci().map(|ci| ci.runs.iter().take(12).enumerate().map(|(i, r)| self.run_row(i, r, cx)).collect()).unwrap_or_default();
        let ci = self.ci().map(|ci| kit::menu_section(t_args(cx, "w8.ci.head", &[("state", t(cx, ci.state.key()).to_string())]), cx));
        let actions = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .px(Space::SM)
            .child(kit::button("w8-open-pr", Some(Icon::Link), t(cx, "w8.open"), ButtonKind::Secondary, true, cx).on_click(cx.listener(move |_, _, _, cx| open_url(&url, cx))))
            .child(div().flex_1())
            .children(self.can_delete_branch().then(|| kit::button("w8-del-branch", Some(Icon::Trash), t(cx, "w8.pr.delBranch"), ButtonKind::Danger, true, cx).on_click(cx.listener(|this, _, _, cx| this.delete_branch(cx)))))
            .child(kit::button("w8-merge", Some(Icon::Commit), t(cx, "w8.pr.merge"), ButtonKind::Primary, self.can_merge(), cx).debug_selector(|| "w8-merge".to_owned()).when(self.can_merge(), |b| b.on_click(cx.listener(|this, _, _, cx| this.merge(cx)))));
        div()
            .flex()
            .flex_col()
            .gap(Space::SM)
            .child(head)
            .children(ci)
            .child(div().id("w8-runs").flex().flex_col().max_h(Size::PALETTE_LIST / 2.0).overflow_y_scroll().children(runs))
            .child(kit::menu_section(t(cx, "w8.pr.mergeHead"), cx))
            .child(self.method_row(cx))
            .child(self.delete_row(cx))
            .child(actions)
            .children(self.note.as_ref().map(|n| self.note_line(n, cx)))
            .into_any_element()
    }

    fn run_row(&self, ix: usize, r: &CiRun, cx: &mut Context<Self>) -> AnyElement {
        let s = r.state.status();
        let url = r.url.clone();
        let label = div()
            .id(("w8-run-label", ix))
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap(Space::SM)
            .when(url.is_some(), |d| d.cursor_pointer().on_click(cx.listener(move |_, _, _, cx| open_url(url.as_deref().unwrap_or_default(), cx))))
            .child(kit::status_icon(s, cx).flex_none())
            .child(kit::body(SharedString::from(r.name.clone()), cx).flex_1().min_w_0().truncate());
        div()
            .id(("w8-run", ix))
            .flex()
            .items_center()
            .gap(Space::SM)
            .px(Space::SM)
            .py(Space::XXS)
            .rounded(crate::ui::shape::radius(crate::ui::shape::Corner::Control, cx))
            .hover(|s| s.bg(theme(cx).fill))
            .child(label)
            .child(kit::caption(t(cx, r.state.key()), cx).flex_none())
            .children(r.job_id.map(|_| kit::icon_button(("w8-run-log", ix), Icon::Terminal, cx).tooltip(kit::tip(t(cx, "w8.log.open"))).on_click(cx.listener(move |this, _, _, cx| this.open_log(ix, cx)))))
            .into_any_element()
    }

    fn method_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut seg = kit::segmented(cx);
        for (i, m) in MergeMethod::ALL.into_iter().enumerate() {
            seg = seg.child(kit::segment(("w8-method", i), t(cx, m.key()), self.method == m, cx).on_click(cx.listener(move |this, _, _, cx| this.set_method(m, cx))));
        }
        div().flex().px(Space::SM).child(seg).into_any_element()
    }

    fn delete_row(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("w8-delete-branch")
            .flex()
            .items_center()
            .gap(Space::SM)
            .px(Space::SM)
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.toggle_delete_branch(cx)))
            .child(kit::checkbox("w8-delete-check", self.delete_branch, true, cx))
            .child(kit::body(t(cx, "w8.pr.deleteBranch"), cx))
            .into_any_element()
    }

    fn note_line(&self, n: &Note, cx: &mut Context<Self>) -> AnyElement {
        let (icon, tone, text): (Icon, Tone, SharedString) = match n {
            Note::Merged { sha, branch_kept } => {
                let base = t_args(cx, "w8.pr.merged", &[("sha", sha.as_deref().map(short).unwrap_or_default())]);
                let text = if *branch_kept { SharedString::from(format!("{base} {}", t(cx, "w8.pr.branchKept"))) } else { base };
                (Icon::Done, Tone::Status(Status::Done), text)
            }
            Note::BranchDeleted(b) => (Icon::Done, Tone::Status(Status::Done), t_args(cx, "w8.pr.branchDeleted", &[("branch", b.clone())])),
            Note::Failed(e) => (Icon::Error, Tone::Status(Status::Error), SharedString::from(format!("{} {}", t(cx, data::error_key(&e.code)), e.detail.clone().unwrap_or_default()))),
        };
        div()
            .flex()
            .items_start()
            .gap(Space::SM)
            .px(Space::SM)
            .child(kit::icon(icon, tone, cx).flex_none())
            .child(div().flex_1().min_w_0().child(kit::body(text, cx)))
            .child(kit::icon_button("w8-note-x", Icon::Close, cx).on_click(cx.listener(|this, _, _, cx| this.dismiss_note(cx))))
            .into_any_element()
    }
}
