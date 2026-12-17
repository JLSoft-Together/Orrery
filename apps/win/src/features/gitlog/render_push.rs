use super::ops::error_text;
use super::push::PushDialog;
use super::push_model::{PushForm, SPOTS_SHOWN, account_note, problem_key};
use super::refs_model::short_ref;
use super::render_ops::{check_line, error_line, no_repeat, tabbed};
use super::view::LogView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Button, ButtonKind, Dialog, DialogSize, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use crate::vm::git_remote::{SecretStop, secret_kind_key};
use crate::vm::status::Status;
use gpui::{AnyElement, App, Context, FocusHandle, Focusable, SharedString, div, prelude::*};

fn warning(text: SharedString, cx: &App) -> AnyElement {
    div()
        .flex()
        .items_start()
        .gap(Space::SM)
        .child(kit::icon(Icon::Waiting, Tone::Status(Status::Waiting), cx).flex_none())
        .child(div().flex_1().min_w_0().child(kit::caption(text, cx)))
        .into_any_element()
}

pub(super) fn push_failure(f: &PushForm, cx: &App) -> Option<SharedString> {
    let e = f.failure.as_ref()?;
    let text = match e.code.as_str() {
        "non-ff" => t_args(cx, "log.push.nonFf", &[("name", f.target())]),
        "gone" => error_text(e, short_ref(&f.reference), cx),
        _ => error_text(e, &f.target(), cx),
    };
    if e.code != "auth" || f.gh.repo.is_none() {
        return Some(text);
    }
    let hint = t(cx, if f.gh.accounts.is_empty() { "log.push.authAdd" } else { "log.push.authOther" });
    Some(SharedString::from(format!("{text} {hint}")))
}

impl LogView {
    fn commit_list(&self, f: &PushForm, cx: &mut Context<Self>) -> AnyElement {
        if f.problem().is_some() {
            return div().into_any_element();
        }
        let Some(p) = f.shown() else {
            return match &f.preview {
                Some(Err(e)) if !f.loading => error_line(error_text(e, short_ref(&f.reference), cx), cx),
                _ => div().flex().flex_col().gap(Space::SM).child(kit::caption(t(cx, "log.push.loading"), cx)).child(kit::shimmer(3, cx)).into_any_element(),
            };
        };
        if f.current().is_none() {
            return div().flex().flex_col().gap(Space::SM).child(kit::caption(t(cx, "log.push.loading"), cx)).child(kit::shimmer(3, cx)).into_any_element();
        }
        if p.commits.is_empty() && p.exists {
            return kit::caption(t_args(cx, "log.push.nothing", &[("target", f.target()), ("local", p.local.clone())]), cx).into_any_element();
        }
        let th = theme(cx).clone();
        let mut list = div().flex().flex_col().gap(Space::XS);
        let mut title = div().flex().items_center().gap(Space::SM).child(kit::strong(t_args(cx, "log.push.outgoing", &[("count", p.commits.len().to_string())]), Tone::Primary, cx));
        if !p.exists {
            title = title.child(kit::tone_chip(Some(Icon::Plus), t_args(cx, "log.push.newBranch", &[("remote", p.remote.clone())]), Tone::Accent, cx));
        }
        list = list.child(title);
        let mut rows = div().id("log-push-commits").flex().flex_col().gap(Space::XS).max_h(Size::TREEMAP_H).overflow_y_scroll();
        for c in &p.commits {
            let hash = kit::mono(super::model::short_hash(&c.hash), Tone::Tertiary, cx).flex_none();
            rows = rows.child(div().flex().flex_none().items_center().gap(Space::MD).min_w_0().child(hash).child(kit::body(SharedString::from(c.subject.clone()), cx).flex_1().min_w_0().truncate().text_color(th.ink)));
        }
        list.child(rows)
            .children(p.more.then(|| kit::caption(t_args(cx, "log.push.more", &[("count", p.commits.len().to_string())]), cx)))
            .into_any_element()
    }

    fn account_block(&self, d: &PushDialog, cx: &mut Context<Self>) -> Option<AnyElement> {
        d.form.gh.repo.as_ref()?;
        let view = cx.entity();
        let manage = self.ops.manage.is_some().then(|| {
            Button::new("log-push-manage", t(cx, "log.push.manage"))
                .kind(ButtonKind::Ghost)
                .focus(d.stops.manage.clone())
                .disabled(d.form.busy)
                .on_click(move |_, cx| view.update(cx, |v, cx| v.manage_accounts(cx)))
        });
        let row = div().flex().items_center().gap(Space::MD).children(d.account.clone().map(|s| div().flex_1().min_w_0().child(s))).children(manage);
        let note = account_note(&d.form.gh).map(|n| warning(t_args(cx, n.key, &[("login", n.login), ("repo", n.repo)]), cx));
        let content = div().flex().flex_col().gap(Space::SM).child(row).children(d.form.saving.then(|| kit::caption(t(cx, "log.push.accountSaving"), cx))).children(note);
        Some(kit::field_group(t(cx, "log.push.account"), content, cx).into_any_element())
    }

    fn secrets_body(&self, f: &PushForm, stop: &SecretStop, cx: &mut Context<Self>) -> AnyElement {
        let title = if stop.scan_failed { t(cx, "log.push.secretsFailed") } else { t_args(cx, "log.push.secretsTitle", &[("count", stop.spots.len().to_string())]) };
        let mut body = div().flex().flex_col().gap(Space::SM).child(error_line(title, cx));
        for s in stop.spots.iter().take(SPOTS_SHOWN) {
            let kind = t(cx, &secret_kind_key(&s.kind)).to_string();
            let args = [("path", s.path.clone()), ("line", s.line.to_string()), ("kind", kind)];
            body = body.child(kit::body(t_args(cx, "log.push.secretsSpot", &args), cx));
        }
        let left = stop.spots.len().saturating_sub(SPOTS_SHOWN);
        let pinned = f.current().is_some_and(|p| !p.head.is_empty());
        body.children((left > 0).then(|| kit::caption(t_args(cx, "log.push.secretsMore", &[("count", left.to_string())]), cx)))
            .children((!pinned).then(|| kit::caption(t(cx, "log.push.secretsNoHead"), cx)))
            .into_any_element()
    }

    fn push_body(&self, d: &PushDialog, cx: &mut Context<Self>) -> AnyElement {
        let f = &d.form;
        let mut body = div().id("log-push-body").min_h_0().overflow_y_scroll().flex().flex_col().gap(Space::XL);
        if let Some(p) = f.shown() {
            body = body.child(kit::strong(t_args(cx, "log.push.route", &[("local", p.local.clone()), ("target", f.target())]), Tone::Primary, cx));
        }
        let mut fields = div().flex().gap(Space::XL);
        if let Some(s) = d.remote.clone() {
            fields = fields.child(div().flex_1().min_w_0().child(kit::field_group(t(cx, "log.push.remote"), s, cx)));
        }
        fields = fields.child(div().flex_1().min_w_0().child(kit::field_group(t(cx, "log.push.branch"), kit::field_box(cx).child(d.input.clone()), cx)));
        body = body.child(fields).children(f.problem().map(|p| error_line(t(cx, problem_key(p)), cx))).children(self.account_block(d, cx)).child(self.commit_list(f, cx));
        if f.shown().is_some() {
            let label = t_args(cx, "log.push.upstream", &[("target", f.target())]);
            body = body.child(check_line("log-push-upstream", f.set_upstream, f.busy, label, &d.stops.upstream, cx, |v, cx| v.toggle_push_upstream(cx)));
        }
        if let Some(cmd) = f.command() {
            let code = kit::mono(SharedString::from(cmd), Tone::Primary, cx).whitespace_normal();
            body = body.child(kit::field_group(t(cx, "log.push.command"), code, cx)).child(kit::caption(t(cx, "log.push.noForce"), cx));
        }
        body.children(push_failure(f, cx).map(|m| error_line(m, cx))).into_any_element()
    }

    fn push_stops(&self, d: &PushDialog, cx: &App) -> Vec<FocusHandle> {
        if d.form.blocked.is_some() {
            return vec![d.stops.back.clone(), d.stops.anyway.clone()];
        }
        let mut stops: Vec<FocusHandle> = d.remote.iter().map(|s| s.read(cx).focus_handle(cx)).collect();
        stops.push(d.input.read(cx).focus_handle(cx));
        stops.extend(d.account.iter().map(|s| s.read(cx).focus_handle(cx)));
        if d.form.gh.repo.is_some() && self.ops.manage.is_some() {
            stops.push(d.stops.manage.clone());
        }
        stops.extend([d.stops.upstream.clone(), d.stops.cancel.clone(), d.stops.push.clone()]);
        stops
    }

    pub(super) fn push_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let d = self.ops.push.as_ref()?;
        let f = &d.form;
        let (body, footer) = match &f.blocked {
            Some(stop) => {
                let (back, anyway) = (cx.entity(), cx.entity());
                let footer = kit::button_row()
                    .child(Button::new("log-push-back", t(cx, "log.push.secretsBack")).focus(d.stops.back.clone()).on_click(move |_, cx| back.update(cx, |v, cx| v.back_from_secrets(cx))))
                    .child(
                        Button::new("log-push-anyway", t(cx, "log.push.secretsAnyway"))
                            .kind(ButtonKind::Danger)
                            .focus(d.stops.anyway.clone())
                            .disabled(!f.can_push_anyway())
                            .on_click(move |_, cx| anyway.update(cx, |v, cx| v.submit_push_anyway(cx))),
                    );
                (self.secrets_body(f, stop, cx), footer)
            }
            None => {
                let (no, yes) = (cx.entity(), cx.entity());
                let n = f.current().map_or(0, |p| p.commits.len());
                let label = match (f.busy, f.scanning) {
                    (true, true) => t(cx, "log.push.scanning"),
                    (true, false) => t(cx, "log.push.pushing"),
                    _ if n > 0 => t_args(cx, "log.push.actionCount", &[("count", n.to_string())]),
                    _ => t(cx, "log.push.action"),
                };
                let footer = kit::button_row()
                    .child(Button::new("log-push-cancel", t(cx, "log.branches.cancel")).focus(d.stops.cancel.clone()).disabled(f.busy).on_click(move |_, cx| no.update(cx, |v, cx| v.close_push(cx))))
                    .child(div().debug_selector(|| "log-push-go".into()).child(
                        Button::new("log-push-go", label)
                            .kind(ButtonKind::Primary)
                            .icon(Icon::Upload)
                            .focus(d.stops.push.clone())
                            .disabled(!f.busy && !f.can_push())
                            .loading(f.busy)
                            .on_click(move |_, cx| yes.update(cx, |v, cx| v.submit_push(cx))),
                    ));
                (self.push_body(d, cx), footer)
            }
        };
        let (view, stops) = (cx.entity(), self.push_stops(d, cx));
        let dialog = Dialog::new("log-push", Icon::Upload, t(cx, "log.push.title"), tabbed(body, &stops), no_repeat(tabbed(footer, &stops)))
            .size(DialogSize::Md)
            .danger(f.blocked.is_some())
            .busy(f.busy)
            .focus(d.focus.clone(), stops)
            .on_close(move |_, cx| view.update(cx, |v, cx| v.close_push(cx)));
        Some(dialog.into_any_element())
    }
}
