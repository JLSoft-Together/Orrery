use core_store::model::{AgentStatus, TerminalStatus};
use core_store::{Agent, MonitorEvent};

use crate::entities::EntityMap;
use crate::state::Focus;

fn terminal_attention(s: TerminalStatus) -> bool {
    matches!(s, TerminalStatus::Waiting | TerminalStatus::Error)
}

fn agent_attention(s: AgentStatus) -> bool {
    matches!(s, AgentStatus::Waiting | AgentStatus::Error | AgentStatus::Completed)
}

pub fn is_urgent(event: &MonitorEvent, focus: &Focus, agents: &EntityMap<Agent>) -> bool {
    let focused = |id: &str| focus.terminal.as_deref() == Some(id);
    let selected = |id: &str| focus.agent.as_deref() == Some(id);
    match event {
        MonitorEvent::TerminalCreated(t) => focused(&t.id) || terminal_attention(t.status),
        MonitorEvent::TerminalUpdated(p) => focused(&p.id) || p.status.flatten().is_some_and(terminal_attention),
        MonitorEvent::AgentCreated(a) => selected(&a.id) || agent_attention(a.status) || focused(&a.terminal_id),
        MonitorEvent::AgentUpdated(p) => {
            if selected(&p.id) || p.status.flatten().is_some_and(agent_attention) {
                return true;
            }
            let terminal = p.terminal_id.clone().flatten().or_else(|| agents.get(&p.id).map(|a| a.terminal_id.clone()));
            terminal.is_some_and(|t| focused(&t))
        }
        MonitorEvent::AgentRemoved(p) => selected(&p.id),
        _ => false,
    }
}
