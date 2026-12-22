use super::edit_model::EditNote;
use super::view::FilesView;
use crate::vm::prefs_store;
use gpui::{App, Context};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Trigger {
    Delay,
    Blur,
    Window,
}

fn accepts(mode: &str, trigger: Trigger) -> bool {
    matches!((mode, trigger), ("afterDelay", Trigger::Delay) | ("onFocusChange", Trigger::Blur | Trigger::Window) | ("onWindowChange", Trigger::Window))
}

pub(super) fn is_on(mode: &str) -> bool {
    mode != "off"
}

fn mode(cx: &App) -> &'static str {
    prefs_store::try_get(cx).map_or("off", |p| p.choice("autoSave"))
}

fn delay(cx: &App) -> Duration {
    Duration::from_millis(prefs_store::try_get(cx).map_or(1000, |p| p.count("autoSaveDelay")))
}

impl FilesView {
    pub fn autosave_armed(&self) -> bool {
        self.edit.as_ref().is_some_and(|e| e.autosave.is_set())
    }

    pub(super) fn arm_autosave(&mut self, cx: &mut Context<Self>) {
        let (on, after) = (accepts(mode(cx), Trigger::Delay), delay(cx));
        let enabled = is_on(mode(cx));
        let Some(e) = self.edit.as_mut() else { return };
        if let Some(trigger) = e.pending_trigger.filter(|_| enabled && e.session.is_dirty()) {
            e.autosave.set(cx, after, move |v: &mut FilesView, cx| v.autosave(trigger, cx));
            return;
        }
        e.pending_trigger = None;
        if on && e.session.is_dirty() {
            e.autosave.set(cx, after, |v: &mut FilesView, cx| v.autosave(Trigger::Delay, cx));
        } else {
            e.autosave.cancel();
        }
    }

    pub(super) fn autosave(&mut self, trigger: Trigger, cx: &mut Context<Self>) {
        if !accepts(mode(cx), trigger) {
            return;
        }
        let after = delay(cx);
        let Some(e) = self.edit.as_mut() else { return };
        if e.session.is_dirty() && e.editor.read(cx).is_composing() {
            e.pending_trigger = Some(trigger);
            e.autosave.set(cx, after, move |v: &mut FilesView, cx| v.autosave(trigger, cx));
            return;
        }
        e.pending_trigger = None;
        let held = matches!(e.note, Some(EditNote::Conflict(_) | EditNote::Gone)) || e.blocked || e.confirm.is_some() || e.leave.is_some() || e.waiting.is_some();
        let busy = trigger != Trigger::Delay && !e.retried_busy && matches!(e.note, Some(EditNote::Failed("files.edit.err.busy")));
        if held || (e.session.failed && !busy) || e.session.saving.is_some() || !e.session.is_dirty() {
            return;
        }
        e.retried_busy |= busy;
        self.save_with(true, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_mode_answers_only_its_own_trigger() {
        for t in [Trigger::Delay, Trigger::Blur, Trigger::Window] {
            assert!(!accepts("off", t));
            assert_eq!(accepts("afterDelay", t), t == Trigger::Delay);
            assert_eq!(accepts("onFocusChange", t), t != Trigger::Delay);
            assert_eq!(accepts("onWindowChange", t), t == Trigger::Window);
        }
    }
}
