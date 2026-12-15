use std::collections::HashSet;
use std::sync::Arc;

use core_store::ActivityEvent;

pub const ACTIVITY_LIMIT: usize = 1000;
pub const TOOL_ACTIVITY_LIMIT: usize = 500;

fn is_tool(e: &ActivityEvent) -> bool {
    e.kind.as_str().starts_with("tool.")
}

fn capped(list: Vec<Arc<ActivityEvent>>) -> Vec<Arc<ActivityEvent>> {
    let mut tools = 0;
    let mut others = 0;
    list.into_iter()
        .filter(|e| {
            if is_tool(e) {
                tools += 1;
                tools <= TOOL_ACTIVITY_LIMIT
            } else {
                others += 1;
                others <= ACTIVITY_LIMIT
            }
        })
        .collect()
}

#[derive(Debug, Clone, Default)]
pub struct Activity {
    items: Arc<Vec<Arc<ActivityEvent>>>,
}

impl Activity {
    pub fn items(&self) -> &[Arc<ActivityEvent>] {
        &self.items
    }

    pub fn replace_all(&mut self, list: &[ActivityEvent]) {
        self.items = Arc::new(capped(list.iter().rev().cloned().map(Arc::new).collect()));
    }

    pub fn push(&mut self, batch: &[&ActivityEvent]) -> u32 {
        if batch.is_empty() {
            return 0;
        }
        let seen: HashSet<&str> = self.items.iter().map(|e| e.id.as_str()).collect();
        let fresh: Vec<Arc<ActivityEvent>> = batch.iter().rev().filter(|e| !seen.contains(e.id.as_str())).map(|e| Arc::new((*e).clone())).collect();
        let added = fresh.len() as u32;
        let mut next = fresh;
        next.extend(self.items.iter().cloned());
        self.items = Arc::new(capped(next));
        added
    }
}
