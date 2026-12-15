use std::collections::BTreeMap;
use std::sync::Arc;

use core_store::extra::{ToolSpan, ToolSpansData};

use super::time::parse_ms;

pub const KEEP_MS: f64 = 2.0 * 60.0 * 60_000.0;
pub const PRUNE_EVERY_MS: u64 = 60_000;

type Bucket = BTreeMap<String, Arc<ToolSpan>>;

#[derive(Debug, Clone, Default)]
pub struct ToolSpans {
    by_terminal: BTreeMap<String, Arc<Bucket>>,
    version: u64,
}

impl ToolSpans {
    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn touch(&mut self) {
        self.version += 1;
    }

    fn put(&mut self, span: &ToolSpan) {
        let bucket = Arc::make_mut(self.by_terminal.entry(span.terminal_id.clone()).or_default());
        if bucket.get(&span.id).is_some_and(|prev| prev.end.is_some() && span.end.is_none()) {
            return;
        }
        bucket.insert(span.id.clone(), Arc::new(span.clone()));
    }

    pub fn upsert(&mut self, span: &ToolSpan) {
        self.put(span);
    }

    pub fn apply_data(&mut self, data: &ToolSpansData) {
        let since = data.since.as_deref().map(parse_ms);
        let in_range = |s: &ToolSpan| match (since, s.end.as_deref()) {
            (None, _) | (_, None) => true,
            (Some(since), Some(end)) => parse_ms(end) >= since,
        };
        let scope: Vec<String> = match &data.terminal_id {
            Some(id) => vec![id.clone()],
            None => self.by_terminal.keys().cloned().collect(),
        };
        let mut closed: BTreeMap<String, Arc<ToolSpan>> = BTreeMap::new();
        for id in scope {
            let Some(bucket) = self.by_terminal.get_mut(&id) else { continue };
            let bucket = Arc::make_mut(bucket);
            let gone: Vec<String> = bucket.iter().filter(|(_, s)| in_range(s)).map(|(k, _)| k.clone()).collect();
            for span_id in gone {
                if let Some(s) = bucket.remove(&span_id) {
                    if s.end.is_some() {
                        closed.insert(span_id, s);
                    }
                }
            }
        }
        for s in &data.spans {
            match closed.get(&s.id) {
                Some(local) if s.end.is_none() => {
                    let local = local.clone();
                    self.put(&local);
                }
                _ => self.put(s),
            }
        }
    }

    pub fn remove_terminal(&mut self, terminal_id: &str) -> bool {
        self.by_terminal.remove(terminal_id).is_some()
    }

    pub fn prune(&mut self, now_ms: f64) -> bool {
        let mut changed = false;
        for bucket in self.by_terminal.values_mut() {
            let old: Vec<String> =
                bucket.iter().filter(|(_, s)| s.end.as_deref().is_some_and(|e| parse_ms(e) < now_ms - KEEP_MS)).map(|(k, _)| k.clone()).collect();
            if old.is_empty() {
                continue;
            }
            let bucket = Arc::make_mut(bucket);
            for id in old {
                bucket.remove(&id);
            }
            changed = true;
        }
        if changed {
            self.touch();
        }
        changed
    }

    pub fn terminals(&self) -> impl Iterator<Item = &str> {
        self.by_terminal.keys().map(String::as_str)
    }

    pub fn spans_for(&self, terminal_id: Option<&str>) -> Vec<Arc<ToolSpan>> {
        match terminal_id {
            Some(id) => self.by_terminal.get(id).map(|b| b.values().cloned().collect()).unwrap_or_default(),
            None => self.by_terminal.values().flat_map(|b| b.values().cloned()).collect(),
        }
    }
}
