use super::view::SettingsView;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::vm::restore::{self, Applied};
use crate::vm::restore_undo as undo;
use crate::vm::prefs_store;
use gpui::{AppContext, Context, Div, prelude::*};

impl SettingsView {
    pub fn undo_available(&self) -> bool {
        self.restore.undo.is_some()
    }

    pub fn refresh_undo(&mut self, cx: &mut Context<Self>) {
        let Some(dir) = prefs_store::dir(cx) else { return };
        cx.spawn(async move |this, cx| {
            let found = cx.background_spawn(async move { undo::latest(&dir) }).await;
            let _ = this.update(cx, |v, cx| {
                v.restore.undo = found;
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn finish_restore(&mut self, applied: Applied, cx: &mut Context<Self>) {
        let dir = prefs_store::dir(cx);
        let before = prefs_store::try_get(cx).cloned();
        cx.spawn(async move |this, cx| {
            let wanted = dir.is_some();
            let saved = match (dir, before) {
                (Some(dir), Some(prefs)) => cx.background_spawn(async move { undo::snapshot(&dir, &prefs, undo::stamp_now()).ok() }).await,
                _ => None,
            };
            let _ = this.update(cx, |v, cx| {
                prefs_store::update(cx, |prefs| {
                    restore::apply_local(prefs, &applied.local);
                });
                cx.refresh_windows();
                v.restore.applying = false;
                v.restore.preview = None;
                v.restore.selected.clear();
                v.restore.relaunch = true;
                if saved.is_some() {
                    v.restore.undo = saved;
                } else if wanted {
                    v.restore.failure = Some("w6.restore.err.noUndo");
                }
                v.note = Some("w6.restore.done");
                cx.notify();
            });
        })
        .detach();
    }

    pub fn undo_restore(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.restore.undo.clone() else { return };
        if self.restore.undoing || self.restore.applying {
            return;
        }
        self.restore.undoing = true;
        self.restore.failure = None;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let p2 = path.clone();
            let prev = cx.background_spawn(async move { undo::read(&p2) }).await;
            let Some(prev) = prev else {
                let _ = this.update(cx, |v, cx| {
                    v.restore.undoing = false;
                    v.restore.failure = Some("w6.restore.err.undo");
                    cx.notify();
                });
                return;
            };
            let dir = this
                .update(cx, |v, cx| {
                    prefs_store::update(cx, |p| *p = prev);
                    cx.refresh_windows();
                    v.note = Some("w6.restore.undone");
                    prefs_store::dir(cx)
                })
                .ok()
                .flatten();
            let next = cx
                .background_spawn(async move {
                    let _ = std::fs::remove_file(&path);
                    dir.and_then(|d| undo::latest(&d))
                })
                .await;
            let _ = this.update(cx, |v, cx| {
                v.restore.undoing = false;
                v.restore.undo = next;
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn undo_row(&self, cx: &mut Context<Self>) -> Option<Div> {
        self.restore.undo.as_ref()?;
        let busy = self.restore.undoing || self.restore.applying || self.restore.picking;
        let go = kit::button("settings-backup-undo", Some(Icon::Undo), t(cx, "w6.restore.undo"), ButtonKind::Secondary, !busy, cx).on_click(cx.listener(|this, _, _, cx| this.undo_restore(cx)));
        Some(kit::setting_row(t(cx, "w6.restore.undoTitle"), Some(t(cx, "w6.restore.undoHint")), go, cx))
    }
}
