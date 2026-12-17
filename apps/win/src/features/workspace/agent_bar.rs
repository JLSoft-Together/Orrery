use super::head::head_pill;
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

impl WorkspaceView {
    fn emit_tool(tool: AgentTool, sid: String) -> impl Fn(&mut WorkspaceView, &gpui::ClickEvent, &mut gpui::Window, &mut Context<WorkspaceView>) {
        move |_, _, _, cx| cx.emit(WorkspaceEvent::Agent(tool, sid.clone()))
    }

    pub(super) fn agent_items(&self, id: TabId, sid: &str, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out: Vec<AnyElement> = Vec::new();
        let (term, agent) = {
            let vm = self.vm.read(cx);
            let Some(term) = vm.state.terminal(sid) else { return out };
            (term.clone(), vm.state.main_agent(sid).cloned())
        };
        if term.ended_at.is_some() {
            return out;
        }
        let th = theme(cx).clone();
        let now = jiff::Timestamp::now().as_millisecond();
        if let Some(m) = agent.as_ref().and_then(|a| meter_state(a.context_tokens, a.context_window)) {
            let tone = match m.tone {
                MeterTone::Ok => Tone::Tertiary,
                MeterTone::Warn => Tone::Status(Status::Waiting),
                MeterTone::Over => Tone::Status(Status::Error),
            };
            let label = t_args(cx, "agent.ctx.meter", &[("now", compact_tokens(m.now)), ("max", compact_tokens(m.max)), ("pct", format!("{:.0}", m.ratio * 100.0))]);
            let mut meter = div()
                .id(("agent-meter", id.0))
                .flex()
                .flex_none()
                .items_center()
                .gap(Space::XS)
                .tooltip(kit::tip(label))
                .child(div().w(StatusBar::QUOTA_W).child(kit::progress(m.fill, tone, cx)))
                .child(div().text_size(PaneHead::BADGE_TEXT).text_color(tone.color(&th)).child(format!("{:.0}%", m.ratio * 100.0)));
            if m.tone != MeterTone::Ok {
                meter = meter.cursor_pointer().on_click(cx.listener(Self::emit_tool(AgentTool::Compact, sid.to_owned())));
            }
            out.push(meter.into_any_element());
        }
        if let Some(at) = reset_at_of(term.limit_hit.as_ref(), now) {
            let scheduled = prefs_store::try_get(cx).and_then(|p| p.resume.iter().find(|e| e.pane == sid).map(|e| e.at));
            let label = match scheduled {
                Some(s) => t_args(cx, "agent.resume.scheduled", &[("time", reset_text(s, cx))]),
                None => t_args(cx, "agent.resume.chip", &[("time", reset_text(at, cx))]),
            };
            let pill = head_pill(("agent-limit", id.0), Some(Icon::Clock), label, Tone::Status(Status::Waiting).color(&th), cx);
            out.push(pill.cursor_pointer().on_click(cx.listener(Self::emit_tool(AgentTool::Resume, sid.to_owned()))).into_any_element());
        }
        if term.denied_count.unwrap_or(0) > 0 {
            let n = term.denied_count.unwrap_or(0).to_string();
            let pill = head_pill(("agent-denied", id.0), Some(Icon::Shield), t_args(cx, "agent.perm.chip", &[("count", n)]), Tone::Status(Status::Error).color(&th), cx);
            out.push(pill.cursor_pointer().on_click(cx.listener(Self::emit_tool(AgentTool::PermAdvisor, sid.to_owned()))).into_any_element());
        }
        let queued = prefs_store::try_get(cx).and_then(|p| p.queues.get(sid).map(|q| q.len())).unwrap_or(0);
        let q_label: SharedString = if queued > 0 { t_args(cx, "queue.buttonCount", &[("count", queued.to_string())]) } else { t(cx, AgentTool::Queue.key()) };
        let queue = head_pill((AgentTool::Queue.id(), id.0), Some(Icon::Queue), q_label, th.ink_muted, cx);
        out.push(queue.cursor_pointer().on_click(cx.listener(Self::emit_tool(AgentTool::Queue, sid.to_owned()))).into_any_element());
        for tool in AgentTool::BAR {
            out.push(
                kit::icon_button((tool.id(), id.0), tool.icon(), cx)
                    .tooltip(kit::tip(t(cx, tool.key())))
                    .on_click(cx.listener(Self::emit_tool(tool, sid.to_owned())))
                    .into_any_element(),
            );
        }
        out
    }
}
