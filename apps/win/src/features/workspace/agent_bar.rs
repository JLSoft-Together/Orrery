use super::head::fold_pill;
use super::head_fit::{chips_in_menu, icons_only, tools_in_menu};
use super::layout::TabId;
use super::view::{WorkspaceEvent, WorkspaceView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::Space;
use crate::ui::tokens::shell::{PaneHead, StatusBar};
use crate::vm::ctx_meter::{MeterTone, compact_tokens, meter_state};
use crate::vm::prefs_store;
use crate::vm::resume::{reset_at_of, reset_label};
use crate::vm::status::Status;
use gpui::{AnyElement, App, Context, SharedString, div, prelude::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentTool {
    Queue,
    Resume,
    Compact,
    CtxSources,
    PermAdvisor,
    Notes,
    SessionTools,
    TurnReview,
    Overlap,
    Attach,
}

impl AgentTool {
    pub const BAR: [AgentTool; 7] =
        [AgentTool::TurnReview, AgentTool::Attach, AgentTool::Notes, AgentTool::CtxSources, AgentTool::SessionTools, AgentTool::Overlap, AgentTool::Compact];

    pub fn key(self) -> &'static str {
        match self {
            AgentTool::Queue => "queue.button",
            AgentTool::Resume => "agent.resume.title",
            AgentTool::Compact => "agent.compact.title",
            AgentTool::CtxSources => "agent.ctx.title",
            AgentTool::PermAdvisor => "agent.perm.title",
            AgentTool::Notes => "agent.notes.title",
            AgentTool::SessionTools => "agent.tools.title",
            AgentTool::TurnReview => "agent.turn.title",
            AgentTool::Overlap => "agent.overlap.title",
            AgentTool::Attach => "agent.attach.title",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            AgentTool::Queue => Icon::Queue,
            AgentTool::Resume => Icon::Clock,
            AgentTool::Compact => Icon::Undo,
            AgentTool::CtxSources => Icon::Read,
            AgentTool::PermAdvisor => Icon::Shield,
            AgentTool::Notes => Icon::Comment,
            AgentTool::SessionTools => Icon::Plug,
            AgentTool::TurnReview => Icon::Check,
            AgentTool::Overlap => Icon::Branch,
            AgentTool::Attach => Icon::Upload,
        }
    }

    pub const ALL: [AgentTool; 10] = [
        AgentTool::Queue,
        AgentTool::Resume,
        AgentTool::Compact,
        AgentTool::CtxSources,
        AgentTool::PermAdvisor,
        AgentTool::Notes,
        AgentTool::SessionTools,
        AgentTool::TurnReview,
        AgentTool::Overlap,
        AgentTool::Attach,
    ];

    pub fn parse(s: &str) -> Option<AgentTool> {
        AgentTool::ALL.into_iter().find(|t| t.id().strip_prefix("agent-") == Some(s))
    }

    pub fn id(self) -> &'static str {
        match self {
            AgentTool::Queue => "agent-queue",
            AgentTool::Resume => "agent-resume",
            AgentTool::Compact => "agent-compact",
            AgentTool::CtxSources => "agent-ctx",
            AgentTool::PermAdvisor => "agent-perm",
            AgentTool::Notes => "agent-notes",
            AgentTool::SessionTools => "agent-tools",
            AgentTool::TurnReview => "agent-turn",
            AgentTool::Overlap => "agent-overlap",
            AgentTool::Attach => "agent-attach",
        }
    }
}

pub const WEEKDAY_KEYS: [&str; 7] = ["agent.day.mon", "agent.day.tue", "agent.day.wed", "agent.day.thu", "agent.day.fri", "agent.day.sat", "agent.day.sun"];

pub fn weekday_names(cx: &App) -> [String; 7] {
    WEEKDAY_KEYS.map(|k| t(cx, k).to_string())
}

pub fn reset_text(at: i64, cx: &App) -> String {
    let names = weekday_names(cx);
    let refs: [&str; 7] = std::array::from_fn(|i| names[i].as_str());
    reset_label(at, jiff::Timestamp::now().as_millisecond(), &refs)
}

#[derive(Clone)]
pub struct Meter {
    pub label: SharedString,
    pub pct: SharedString,
    pub fill: f32,
    pub tone: Tone,
    pub warn: bool,
}

#[derive(Clone)]
pub struct AgentChips {
    pub meter: Option<Meter>,
    pub limit: Option<SharedString>,
    pub denied: Option<SharedString>,
    pub queue: SharedString,
    pub jobs: Option<SharedString>,
}

impl WorkspaceView {
    fn emit_tool(tool: AgentTool, sid: String) -> impl Fn(&mut WorkspaceView, &gpui::ClickEvent, &mut gpui::Window, &mut Context<WorkspaceView>) {
        move |_, _, _, cx| cx.emit(WorkspaceEvent::Agent(tool, sid.clone()))
    }

    pub(super) fn agent_chips(&self, sid: &str, cx: &App) -> Option<AgentChips> {
        let (term, agent) = {
            let vm = self.vm.read(cx);
            let term = vm.state.terminal(sid)?;
            (term.clone(), vm.state.main_agent(sid).cloned())
        };
        if term.ended_at.is_some() {
            return None;
        }
        let now = jiff::Timestamp::now().as_millisecond();
        let meter = agent.as_ref().and_then(|a| meter_state(a.context_tokens, a.context_window)).map(|m| {
            let tone = match m.tone {
                MeterTone::Ok => Tone::Tertiary,
                MeterTone::Warn => Tone::Status(Status::Waiting),
                MeterTone::Over => Tone::Status(Status::Error),
            };
            let pct = format!("{:.0}", m.ratio * 100.0);
            let label = t_args(cx, "agent.ctx.meter", &[("now", compact_tokens(m.now)), ("max", compact_tokens(m.max)), ("pct", pct.clone())]);
            Meter { label, pct: format!("{pct}%").into(), fill: m.fill, tone, warn: m.tone != MeterTone::Ok }
        });
        let limit = reset_at_of(term.limit_hit.as_ref(), now).map(|at| {
            let scheduled = prefs_store::try_get(cx).and_then(|p| p.resume.iter().find(|e| e.pane == sid).map(|e| e.at));
            match scheduled {
                Some(s) => t_args(cx, "agent.resume.scheduled", &[("time", reset_text(s, cx))]),
                None => t_args(cx, "agent.resume.chip", &[("time", reset_text(at, cx))]),
            }
        });
        let denied = term.denied_count.filter(|n| *n > 0).map(|n| t_args(cx, "agent.perm.chip", &[("count", n.to_string())]));
        let queued = prefs_store::try_get(cx).and_then(|p| p.queues.get(sid).map(|q| q.len())).unwrap_or(0);
        let queue = if queued > 0 { t_args(cx, "queue.buttonCount", &[("count", queued.to_string())]) } else { t(cx, AgentTool::Queue.key()) };
        let background = self.pane_jobs(sid, cx);
        let jobs = background.show_chip().then(|| t_args(cx, "jobs.chip", &[("count", background.active().to_string())]));
        Some(AgentChips { meter, limit, denied, queue, jobs })
    }

    pub(super) fn agent_items(&self, id: TabId, sid: &str, chips: &AgentChips, level: u8, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out: Vec<AnyElement> = Vec::new();
        let th = theme(cx).clone();
        let bare = icons_only(level);
        if !chips_in_menu(level) {
            if let Some(m) = &chips.meter {
                let mut meter = div()
                    .id(("agent-meter", id.0))
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(Space::XS)
                    .tooltip(kit::tip(m.label.clone()))
                    .child(div().w(StatusBar::QUOTA_W).child(kit::progress(m.fill, m.tone, cx)))
                    .when(!bare, |d| d.child(div().text_size(PaneHead::BADGE_TEXT).text_color(m.tone.color(&th)).child(m.pct.clone())));
                if m.warn {
                    meter = meter.cursor_pointer().on_click(cx.listener(Self::emit_tool(AgentTool::Compact, sid.to_owned())));
                }
                out.push(meter.into_any_element());
            }
            if let Some(label) = &chips.limit {
                let pill = fold_pill(("agent-limit", id.0), Icon::Clock, label.clone(), Tone::Status(Status::Waiting).color(&th), bare, cx);
                out.push(pill.cursor_pointer().on_click(cx.listener(Self::emit_tool(AgentTool::Resume, sid.to_owned()))).into_any_element());
            }
            if let Some(label) = &chips.denied {
                let pill = fold_pill(("agent-denied", id.0), Icon::Shield, label.clone(), Tone::Status(Status::Error).color(&th), bare, cx);
                out.push(pill.cursor_pointer().on_click(cx.listener(Self::emit_tool(AgentTool::PermAdvisor, sid.to_owned()))).into_any_element());
            }
            let queue = fold_pill((AgentTool::Queue.id(), id.0), Icon::Queue, chips.queue.clone(), th.ink_muted, bare, cx);
            out.push(queue.cursor_pointer().on_click(cx.listener(Self::emit_tool(AgentTool::Queue, sid.to_owned()))).into_any_element());
            if let Some(label) = &chips.jobs {
                out.push(self.jobs_pill(id, sid, label.clone(), bare, cx));
            }
        }
        if !tools_in_menu(level) {
            for tool in AgentTool::BAR {
                out.push(
                    kit::icon_button((tool.id(), id.0), tool.icon(), cx)
                        .tooltip(kit::tip(t(cx, tool.key())))
                        .on_click(cx.listener(Self::emit_tool(tool, sid.to_owned())))
                        .into_any_element(),
                );
            }
        }
        out
    }
}
