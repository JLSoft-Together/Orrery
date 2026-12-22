use super::board_model::{self, GroupBy, LaneRow, Step};
use super::view::OrbitView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::vm::board::BoardColumn;
use crate::vm::machines::SessionRef;
use gpui::{AnyElement, Context, IntoElement, KeyDownEvent, ScrollStrategy, SharedString, div, prelude::*};

impl OrbitView {
    pub fn group_by(&self) -> GroupBy {
        self.ui.group_by
    }

    pub fn project_filter(&self) -> Option<String> {
        self.ui.project_for(self.ui.group_by, &self.data.sessions)
    }

    pub fn project_pickable(&self) -> bool {
        self.ui.project_pickable(self.ui.group_by, &self.data.sessions)
    }

    pub fn set_group_by(&mut self, by: GroupBy, cx: &mut Context<Self>) {
        self.ui.group_by = by;
        self.ui.project_menu = None;
        self.relayout(cx);
    }

    pub fn set_project(&mut self, p: Option<String>, cx: &mut Context<Self>) {
        self.ui.project = p;
        self.ui.project_menu = None;
        self.relayout(cx);
    }

    pub fn board_hover(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.ui.hovering == on {
            return;
        }
        self.ui.hovering = on;
        if on {
            self.ui.frozen = board_model::frozen_ids(&self.data.board, &self.data.sessions, &self.data.bview);
        } else {
            self.ui.frozen.clear();
            self.relayout(cx);
        }
    }

    pub fn board_frozen(&self) -> bool {
        !self.ui.frozen.is_empty()
    }

    pub fn toggle_done_expanded(&mut self, cx: &mut Context<Self>) {
        self.ui.done_expanded = !self.ui.done_expanded;
        cx.notify();
    }

    pub fn toggle_subagents(&mut self, r: SessionRef, cx: &mut Context<Self>) {
        self.menu = None;
        self.ui.subagents = if self.ui.subagents.as_ref() == Some(&r) { None } else { Some(r) };
        cx.notify();
    }

    pub fn subagents_open(&self) -> Option<&SessionRef> {
        self.ui.subagents.as_ref()
    }

    pub fn open_project_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        self.ui.project_menu = Some(self.ui.mouse);
        cx.notify();
    }

    fn selected_index(&self) -> Option<usize> {
        let r = self.selected.as_ref()?;
        self.data.sessions.iter().position(|s| s.id == r.id && s.machine == r.machine)
    }

    fn selected_visible(&self) -> bool {
        self.selected_index().is_some_and(|i| self.nav_order().iter().any(|c| c.contains(&i)))
    }

    pub fn nav_order(&self) -> Vec<Vec<usize>> {
        board_model::nav_columns(&self.data.board, &self.data.bview, self.ui.done_expanded)
    }

    fn scroll_to(&self, si: usize) {
        let d = &self.data;
        if self.ui.group_by.lanes() {
            if let Some(p) = d.bview.rows.iter().position(|r| *r == LaneRow::Card(si)) {
                self.ui.scrolls[4].scroll_to_item(p, ScrollStrategy::Nearest);
            }
            return;
        }
        if let Some(p) = d.bview.done.iter().position(|(i, _)| *i == si) {
            let shown = if self.ui.done_expanded { d.bview.done.len() } else { d.bview.done.len().min(core_vm::derive::board::DONE_VISIBLE) };
            if p < shown {
                self.ui.scrolls[BoardColumn::Done.index()].scroll_to_item(p, ScrollStrategy::Nearest);
            }
            return;
        }
        for c in BoardColumn::ALL {
            if let Some(p) = d.board.column(c).iter().position(|&i| i == si) {
                self.ui.scrolls[c.index()].scroll_to_item(p, ScrollStrategy::Nearest);
            }
        }
    }

    pub fn step_selection(&mut self, by: Step, cx: &mut Context<Self>) -> Option<String> {
        let next = board_model::step(&self.nav_order(), self.selected_index(), by)?;
        let s = &self.data.sessions[next];
        let (r, id) = (SessionRef::new(&s.machine, &s.id), s.id.clone());
        self.scroll_to(next);
        self.selected = Some(r.clone());
        self.menu = None;
        self.update_detail(cx);
        self.arm_turn(r, cx);
        cx.notify();
        Some(id)
    }

    pub(super) fn board_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        if !self.board_mode() || self.data.sessions.is_empty() {
            return false;
        }
        let m = &ev.keystroke.modifiers;
        let key = ev.keystroke.key.as_str();
        if key == "menu" && !m.modified() || key == "f10" && m.shift && !m.control && !m.alt && !m.platform {
            if let Some(r) = self.selected.clone().filter(|_| self.selected_visible()) {
                self.open_menu_key(r, cx);
                return true;
            }
            self.close_menu(cx);
            return false;
        }
        if m.modified() {
            return false;
        }
        let by = match key {
            "up" => Step::Up,
            "down" => Step::Down,
            "left" => Step::Left,
            "right" => Step::Right,
            "home" => Step::First,
            "end" => Step::Last,
            "enter" | "space" => {
                let Some(r) = self.selected.clone().filter(|_| self.selected_visible()) else { return false };
                self.open_pane(&r, cx);
                return true;
            }
            _ => return false,
        };
        self.step_selection(by, cx);
        true
    }

    pub(super) fn subagent_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let r = self.ui.subagents.clone()?;
        let s = self.session_at(&r)?;
        let mut col = div().flex().flex_col().child(kit::menu_section(t_args(cx, "card.subagents", &[("count", s.agents.len().to_string())]), cx));
        for (i, a) in s.agents.iter().enumerate() {
            col = col.child(
                div()
                    .id(("board-sub-row", i))
                    .h(crate::ui::tokens::Size::ROW)
                    .flex()
                    .items_center()
                    .gap(crate::ui::tokens::Space::MD)
                    .px(crate::ui::tokens::Space::MD)
                    .child(kit::status_icon(a.status, cx))
                    .child(kit::truncate(SharedString::from(crate::vm::share::name(cx, &a.label))).flex_1().min_w_0())
                    .children(a.tool.clone().map(|tool| kit::tag(tool, cx))),
            );
        }
        Some(kit::context_menu(self.ui.mouse, col, cx))
    }

    pub(super) fn project_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let at = self.ui.project_menu?;
        let cur = self.project_filter();
        let mut col = div().flex().flex_col().child(
            kit::menu_item("board-project-all", cur.is_none(), cx)
                .child(kit::icon(if cur.is_none() { Icon::Check } else { Icon::Folder }, Tone::Secondary, cx))
                .child(t(cx, "board.project.all"))
                .on_click(cx.listener(|this, _, _, cx| this.set_project(None, cx))),
        );
        for (i, p) in board_model::projects(&self.data.sessions).into_iter().enumerate() {
            let on = cur.as_deref() == Some(p.as_str());
            let pick = p.clone();
            col = col.child(
                kit::menu_item(("board-project", i), on, cx)
                    .child(kit::icon(if on { Icon::Check } else { Icon::Folder }, Tone::Secondary, cx))
                    .child(kit::truncate(SharedString::from(crate::vm::share::name(cx, &p))))
                    .on_click(cx.listener(move |this, _, _, cx| this.set_project(Some(pick.clone()), cx))),
            );
        }
        Some(kit::context_menu(at, col, cx))
    }
}

impl OrbitView {
    pub(super) fn group_controls(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut seg = kit::segmented(cx);
        for by in GroupBy::ALL {
            seg = seg.child(
                kit::segment(SharedString::from(format!("orbit-g-{}", by.key())), t(cx, by.key()), self.ui.group_by == by, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_group_by(by, cx))),
            );
        }
        let mut row = div().flex().flex_none().items_center().gap(crate::ui::tokens::Space::SM).child(kit::caption(t(cx, "board.group.label"), cx)).child(seg);
        if self.project_pickable() {
            let label = match self.project_filter() {
                Some(p) => t_args(cx, "board.project.pick", &[("name", crate::vm::share::name(cx, &p))]),
                None => t(cx, "board.project.all"),
            };
            row = row.child(kit::chip("orbit-project", Some(Icon::Folder), label, cx).on_click(cx.listener(|this, _, _, cx| this.open_project_menu(cx))));
        }
        row.into_any_element()
    }
}

impl OrbitView {
    pub(super) fn board_main(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.data.sessions.is_empty() {
            let vm = self.vm.read(cx);
            if !vm.received && matches!(vm.conn, crate::vm::source::Conn::Connecting) {
                return kit::shimmer(8, cx).p(crate::ui::tokens::Space::XL).into_any_element();
            }
            let open = kit::button("board-open-workspace", Some(Icon::Terminal), t(cx, "board.empty.open"), kit::ButtonKind::Primary, true, cx)
                .on_click(cx.listener(|_, _, _, cx| cx.emit(super::view::OrbitEvent::OpenWorkspace)));
            return kit::empty_state(Icon::Board, t(cx, "board.empty.title"), t(cx, "board.empty.body"), cx).child(open).into_any_element();
        }
        self.board_view(cx)
    }
}
