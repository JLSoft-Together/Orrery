use super::agent_bar::{AgentChips, AgentTool};
use super::head_fit::{chips_in_menu, tools_in_menu};
use super::layout::TabId;
use super::view::{WorkspaceEvent, WorkspaceView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, MenuEntry, MenuEvent};
use gpui::{App, AppContext, Context, Div, Entity, Focusable, MouseButton, MouseDownEvent, Pixels, Point, Subscription, Window, deferred, div, prelude::*};

pub struct HeadMenu {
    pub tab: TabId,
    pub menu: Entity<kit::Menu>,
    _sub: Subscription,
}

#[derive(Default)]
pub struct HeadMenuPress {
    pressed_out: Option<Point<Pixels>>,
    skip: bool,
}

pub fn menu_entries(chips: &AgentChips, changes: Option<u32>, level: u8, cx: &App) -> Vec<MenuEntry> {
    let mut out = Vec::new();
    if chips_in_menu(level) {
        if let Some(n) = changes {
            out.push(MenuEntry::item("changes", t_args(cx, "pane.viewChanges", &[("count", n.to_string())])));
            out.push(MenuEntry::item("review", t(cx, "pane.review")));
        }
        if let Some(m) = &chips.meter {
            let e = MenuEntry::item("meter", m.label.clone());
            out.push(if m.warn { e } else { e.disabled() });
        }
        if let Some(l) = &chips.limit {
            out.push(MenuEntry::item("limit", l.clone()));
        }
        if let Some(d) = &chips.denied {
            out.push(MenuEntry::item("denied", d.clone()));
        }
        out.push(MenuEntry::item("queue", chips.queue.clone()));
        if let Some(j) = &chips.jobs {
            out.push(MenuEntry::item("jobs", j.clone()));
        }
    }
    if tools_in_menu(level) {
        if !out.is_empty() {
            out.push(MenuEntry::Separator);
        }
        out.extend(AgentTool::BAR.into_iter().map(|tool| MenuEntry::item(tool.id(), t(cx, tool.key()))));
    }
    out
}

pub fn menu_pick(id: &str, sid: &str) -> Option<WorkspaceEvent> {
    let agent = |tool| Some(WorkspaceEvent::Agent(tool, sid.to_owned()));
    match id {
        "changes" => Some(WorkspaceEvent::ViewDiff(sid.to_owned())),
        "review" => Some(WorkspaceEvent::Review(sid.to_owned())),
        "meter" => agent(AgentTool::Compact),
        "limit" => agent(AgentTool::Resume),
        "denied" => agent(AgentTool::PermAdvisor),
        "queue" => agent(AgentTool::Queue),
        other => AgentTool::BAR.into_iter().find(|tool| tool.id() == other).and_then(agent),
    }
}

impl WorkspaceView {
    pub fn head_menu_open(&self) -> Option<TabId> {
        self.head_menu.as_ref().map(|m| m.tab)
    }

    fn toggle_head_menu(&mut self, tab: TabId, sid: String, changes: Option<u32>, level: u8, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.head_press.skip) || self.head_menu.take().is_some() {
            cx.notify();
            return;
        }
        let Some(chips) = self.agent_chips(&sid, cx) else { return };
        let entries = menu_entries(&chips, changes, level, cx);
        let menu = cx.new(|cx| kit::Menu::new("pane-more", entries, cx));
        let sub = cx.subscribe_in(&menu, window, move |this: &mut WorkspaceView, _, ev: &MenuEvent, window, cx| {
            this.head_menu = None;
            window.focus(&this.focus, cx);
            if matches!(ev, MenuEvent::Activated(id) if id.as_ref() == "jobs") {
                this.toggle_jobs(&sid, window.mouse_position(), cx);
            } else if let MenuEvent::Activated(id) = ev
                && let Some(e) = menu_pick(id, &sid)
            {
                cx.emit(e);
            }
            cx.notify();
        });
        let h = menu.read(cx).focus_handle(cx);
        window.focus(&h, cx);
        self.head_menu = Some(HeadMenu { tab, menu, _sub: sub });
        cx.notify();
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn more_button(&self, g: usize, id: TabId, sid: &str, changes: Option<u32>, level: u8, cx: &mut Context<Self>) -> Div {
        let sid = sid.to_owned();
        let button = kit::icon_button(("pane-more", id.0), Icon::More, cx)
            .debug_selector(move || format!("ws.head.{g}.more"))
            .tooltip(kit::tip(t(cx, "pane.more")))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, _, _| {
                    this.head_press.skip = this.head_press.pressed_out.take() == Some(ev.position);
                }),
            )
            .on_click(cx.listener(move |this, _, window, cx| this.toggle_head_menu(id, sid.clone(), changes, level, window, cx)));
        let mut slot = div().relative().flex_none().child(button);
        if let Some(m) = self.head_menu.as_ref().filter(|m| m.tab == id) {
            let pop = div()
                .id(("pane-more-menu", id.0))
                .debug_selector(move || format!("ws.head.{g}.menu"))
                .absolute()
                .top_full()
                .right_0()
                .occlude()
                .child(m.menu.clone())
                .on_mouse_down_out(cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                    this.head_menu = None;
                    this.head_press.pressed_out = Some(ev.position);
                    cx.notify();
                }));
            slot = slot.child(deferred(pop).with_priority(1));
        }
        slot
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_id_in_the_menu_maps_back_to_its_tool() {
        for tool in AgentTool::BAR {
            assert_eq!(menu_pick(tool.id(), "s"), Some(WorkspaceEvent::Agent(tool, "s".into())));
        }
    }

    #[test]
    fn folded_chips_keep_their_click_action() {
        assert_eq!(menu_pick("changes", "s"), Some(WorkspaceEvent::ViewDiff("s".into())));
        assert_eq!(menu_pick("review", "s"), Some(WorkspaceEvent::Review("s".into())));
        assert_eq!(menu_pick("queue", "s"), Some(WorkspaceEvent::Agent(AgentTool::Queue, "s".into())));
        assert_eq!(menu_pick("limit", "s"), Some(WorkspaceEvent::Agent(AgentTool::Resume, "s".into())));
        assert_eq!(menu_pick("denied", "s"), Some(WorkspaceEvent::Agent(AgentTool::PermAdvisor, "s".into())));
        assert_eq!(menu_pick("nope", "s"), None);
    }
}
