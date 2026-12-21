use std::collections::HashMap;
use std::sync::Arc;

use core_store::extra::{DayTimeline, Dict, SessionRecord, ToolStats, UsageBucket, UsageHeatmap, UsageScan, UsageSnapshot};

#[derive(Debug, Clone, Default)]
pub struct UsageStore {
    pub buckets: Arc<Vec<UsageBucket>>,
    index: Arc<HashMap<String, usize>>,
    pub roots: Arc<Dict<String>>,
    pub scan: Option<UsageScan>,
    pub received: bool,
}

impl UsageStore {
    pub fn reset(&mut self, snapshot: Option<&UsageSnapshot>) {
        let mut buckets = Vec::new();
        let mut index = HashMap::new();
        for b in snapshot.map(|s| s.buckets.as_slice()).unwrap_or_default() {
            upsert(&mut buckets, &mut index, b);
        }
        self.buckets = Arc::new(buckets);
        self.index = Arc::new(index);
        self.roots = Arc::new(snapshot.and_then(|s| s.roots.clone()).unwrap_or_default());
        if let Some(s) = snapshot {
            self.scan = Some(s.scan.clone());
        }
        self.received = snapshot.is_some();
    }

    pub fn update(&mut self, list: &[UsageBucket]) {
        if list.is_empty() {
            return;
        }
        let buckets = Arc::make_mut(&mut self.buckets);
        let index = Arc::make_mut(&mut self.index);
        for b in list {
            upsert(buckets, index, b);
        }
    }

    pub fn set_roots(&mut self, added: &Dict<String>) {
        if added.is_empty() {
            return;
        }
        let roots = Arc::make_mut(&mut self.roots);
        for (k, v) in added {
            roots.insert(k.clone(), v.clone());
        }
    }

    pub fn set_scan(&mut self, scan: &UsageScan) {
        self.scan = Some(scan.clone());
    }

    pub fn has_data(&self) -> bool {
        !self.buckets.is_empty()
    }
}

fn upsert(buckets: &mut Vec<UsageBucket>, index: &mut HashMap<String, usize>, b: &UsageBucket) {
    match index.get(&b.key) {
        Some(&i) => buckets[i] = b.clone(),
        None => {
            index.insert(b.key.clone(), buckets.len());
            buckets.push(b.clone());
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct HistoryStore {
    pub sessions: Arc<Vec<SessionRecord>>,
    pub loaded: bool,
    pub timeline: Option<Arc<DayTimeline>>,
    pub heatmap: Option<Arc<UsageHeatmap>>,
    pub tool_stats: Option<Arc<ToolStats>>,
    pub prompt_search: Option<Arc<super::PromptSearchStore>>,
}

impl HistoryStore {
    pub fn set_sessions(&mut self, list: &[SessionRecord]) {
        self.sessions = Arc::new(list.to_vec());
        self.loaded = true;
    }

    pub fn add(&mut self, record: &SessionRecord) {
        if !self.loaded {
            return;
        }
        let mut next = Vec::with_capacity(self.sessions.len() + 1);
        next.push(record.clone());
        next.extend(self.sessions.iter().filter(|r| r.id != record.id).cloned());
        self.sessions = Arc::new(next);
    }

    pub fn invalidate(&mut self) {
        self.loaded = false;
    }
}
