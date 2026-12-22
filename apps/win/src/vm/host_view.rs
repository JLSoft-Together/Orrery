use super::history_feed::HistoryFeed;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct HostHeader {
    pub needs: u32,
    pub running: u32,
    pub idle: u32,
    pub ended: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CheckoutHeadView {
    pub key: String,
    pub path: Option<String>,
    pub branch: Option<String>,
    pub items: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RailHeadView {
    pub key: String,
    pub name: String,
    pub root: Option<String>,
    pub checkouts: Vec<CheckoutHeadView>,
    pub live: bool,
    pub active: bool,
    pub needs: usize,
    pub failed: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RailPart {
    pub heads: Option<Vec<RailHeadView>>,
    pub upserted: Vec<(String, Value)>,
    pub removed: Vec<String>,
    pub order: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InboxEntry {
    pub id: String,
    pub stamp: String,
    pub reason: String,
    pub terminal_id: Option<String>,
    pub pane_key: Option<String>,
    pub question: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostFeed {
    pub notify: Option<Box<Value>>,
    pub stale: Option<bool>,
    pub order: Option<Vec<String>>,
    pub header: Option<HostHeader>,
    pub rail: Option<RailPart>,
    pub inbox: Option<Vec<InboxEntry>>,
    pub usage: Option<Value>,
    pub history: HistoryFeed,
}

impl HostFeed {
    pub fn is_empty(&self) -> bool {
        *self == HostFeed::default()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostView {
    pub stale: bool,
    pub header_seen: bool,
    pub inbox_seen: bool,
    pub usage_rev: u64,
    pub order: Vec<String>,
    pub header: HostHeader,
    pub heads: Vec<RailHeadView>,
    pub rail_items: BTreeMap<String, Value>,
    pub rail_order: Vec<String>,
    pub inbox: Vec<InboxEntry>,
    pub usage: Option<Value>,
    pub history: HistoryFeed,
    pub history_rev: u64,
}

fn replace<T: PartialEq>(slot: &mut T, next: T) -> bool {
    if *slot == next {
        return false;
    }
    *slot = next;
    true
}

impl HostView {
    pub fn apply(&mut self, feed: HostFeed) -> bool {
        let mut changed = false;
        if let Some(s) = feed.stale {
            changed |= std::mem::replace(&mut self.stale, s) != s;
        }
        if let Some(o) = feed.order {
            changed |= replace(&mut self.order, o);
        }
        if let Some(h) = feed.header {
            changed |= replace(&mut self.header, h);
            changed |= !std::mem::replace(&mut self.header_seen, true);
        }
        if let Some(r) = feed.rail {
            changed |= self.apply_rail(r);
        }
        if let Some(i) = feed.inbox {
            changed |= replace(&mut self.inbox, i);
            changed |= !std::mem::replace(&mut self.inbox_seen, true);
        }
        if let Some(u) = feed.usage {
            if self.usage.as_ref() != Some(&u) {
                self.usage_rev += 1;
                changed = true;
            }
            self.usage = Some(u);
        }
        if self.history.merge(feed.history) {
            self.history_rev += 1;
            changed = true;
        }
        changed
    }

    fn apply_rail(&mut self, r: RailPart) -> bool {
        let mut changed = false;
        if let Some(h) = r.heads {
            changed |= replace(&mut self.heads, h);
        }
        for k in r.removed {
            changed |= self.rail_items.remove(&k).is_some();
        }
        for (k, v) in r.upserted {
            changed |= self.rail_items.insert(k, v.clone()).as_ref() != Some(&v);
        }
        if let Some(o) = r.order {
            changed |= replace(&mut self.rail_order, o);
        }
        let items = &self.rail_items;
        self.rail_order.retain(|k| items.contains_key(k));
        changed
    }

    pub fn needs(&self) -> usize {
        self.inbox.iter().filter(|e| matches!(e.reason.as_str(), "menu" | "permission" | "question")).count()
    }

    pub fn entry_for(&self, terminal_id: &str) -> Option<&InboxEntry> {
        self.inbox.iter().find(|e| e.terminal_id.as_deref() == Some(terminal_id))
    }

    pub fn pane_of(&self, terminal_id: &str) -> Option<&str> {
        self.entry_for(terminal_id).and_then(|e| e.pane_key.as_deref())
    }

    pub fn today_volume(&self) -> Option<u64> {
        self.usage.as_ref()?.get("todayTokens")?.as_u64()
    }

    pub fn live_terminals(&self) -> Option<usize> {
        self.header_seen.then(|| (self.header.needs + self.header.running + self.header.idle) as usize)
    }

    pub fn head_needs(&self) -> usize {
        self.heads.iter().map(|h| h.needs).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn entry(id: &str, reason: &str, terminal: &str, pane: Option<&str>) -> InboxEntry {
        InboxEntry { id: id.into(), stamp: String::new(), reason: reason.into(), terminal_id: Some(terminal.into()), pane_key: pane.map(Into::into), question: None }
    }

    #[test]
    fn feeds_merge_and_keep_what_they_do_not_carry() {
        let mut v = HostView::default();
        v.apply(HostFeed { stale: Some(true), header: Some(HostHeader { needs: 2, running: 1, idle: 0, ended: 4 }), ..HostFeed::default() });
        v.apply(HostFeed { order: Some(vec!["b".into(), "a".into()]), ..HostFeed::default() });
        assert!(v.stale);
        assert_eq!(v.header.needs, 2);
        assert_eq!(v.order, ["b", "a"]);
        assert!(v.apply(HostFeed { stale: Some(false), ..HostFeed::default() }));
        assert!(!v.apply(HostFeed { stale: Some(false), ..HostFeed::default() }));
        assert!(!v.stale && v.header.ended == 4);
    }

    #[test]
    fn rail_delta_upserts_removes_and_prunes_order() {
        let mut v = HostView::default();
        let part = RailPart {
            heads: Some(vec![RailHeadView { key: "p".into(), needs: 2, ..Default::default() }, RailHeadView { key: "q".into(), needs: 1, ..Default::default() }]),
            upserted: vec![("r1".into(), json!({"k": 1})), ("r2".into(), json!({"k": 2}))],
            order: Some(vec!["r1".into(), "r2".into()]),
            ..RailPart::default()
        };
        v.apply(HostFeed { rail: Some(part), ..HostFeed::default() });
        assert_eq!(v.head_needs(), 3);
        assert_eq!(v.rail_order, ["r1", "r2"]);
        v.apply(HostFeed { rail: Some(RailPart { removed: vec!["r1".into()], upserted: vec![("r2".into(), json!({"k": 9}))], ..RailPart::default() }), ..HostFeed::default() });
        assert_eq!(v.rail_order, ["r2"]);
        assert_eq!(v.rail_items["r2"]["k"], 9);
        assert_eq!(v.heads.len(), 2);
    }

    #[test]
    fn inbox_counts_only_questions_and_maps_pane_keys() {
        let mut v = HostView::default();
        v.apply(HostFeed {
            inbox: Some(vec![entry("1", "menu", "t1", Some("pane-a")), entry("2", "done", "t2", None), entry("3", "permission", "t3", Some("pane-c"))]),
            ..HostFeed::default()
        });
        assert_eq!(v.needs(), 2);
        assert_eq!(v.pane_of("t1"), Some("pane-a"));
        assert_eq!(v.pane_of("t2"), None);
        assert!(v.entry_for("zz").is_none());
    }

    #[test]
    fn usage_volume_reads_the_host_view_only_when_present() {
        let mut v = HostView::default();
        assert_eq!(v.today_volume(), None);
        v.apply(HostFeed { usage: Some(json!({"todayTokens": 1234})), ..HostFeed::default() });
        assert_eq!(v.today_volume(), Some(1234));
        assert!(HostFeed::default().is_empty());
    }

    #[test]
    fn header_and_heads_parse_from_host_json() {
        let h: HostHeader = serde_json::from_value(json!({"needs": 3, "running": 2, "worst": null, "worstStale": false})).unwrap_or_default();
        assert_eq!((h.needs, h.running, h.idle), (3, 2, 0));
        let r: RailHeadView = serde_json::from_value(json!({"key": "k", "name": "N", "needs": 1, "tabKeys": []})).unwrap_or_default();
        assert_eq!((r.key.as_str(), r.needs), ("k", 1));
    }
}
