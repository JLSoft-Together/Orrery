use super::root::Root;
use super::toasts::NOTE_TOAST_ID;
use crate::features::workspace::layout::{Layout, TabId, TabKind};
use crate::ui::i18n::base_args;
use crate::vm::launch::LaunchAgent;
use crate::vm::prefs_store;
use core_vm::shortcuts::Bindings;
use core_vm::update::tips::{TipAction, TipsStore, parse_tip_state, tip_keys};
use gpui::{App, Context, Global, Window};
use std::collections::HashMap;

pub fn command_action(id: &str) -> Option<TipAction> {
    match id {
        "wsNew" => Some(TipAction::NewTab),
        "wsSplit" | "wsSplitRight" => Some(TipAction::Split),
        "wsClose" => Some(TipAction::ClosePane),
        "wsAttention" => Some(TipAction::Attention),
        _ => None,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shape {
    pub tabs: HashMap<TabId, bool>,
    pub groups: usize,
}

pub fn layout_action(before: &Shape, after: &Shape) -> Option<TipAction> {
    if before.tabs.is_empty() {
        return None;
    }
    let added: Vec<bool> = after.tabs.iter().filter(|(id, _)| !before.tabs.contains_key(id)).map(|(_, shell)| *shell).collect();
    let removed = before.tabs.keys().filter(|id| !after.tabs.contains_key(id)).count();
    let split = after.groups > before.groups;
    match (added.as_slice(), removed) {
        ([_], 0) if split => Some(TipAction::Split),
        ([true], 0) => Some(TipAction::NewTab),
        ([], 1) => Some(TipAction::ClosePane),
        ([], 0) if split => Some(TipAction::Split),
        _ => None,
    }
}

fn tip_name(action: TipAction) -> &'static str {
    match action {
        TipAction::NewTab => "tips.newTab",
        TipAction::Split => "tips.split",
        TipAction::ClosePane => "tips.closePane",
        TipAction::Tab => "tips.tab",
        TipAction::Attention => "tips.attention",
        TipAction::Focus => "tips.focus",
    }
}

struct Tips {
    store: TipsStore,
    shape: Shape,
    restores: u32,
}

impl Global for Tips {}

fn ensure(cx: &mut App) {
    if !cx.has_global::<Tips>() {
        let raw = prefs_store::try_get(cx).and_then(|p| p.tips_state.clone());
        cx.set_global(Tips { store: TipsStore::new(parse_tip_state(raw.as_deref())), shape: Shape::default(), restores: 0 });
    }
}

fn persist(cx: &mut App) {
    let Ok(json) = serde_json::to_string(&cx.global::<Tips>().store.state) else { return };
    prefs_store::update(cx, |p| p.tips_state = Some(json));
}

pub fn tip_text(action: TipAction, cx: &App) -> String {
    let bindings = Bindings::load(prefs_store::try_get(cx).and_then(|p| p.shortcuts.as_deref()));
    let keys = tip_keys(action, cfg!(target_os = "macos"), &bindings);
    let text = base_args(cx, tip_name(action), &[("keys", keys.keys), ("cycle", keys.cycle.unwrap_or_default())]);
    format!("{}: {text}", base_args(cx, "tips.label", &[]))
}

fn shape_of(layout: &Layout) -> Shape {
    let tabs = layout
        .groups
        .iter()
        .flat_map(|g| &g.tabs)
        .map(|t| (t.id, matches!(&t.kind, TabKind::Local(l) if l.agent == LaunchAgent::Shell)))
        .collect();
    Shape { tabs, groups: layout.groups.len() }
}

impl Root {
    pub fn tips_key(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(action) = command_action(id) else { return };
        ensure(cx);
        cx.global_mut::<Tips>().store.key(action);
        persist(cx);
    }

    pub fn tips_mouse(&mut self, action: TipAction, now: f64, cx: &mut Context<Self>) {
        let on = prefs_store::try_get(cx).is_some_and(|p| p.flag("tips"));
        let noted = self.toasts.iter().any(|t| t.id == NOTE_TOAST_ID);
        if !on || noted || self.overlay.is_some() || crate::vm::share::is_on(cx) {
            return;
        }
        ensure(cx);
        let store = &mut cx.global_mut::<Tips>().store;
        store.set_off(false);
        store.mouse(action, now);
        let fired = store.current.take();
        persist(cx);
        if let Some(a) = fired {
            let text = tip_text(a, cx);
            self.note_toast(text, cx);
        }
    }

    pub(super) fn tips_pointer(&mut self, action: TipAction, window: &Window, cx: &mut Context<Self>) {
        if !window.last_input_was_keyboard() {
            self.tips_mouse(action, jiff::Timestamp::now().as_millisecond() as f64, cx);
        }
    }

    pub(super) fn tips_layout(&mut self, window: &Window, cx: &mut Context<Self>) {
        ensure(cx);
        let workspace = self.workspace.read(cx);
        let (after, restores) = (shape_of(workspace.layout()), workspace.restores());
        let tips = cx.global_mut::<Tips>();
        let before = std::mem::replace(&mut tips.shape, after.clone());
        let restored = std::mem::replace(&mut tips.restores, restores) != restores;
        if let Some(action) = layout_action(&before, &after).filter(|_| !restored) {
            self.tips_pointer(action, window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(tabs: &[(u64, bool)], groups: usize) -> Shape {
        Shape { tabs: tabs.iter().map(|(id, shell)| (TabId(*id), *shell)).collect(), groups }
    }

    #[test]
    fn one_change_at_a_time_maps_to_an_action() {
        let one = shape(&[(1, true)], 1);
        assert_eq!(layout_action(&one, &shape(&[(1, true), (2, true)], 1)), Some(TipAction::NewTab));
        assert_eq!(layout_action(&one, &shape(&[(1, true), (2, false)], 1)), None);
        assert_eq!(layout_action(&one, &shape(&[(1, true), (2, true)], 2)), Some(TipAction::Split));
        assert_eq!(layout_action(&shape(&[(1, true), (2, true)], 1), &shape(&[(1, true), (2, true)], 2)), Some(TipAction::Split));
        assert_eq!(layout_action(&one, &shape(&[], 0)), Some(TipAction::ClosePane));
        assert_eq!(layout_action(&Shape::default(), &one), None);
        assert_eq!(layout_action(&one, &shape(&[(1, true), (2, true), (3, true)], 1)), None);
        assert_eq!(layout_action(&one, &one), None);
    }

    #[test]
    fn only_commands_with_a_working_shortcut_report() {
        for id in ["wsNew", "wsSplit", "wsSplitRight", "wsClose", "wsAttention"] {
            assert!(command_action(id).is_some(), "{id}");
            assert_ne!(crate::app::keymap_cmd::handler(id), crate::app::keymap_cmd::Handler::Noop);
        }
        assert_eq!(command_action("settings"), None);
    }
}
