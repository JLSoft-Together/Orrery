use super::model::{Confirm, Note};
use super::view::ChangesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::Space;
use crate::vm::git::GitDiffSide;
use crate::vm::secret_guard::{SecretHit, group_hits, kind_key, later_notice, scan_diff, without_path};
use gpui::{AnyElement, AppContext, Context, IntoElement, MouseButton, SharedString, div, prelude::*};
use std::time::Instant;

pub fn staged_patch(parts: &[(String, String)]) -> String {
    let mut out = String::new();
    for (path, diff) in parts {
        if !diff.starts_with("diff --git ") {
            out.push_str(&format!("diff --git a/{path} b/{path}\n"));
        }
        out.push_str(diff);
        if !diff.ends_with('\n') {
            out.push('\n');
        }
    }
    out
}

impl ChangesView {
    pub(super) fn scan_then_commit(&mut self, message: String, cx: &mut Context<Self>) {
        if self.state.busy {
            return;
        }
        let staged: Vec<_> = self.state.files.iter().filter(|f| f.staged).cloned().collect();
        let (git, repo) = (self.deps.git.clone(), self.repo.clone());
        self.state.busy = true;
        let start = Instant::now();
        let task = cx.background_spawn(async move {
            let parts: Vec<(String, String)> = staged.iter().map(|f| (f.path.clone(), git.diff_side(&repo, f, GitDiffSide::Staged).unwrap_or_default())).collect();
            scan_diff(&staged_patch(&parts))
        });
        cx.spawn(async move |this, cx| {
            let hits = task.await;
            let _ = this.update(cx, |v, cx| {
                v.state.busy = false;
                if later_notice(start.elapsed().as_millis() as u64) {
                    v.state.note = Some(Note::Key("secretGuard.scanned"));
                }
                if hits.is_empty() {
                    v.commit_now(message, cx);
                } else {
                    v.state.confirm = Some(Confirm::Secrets { message, hits });
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn unstage_secret(&mut self, path: &str, cx: &mut Context<Self>) {
        let Some(Confirm::Secrets { message, hits }) = self.state.confirm.take() else { return };
        let left = without_path(&hits, path);
        if !left.is_empty() {
            self.state.confirm = Some(Confirm::Secrets { message, hits: left });
        }
        let paths = vec![path.to_owned()];
        let (git, repo) = (self.deps.git.clone(), self.repo.clone());
        cx.background_spawn(async move { git.unstage(&repo, &paths) }).detach();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staged_patch_adds_headers_so_hits_carry_the_path() {
        let parts = vec![
            ("a/.env".to_owned(), "@@ -0,0 +1 @@\n+TOKEN=ghp_A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6".to_owned()),
            ("b.rs".to_owned(), "diff --git a/b.rs b/b.rs\n@@ -1 +1 @@\n+let x = 1;\n".to_owned()),
        ];
        let p = staged_patch(&parts);
        assert!(p.starts_with("diff --git a/a/.env b/a/.env\n"));
        assert_eq!(p.matches("diff --git").count(), 2);
        let hits = scan_diff(&p);
        assert!(hits.iter().all(|h| h.path == "a/.env"));
        assert!(!hits.is_empty());
    }
}
