use super::actions::error_note;
use super::model::{Confirm, Note};
use super::view::ChangesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::Space;
use crate::vm::git::GitError;
use crate::vm::git_flow::{CANCELLED, CommitReq, MOVED};
use crate::vm::secret_guard::{SecretHit, group_hits, kind_key, later_notice, without_path};
use crate::vm::secret_staged::SCAN_FAILED;
use gpui::{AnyElement, AppContext, Context, IntoElement, MouseButton, SharedString, div, prelude::*};
use std::sync::atomic::Ordering;
use std::time::Instant;

impl ChangesView {
    pub(super) fn scan_then_commit(&mut self, req: CommitReq, cx: &mut Context<Self>) {
        let cancel = self.begin_commit();
        let (git, repo, stop) = (self.deps.git.clone(), self.repo.clone(), cancel.clone());
        self.state.busy = true;
        let start = Instant::now();
        let task = cx.background_spawn(async move { git.scan_staged(&repo, &stop) });
        cx.spawn(async move |this, cx| {
            let found = task.await;
            let _ = this.update(cx, |v, cx| {
                v.state.busy = false;
                if later_notice(start.elapsed().as_millis() as u64) {
                    v.state.note = Some(Note::Key("secretGuard.scanned"));
                }
                match found {
                    _ if cancel.load(Ordering::SeqCst) => {
                        v.end_commit();
                        v.state.note = Some(Note::Key(CANCELLED));
                    }
                    Ok(hits) if hits.is_empty() => v.commit_now(req, cx),
                    Ok(hits) => {
                        v.end_commit();
                        v.state.confirm = Some(Confirm::Secrets { req, hits });
                    }
                    Err(_) => {
                        v.end_commit();
                        v.state.note = Some(Note::Key(SCAN_FAILED));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn unstage_secret(&mut self, path: &str, cx: &mut Context<Self>) {
        if self.state.busy {
            return;
        }
        let Some(Confirm::Secrets { req, .. }) = &self.state.confirm else { return };
        let (seen, path) = (req.seen.clone(), path.to_owned());
        let paths = self.state.change(&path).map(|f| f.paths()).unwrap_or_else(|| vec![path.clone()]);
        let (git, repo) = (self.deps.git.clone(), self.repo.clone());
        self.state.busy = true;
        let task = cx.background_spawn(async move {
            if git.stamp(&repo)? != seen {
                return Err(GitError::Blocked(MOVED));
            }
            git.unstage(&repo, &paths)?;
            git.stamp(&repo)
        });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |v, cx| {
                v.state.busy = false;
                v.state.flow.settling = true;
                match (res, v.state.confirm.take()) {
                    (Ok(stamp), Some(Confirm::Secrets { mut req, hits })) => {
                        let left = without_path(&hits, &path);
                        req.seen = stamp;
                        v.state.confirm = (!left.is_empty()).then_some(Confirm::Secrets { req, hits: left });
                    }
                    (Err(e), _) => v.state.note = Some(error_note(&e, cx)),
                    (Ok(_), other) => v.state.confirm = other,
                }
                v.load(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn secret_layer(&self, hits: Vec<SecretHit>, cx: &mut Context<Self>) -> AnyElement {
        let mut body = div().flex().flex_col().gap(Space::MD).child(kit::body(t(cx, "secretGuard.body"), cx));
        for (i, f) in group_hits(&hits).into_iter().enumerate() {
            let path = f.path.clone();
            let mut block = div().flex().flex_col().gap(Space::XS).child(
                div()
                    .flex()
                    .items_center()
                    .gap(Space::SM)
                    .child(kit::icon(Icon::File, Tone::Secondary, cx))
                    .child(kit::truncate(SharedString::from(f.path.clone())).flex_1())
                    .child(
                        kit::button(("sec-unstage", i), Some(Icon::Minus), t(cx, "secretGuard.unstage"), ButtonKind::Ghost, true, cx)
                            .on_click(cx.listener(move |this, _, _, cx| this.unstage_secret(&path, cx))),
                    ),
            );
            for h in f.hits.iter().take(5) {
                block = block.child(
                    kit::caption(t_args(cx, "secretGuard.hit", &[("line", h.line.to_string()), ("kind", t(cx, &kind_key(h.kind)).to_string()), ("masked", h.masked.clone())]), cx)
                        .pl(Space::XL),
                );
            }
            body = body.child(block);
        }
        let footer = kit::button_row()
            .child(div().flex_1())
            .child(kit::button("sec-cancel", None, t(cx, "changes.cancel"), ButtonKind::Primary, true, cx).on_click(cx.listener(|this, _, _, cx| this.cancel_pending(cx))))
            .child(kit::button("sec-proceed", None, t(cx, "secretGuard.proceed"), ButtonKind::Danger, true, cx).on_click(cx.listener(|this, _, _, cx| this.confirm_pending(cx))));
        let dialog = kit::dialog(Icon::Error, t(cx, "secretGuard.title"), body, footer, cx).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        kit::scrim(cx)
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.cancel_pending(cx)))
            .child(dialog)
            .into_any_element()
    }
}
