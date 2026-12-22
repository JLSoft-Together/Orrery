use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Dismiss, Tone};
use crate::ui::tokens::Space;
use crate::vm::machines::LOCAL_ID;
use crate::vm::status::Status;
use crate::vm::tree::{Provider, RailTree};
use gpui::{App, Context, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*};
use std::collections::HashSet;

pub const KEYS_MAX: usize = 9;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentChoice {
    pub id: String,
    pub title: String,
    pub project: String,
    pub status: Status,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolve {
    NoAgent,
    One(String),
    Ask(Vec<AgentChoice>),
}

pub fn choices_from(tree: &RailTree, open: &HashSet<String>) -> Vec<AgentChoice> {
    let Some(local) = tree.machines.iter().find(|m| m.info.id == LOCAL_ID) else { return Vec::new() };
    local
        .projects
        .iter()
        .flat_map(|p| p.worktrees.iter().flat_map(move |w| w.sessions.iter().map(move |s| (p, s))))
        .filter(|(_, s)| open.contains(&s.id) && matches!(s.provider, Provider::Claude | Provider::Codex))
        .map(|(p, s)| AgentChoice { id: s.id.clone(), title: s.title.clone(), project: p.name.clone(), status: s.status })
        .collect()
}

pub fn resolve(list: Vec<AgentChoice>, active: Option<&str>) -> Resolve {
    match list.as_slice() {
        [] => Resolve::NoAgent,
        [one] => Resolve::One(one.id.clone()),
        _ => match active.and_then(|a| list.iter().find(|c| c.id == a)) {
            Some(c) => Resolve::One(c.id.clone()),
            None => Resolve::Ask(list),
        },
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AgentChoiceEvent {
    Pick(String),
}

pub struct AgentChoiceView {
    choices: Vec<AgentChoice>,
    selected: usize,
    focus: FocusHandle,
}

impl EventEmitter<Dismiss> for AgentChoiceView {}
impl EventEmitter<AgentChoiceEvent> for AgentChoiceView {}

impl Focusable for AgentChoiceView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl AgentChoiceView {
    pub fn new(choices: Vec<AgentChoice>, cx: &mut Context<Self>) -> AgentChoiceView {
        AgentChoiceView { choices, selected: 0, focus: cx.focus_handle() }
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    pub fn len(&self) -> usize {
        self.choices.len()
    }

    pub fn is_empty(&self) -> bool {
        self.choices.is_empty()
    }

    pub fn move_by(&mut self, delta: isize, cx: &mut Context<Self>) {
        let n = self.choices.len();
        if n > 0 {
            self.selected = (self.selected.min(n - 1).cast_signed() + delta).rem_euclid(n.cast_signed()).cast_unsigned();
            cx.notify();
        }
    }

    pub fn pick(&mut self, ix: usize, cx: &mut Context<Self>) {
        let Some(c) = self.choices.get(ix) else { return };
        cx.emit(AgentChoiceEvent::Pick(c.id.clone()));
        cx.emit(Dismiss);
    }

    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        match ev.keystroke.key.as_str() {
            "escape" => cx.emit(Dismiss),
            "down" => self.move_by(1, cx),
            "up" => self.move_by(-1, cx),
            "enter" => self.pick(self.selected, cx),
            k => match k.parse::<usize>() {
                Ok(d) if (1..=KEYS_MAX).contains(&d) && d <= self.choices.len() => self.pick(d - 1, cx),
                _ => return,
            },
        }
        cx.stop_propagation();
    }
}

impl Render for AgentChoiceView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut list = div().id("agent-choice-list").flex().flex_col().gap(Space::XS);
        if self.choices.is_empty() {
            list = list.child(kit::caption(t(cx, "agentChoice.none"), cx));
        }
        for (i, c) in self.choices.clone().iter().enumerate() {
            let row = kit::menu_item(("agent-choice", i), i == self.selected, cx)
                .child(kit::status_icon(c.status, cx))
                .child(div().flex_1().min_w_0().child(kit::truncate(SharedString::from(crate::vm::share::name(cx, &c.title)))))
                .child(kit::caption(SharedString::from(crate::vm::share::name(cx, &c.project)), cx))
                .when(i < KEYS_MAX, |r| r.child(kit::kbd(SharedString::from((i + 1).to_string()), cx)))
                .on_click(cx.listener(move |this, _, _, cx| this.pick(i, cx)));
            list = list.child(row);
        }
        let footer = kit::button_row()
            .child(kit::caption(t_args(cx, "agentChoice.hint", &[("count", self.choices.len().to_string())]), cx).flex_1())
            .child(kit::button("agent-choice-cancel", None, t(cx, "rail.close.cancel"), kit::ButtonKind::Secondary, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(Dismiss))));
        let body = div().flex().flex_col().gap(Space::MD).child(kit::text(t(cx, "agentChoice.body"), crate::ui::tokens::Type::BASE, Tone::Secondary, cx)).child(list);
        kit::dialog(Icon::Claude, t(cx, "agentChoice.title"), body, footer, cx)
            .id("agent-choice")
            .key_context("AgentChoice")
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(id: &str) -> AgentChoice {
        AgentChoice { id: id.into(), title: id.into(), project: "p".into(), status: Status::Idle }
    }

    #[test]
    fn resolve_skips_the_dialog_when_the_target_is_unambiguous() {
        assert_eq!(resolve(Vec::new(), None), Resolve::NoAgent);
        assert_eq!(resolve(vec![c("a")], None), Resolve::One("a".into()));
        assert_eq!(resolve(vec![c("a"), c("b")], Some("b")), Resolve::One("b".into()));
        assert_eq!(resolve(vec![c("a"), c("b")], Some("zzz")), Resolve::Ask(vec![c("a"), c("b")]));
        assert_eq!(resolve(vec![c("a"), c("b")], None), Resolve::Ask(vec![c("a"), c("b")]));
    }
}
