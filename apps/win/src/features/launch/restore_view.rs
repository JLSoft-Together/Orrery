use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Dismiss};
use crate::ui::tokens::Space;
use core_vm::workspace::restore::{PickAction, RestorePicker, project_name};
use core_vm::workspace::store::LastProject;
use gpui::{App, Context, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RestoreChoice {
    Run(BTreeSet<String>),
    LayoutOnly,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RestoreEvent {
    Choose(RestoreChoice),
}

pub struct RestorePickerView {
    projects: Vec<LastProject>,
    gone: BTreeSet<String>,
    picker: RestorePicker,
    selected: usize,
    focus: FocusHandle,
}

impl EventEmitter<Dismiss> for RestorePickerView {}
impl EventEmitter<RestoreEvent> for RestorePickerView {}

impl Focusable for RestorePickerView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

pub fn gone_keys(projects: &[LastProject], gone_dirs: &BTreeSet<String>) -> BTreeSet<String> {
    projects.iter().filter(|p| p.cwd.as_deref().is_some_and(|c| gone_dirs.contains(c))).map(|p| p.key.clone()).collect()
}

pub fn choice_of(picker: &RestorePicker, gone: &BTreeSet<String>) -> RestoreChoice {
    match (picker.action(), picker.result()) {
        (PickAction::LayoutOnly, _) => RestoreChoice::LayoutOnly,
        (PickAction::Run(_), Some(keys)) => {
            let run: BTreeSet<String> = keys.difference(gone).cloned().collect();
            if run.is_empty() { RestoreChoice::LayoutOnly } else { RestoreChoice::Run(run) }
        }
        (PickAction::Run(_), None) => {
            if gone.is_empty() { RestoreChoice::Run(BTreeSet::new()) } else { RestoreChoice::LayoutOnly }
        }
    }
}

pub fn toggle_all_live(picker: &mut RestorePicker, projects: &[LastProject], gone: &BTreeSet<String>) {
    let live: Vec<&str> = projects.iter().filter(|p| !gone.contains(&p.key)).map(|p| p.key.as_str()).collect();
    let all = live.iter().all(|k| picker.is_picked(k));
    for k in live {
        if picker.is_picked(k) == all {
            picker.toggle(k);
        }
    }
}

impl RestorePickerView {
    pub fn new(projects: Vec<LastProject>, unclean: bool, gone_dirs: &BTreeSet<String>, cx: &mut Context<Self>) -> RestorePickerView {
        let gone = gone_keys(&projects, gone_dirs);
        let mut picker = RestorePicker::new(projects.clone(), unclean);
        for k in &gone {
            if picker.is_picked(k) {
                picker.toggle(k);
            }
        }
        RestorePickerView { projects, gone, picker, selected: 0, focus: cx.focus_handle() }
    }

    pub fn picker(&self) -> &RestorePicker {
        &self.picker
    }

    pub fn choice(&self) -> RestoreChoice {
        choice_of(&self.picker, &self.gone)
    }

    pub fn toggle(&mut self, ix: usize, cx: &mut Context<Self>) {
        let Some(p) = self.projects.get(ix) else { return };
        if self.gone.contains(&p.key) || !self.picker.pickable() {
            return;
        }
        let key = p.key.clone();
        self.picker.toggle(&key);
        cx.notify();
    }

    pub fn toggle_all(&mut self, cx: &mut Context<Self>) {
        if !self.picker.pickable() {
            return;
        }
        toggle_all_live(&mut self.picker, &self.projects, &self.gone);
        cx.notify();
    }

    pub fn confirm(&mut self, cx: &mut Context<Self>) {
        cx.emit(RestoreEvent::Choose(self.choice()));
        cx.emit(Dismiss);
    }

    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let n = self.projects.len();
        match ev.keystroke.key.as_str() {
            "escape" => cx.emit(Dismiss),
            "down" if n > 0 => self.selected = (self.selected + 1) % n,
            "up" if n > 0 => self.selected = (self.selected + n - 1) % n,
            "space" => self.toggle(self.selected, cx),
            "a" if ev.keystroke.modifiers.control => self.toggle_all(cx),
            "enter" => self.confirm(cx),
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }
}

impl Render for RestorePickerView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pickable = self.picker.pickable();
        let mut list = div().id("restore-list").max_h(crate::ui::tokens::Size::PALETTE_LIST).overflow_y_scroll().flex().flex_col().gap(Space::XS);
        for (i, p) in self.projects.clone().iter().enumerate() {
            let gone = self.gone.contains(&p.key);
            let name = project_name(p).unwrap_or_else(|| p.key.clone());
            let mut row = kit::menu_item(("restore-row", i), i == self.selected, cx);
            if pickable {
                row = row.child(kit::checkbox(("restore-cb", i), self.picker.is_picked(&p.key) && !gone, !gone, cx));
            }
            row = row
                .child(kit::icon(Icon::Folder, kit::Tone::Secondary, cx))
                .child(div().flex_1().min_w_0().child(kit::truncate(SharedString::from(crate::vm::share::name(cx, &name)))))
                .child(kit::caption(t_args(cx, "switch.tabs", &[("count", p.sessions.to_string())]), cx));
            if gone {
                row = row.child(kit::tag(t(cx, "restore.gone"), cx));
            }
            list = list.child(row.on_click(cx.listener(move |this, _, _, cx| {
                this.selected = i;
                this.toggle(i, cx);
            })));
        }
        let action = self.picker.action();
        let primary_key = match action {
            PickAction::Run(_) => "restore.run",
            PickAction::LayoutOnly => "restore.layoutOnly",
        };
        let count = match action {
            PickAction::Run(n) => n,
            PickAction::LayoutOnly => 0,
        };
        let mut footer = kit::button_row().child(kit::caption(t(cx, "restore.hint"), cx).flex_1());
        if pickable {
            footer = footer.child(kit::button("restore-all", None, t(cx, "restore.all"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.toggle_all(cx))));
        }
        footer = footer
            .child(kit::button("restore-skip", None, t(cx, "restore.skip"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(Dismiss))))
            .child(kit::button("restore-go", Some(Icon::Play), t_args(cx, primary_key, &[("count", count.to_string())]), ButtonKind::Primary, true, cx).on_click(cx.listener(|this, _, _, cx| this.confirm(cx))));
        let body = div().flex().flex_col().gap(Space::MD).child(kit::caption(t(cx, "restore.body"), cx)).child(list);
        kit::dialog_sized(kit::DialogSize::Xl, Icon::History, t(cx, "restore.title"), body, footer, cx)
            .id("restore-picker")
            .key_context("RestorePicker")
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_key(ev, cx)))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lp(key: &str, cwd: &str, sessions: usize) -> LastProject {
        LastProject { key: key.into(), cwd: Some(cwd.into()), sessions }
    }

    #[test]
    fn gone_projects_are_never_in_the_result_even_after_toggle_all() {
        let projects = vec![lp("a", "/w/a", 2), lp("b", "/w/gone", 3)];
        let gone = gone_keys(&projects, &BTreeSet::from(["/w/gone".to_owned()]));
        assert_eq!(gone, BTreeSet::from(["b".to_owned()]));
        let mut p = RestorePicker::new(projects.clone(), true);
        assert_eq!(choice_of(&p, &gone), RestoreChoice::Run(BTreeSet::from(["a".to_owned()])));
        toggle_all_live(&mut p, &projects, &gone);
        assert_eq!(choice_of(&p, &gone), RestoreChoice::LayoutOnly);
        toggle_all_live(&mut p, &projects, &gone);
        assert_eq!(choice_of(&p, &gone), RestoreChoice::Run(BTreeSet::from(["a".to_owned()])));
        p.toggle("a");
        p.toggle("b");
        p.toggle("b");
        assert_eq!(choice_of(&p, &gone), RestoreChoice::LayoutOnly);
    }
}
