use super::view::{ChangesView, OpenLogFn};
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit;
use gpui::{AnyElement, AppContext, Context, prelude::*};
use std::ffi::OsStr;
use std::path::Path;
use std::sync::Arc;

pub type CodexProbe = Arc<dyn Fn() -> bool + Send + Sync>;

pub struct ReviewHook {
    open: OpenLogFn,
    probe: CodexProbe,
    codex: Option<bool>,
}

pub fn codex_found(path: Option<&OsStr>, windows: bool, is_file: impl Fn(&Path) -> bool) -> bool {
    if !windows {
        return true;
    }
    path.is_some_and(|p| std::env::split_paths(p).any(|dir| ["exe", "cmd", "bat", "ps1"].iter().any(|ext| is_file(&dir.join(format!("codex.{ext}"))))))
}

pub fn system_codex_probe() -> CodexProbe {
    Arc::new(|| codex_found(std::env::var_os("PATH").as_deref(), cfg!(windows), |p| p.is_file()))
}

pub fn review_block(changes: usize) -> Option<&'static str> {
    (changes == 0).then_some("changes.review.noChanges")
}

pub fn review_tip(changes: usize, codex: Option<bool>) -> &'static str {
    review_block(changes).unwrap_or(if codex == Some(false) { "changes.review.noCodex" } else { "pane.review" })
}

impl ChangesView {
    pub fn set_review(&mut self, open: OpenLogFn, probe: CodexProbe, cx: &mut Context<Self>) {
        self.review = Some(ReviewHook { open, probe, codex: None });
        self.probe_codex(cx);
    }

    pub(super) fn probe_codex(&mut self, cx: &mut Context<Self>) {
        let Some(probe) = self.review.as_ref().map(|r| r.probe.clone()) else { return };
        let task = cx.background_spawn(async move { probe() });
        cx.spawn(async move |this, cx| {
            let found = task.await;
            let _ = this.update(cx, |v, cx| {
                if let Some(r) = v.review.as_mut() {
                    r.codex = Some(found);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn review_reason(&self) -> Option<&'static str> {
        review_block(self.state.files.len())
    }

    pub fn review_hint(&self) -> &'static str {
        review_tip(self.state.files.len(), self.review.as_ref().and_then(|r| r.codex))
    }

    pub fn review_now(&mut self, cx: &mut Context<Self>) {
        if self.review_reason().is_some() {
            return;
        }
        if let Some(open) = self.review.as_ref().map(|r| r.open.clone()) {
            open(&self.repo, cx);
        }
    }

    pub(super) fn review_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.review.as_ref()?;
        let reason = self.review_reason();
        let button = kit::button_sized("chg-review", Some(Icon::Codex), "", kit::ButtonKind::Ghost, kit::ButtonSize::Xs, reason.is_none(), cx)
            .debug_selector(|| "chg-review".into())
            .tooltip(kit::tip(t(cx, self.review_hint())));
        let button = if reason.is_none() { button.on_click(cx.listener(|this, _, _, cx| this.review_now(cx))) } else { button };
        Some(button.into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::path::PathBuf;

    #[test]
    fn review_is_blocked_only_without_changes_and_warns_about_a_missing_codex() {
        assert_eq!(review_block(0), Some("changes.review.noChanges"));
        assert_eq!(review_block(2), None);
        assert_eq!(review_tip(0, Some(false)), "changes.review.noChanges");
        assert_eq!(review_tip(2, Some(false)), "changes.review.noCodex");
        assert_eq!(review_tip(2, Some(true)), "pane.review");
        assert_eq!(review_tip(2, None), "pane.review");
    }

    #[test]
    fn codex_is_looked_up_on_path_only_on_windows() {
        let dirs: OsString = std::env::join_paths([PathBuf::from("a"), PathBuf::from("b")]).expect("path");
        let shim = PathBuf::from("b").join("codex.cmd");
        assert!(codex_found(Some(&dirs), true, |p| p == shim));
        assert!(!codex_found(Some(&dirs), true, |_| false));
        assert!(!codex_found(None, true, |_| true));
        assert!(codex_found(None, false, |_| false));
    }
}
