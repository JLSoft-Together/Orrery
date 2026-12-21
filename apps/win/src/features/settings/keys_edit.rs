use super::pages::{Flat, ShortcutItem};
use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::kit::{CaptureModel, CaptureOutcome, CaptureState, KeyInput};
use crate::vm::prefs_store;
use core_vm::shortcuts::{Bindings, ReservedReason};
use gpui::{App, Context, FocusHandle, Focusable, ScrollStrategy, UniformListScrollHandle, Window};
use std::rc::Rc;

pub type ItemsFn = Rc<dyn Fn(&App) -> Vec<ShortcutItem>>;
pub type ConflictFn = Rc<dyn Fn(&str, &[String], &App) -> Option<String>>;

#[derive(Clone)]
pub struct KeyHost {
    pub mac: bool,
    pub items: ItemsFn,
    pub conflict: ConflictFn,
    pub apply: Rc<dyn Fn(&mut App)>,
}

pub struct KeyEdit {
    pub(super) host: Option<KeyHost>,
    pub(super) editing: Option<String>,
    pub(super) model: CaptureModel,
    pub(super) focus: FocusHandle,
    pub(super) scroll: UniformListScrollHandle,
}

impl KeyEdit {
    pub fn new(cx: &mut Context<SettingsView>) -> KeyEdit {
        KeyEdit { host: None, editing: None, model: CaptureModel::new(false), focus: cx.focus_handle(), scroll: UniformListScrollHandle::new() }
    }
}

pub fn blocked_key(reason: ReservedReason) -> &'static str {
    match reason {
        ReservedReason::Incomplete => "keys.blocked.incomplete",
        ReservedReason::NoModifier => "keys.blocked.noModifier",
        ReservedReason::Terminal => "keys.blocked.terminal",
        ReservedReason::System => "keys.blocked.system",
    }
}

fn saved(cx: &App) -> Bindings {
    Bindings::load(prefs_store::try_get(cx).and_then(|p| p.shortcuts.as_deref()))
}

impl SettingsView {
    pub fn set_key_host(&mut self, host: KeyHost, cx: &mut Context<Self>) {
        self.shortcuts = (host.items)(cx);
        self.keys.host = Some(host);
        cx.notify();
    }

    pub fn key_editing(&self) -> Option<&str> {
        self.keys.editing.as_deref()
    }

    pub fn key_model(&self) -> &CaptureModel {
        &self.keys.model
    }

    pub(super) fn key_message(&self, cx: &App) -> Option<String> {
        match &self.keys.model.state {
            CaptureState::Conflict { with, .. } => Some(t_args(cx, "keys.conflict", &[("name", t(cx, with).to_string())]).to_string()),
            CaptureState::Blocked { reason, .. } => Some(t(cx, blocked_key(*reason)).to_string()),
            _ => None,
        }
    }

    pub fn start_key_edit(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(host) = &self.keys.host else { return };
        self.keys.model = CaptureModel::new(host.mac);
        self.keys.model.start();
        self.keys.editing = Some(id.to_owned());
        self.scroll_to_key_row(id);
        window.focus(&self.keys.focus, cx);
        cx.notify();
    }

    pub fn key_row_ix(&self, id: &str) -> Option<usize> {
        let n = self.shortcuts.iter().position(|r| r.id.as_deref() == Some(id))?;
        self.shortcut_flat().iter().position(|f| *f == Flat::Item(n))
    }

    fn scroll_to_key_row(&self, id: &str) {
        if let Some(ix) = self.key_row_ix(id) {
            self.keys.scroll.scroll_to_item(ix, ScrollStrategy::Nearest);
        }
    }

    pub fn restart_key_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.keys.editing.clone() {
            self.start_key_edit(&id, window, cx);
        }
    }

    pub(super) fn dismiss_key_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.keys.editing.take().is_none() {
            return false;
        }
        self.keys.model.cancel();
        let h = self.focus_handle(cx);
        window.focus(&h, cx);
        cx.notify();
        true
    }

    pub(super) fn drop_key_edit(&mut self) {
        self.keys.editing = None;
        self.keys.model.cancel();
    }

    pub fn feed_key(&mut self, input: &KeyInput, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(host), Some(id)) = (self.keys.host.clone(), self.keys.editing.clone()) else { return };
        let outcome = {
            let app: &App = cx;
            self.keys.model.feed(input, &|keys| (host.conflict)(&id, keys, app))
        };
        match outcome {
            CaptureOutcome::Cancelled => {
                self.dismiss_key_edit(window, cx);
            }
            CaptureOutcome::Captured(keys) => {
                let mut b = saved(cx);
                if b.set_binding(&id, &keys, host.mac).ok {
                    self.store_keys(b, &host, cx);
                }
                self.dismiss_key_edit(window, cx);
            }
            _ => cx.notify(),
        }
    }

    pub fn reset_key(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(host) = self.keys.host.clone() else { return };
        let mut b = saved(cx);
        b.reset_binding(id);
        self.store_keys(b, &host, cx);
    }

    pub fn reset_all_keys(&mut self, cx: &mut Context<Self>) {
        let Some(host) = self.keys.host.clone() else { return };
        let mut b = saved(cx);
        b.reset_all();
        self.store_keys(b, &host, cx);
    }

    pub fn any_key_changed(&self) -> bool {
        self.shortcuts.iter().any(|s| s.changed)
    }

    fn store_keys(&mut self, b: Bindings, host: &KeyHost, cx: &mut Context<Self>) {
        let next = b.stored();
        prefs_store::update(cx, |p| p.shortcuts = next);
        (host.apply)(cx);
        self.shortcuts = (host.items)(cx);
        cx.notify();
    }
}
