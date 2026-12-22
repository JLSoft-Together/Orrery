use super::commands::CoreCommand;
use super::model::VmModel;
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HistoryFeed {
    pub sessions: Option<Vec<Value>>,
    pub timeline: Option<Value>,
    pub heatmap: Option<Value>,
    pub tool_stats: Option<Value>,
    pub search: Option<Value>,
}

fn take<T: PartialEq>(slot: &mut Option<T>, next: Option<T>) -> bool {
    if next.is_none() || *slot == next {
        return false;
    }
    *slot = next;
    true
}

impl HistoryFeed {
    pub fn is_empty(&self) -> bool {
        *self == HistoryFeed::default()
    }

    pub fn merge(&mut self, next: HistoryFeed) -> bool {
        let mut changed = take(&mut self.sessions, next.sessions);
        changed |= take(&mut self.timeline, next.timeline);
        changed |= take(&mut self.heatmap, next.heatmap);
        changed |= take(&mut self.tool_stats, next.tool_stats);
        changed |= take(&mut self.search, next.search);
        changed
    }
}

impl VmModel {
    pub fn send_history(&self, cmd: CoreCommand) -> bool {
        self.commands.as_ref().is_some_and(|c| c.send(cmd))
    }
}
