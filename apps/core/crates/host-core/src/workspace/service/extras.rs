use std::collections::{HashMap, VecDeque};

use core_vm::derive::rail_ui::snooze::SnoozeUndo;
use serde_json::Value;

pub const RID_TTL_MS: u64 = 60_000;
pub const RID_KEEP: usize = 50;
pub const SNOOZE_UNDO_MS: u64 = 30_000;

#[derive(Default)]
pub struct Extras {
    rids: VecDeque<(String, u64, Value)>,
    pub undo: HashMap<String, (u64, SnoozeUndo)>,
}

impl Extras {
    pub fn lookup(&mut self, rid: Option<&str>, now: u64) -> Option<Value> {
        self.rids.retain(|(_, at, _)| now.saturating_sub(*at) < RID_TTL_MS);
        let rid = rid.filter(|r| !r.is_empty())?;
        self.rids.iter().find(|(k, _, _)| k == rid).map(|(_, _, v)| v.clone())
    }

    pub fn remember(&mut self, rid: Option<&str>, now: u64, out: &Value) {
        let Some(rid) = rid.filter(|r| !r.is_empty()) else { return };
        self.rids.push_back((rid.to_owned(), now, out.clone()));
        while self.rids.len() > RID_KEEP {
            self.rids.pop_front();
        }
    }
}

#[derive(Default)]
pub struct SummaryState {
    pub rev: u64,
    pub hash: String,
    pub last: Option<Value>,
}
