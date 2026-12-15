use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const QUEUE_MAX_ITEMS: usize = 50;
pub const QUEUE_MAX_TEXT: usize = 20_000;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QueueItem {
    pub id: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PaneQueue {
    pub items: Vec<QueueItem>,
    pub paused: bool,
}

fn clean(text: &str) -> String {
    text.trim().chars().take(QUEUE_MAX_TEXT).collect()
}

impl PaneQueue {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn add(&mut self, text: &str, id: &str) -> bool {
        let text = clean(text);
        if text.is_empty() || self.items.len() >= QUEUE_MAX_ITEMS {
            return false;
        }
        self.items.push(QueueItem { id: id.to_owned(), text });
        true
    }

    pub fn edit_item(&mut self, id: &str, text: &str) {
        let text = clean(text);
        if text.is_empty() {
            self.remove(id);
            return;
        }
        if let Some(it) = self.items.iter_mut().find(|it| it.id == id) {
            it.text = text;
        }
    }

    pub fn remove(&mut self, id: &str) {
        self.items.retain(|it| it.id != id);
    }

    pub fn move_item(&mut self, id: &str, delta: i32) {
        let Some(from) = self.items.iter().position(|it| it.id == id) else { return };
        let last = self.items.len() as i64 - 1;
        let to = (from as i64 + delta as i64).clamp(0, last) as usize;
        if to != from {
            let it = self.items.remove(from);
            self.items.insert(to, it);
        }
    }

    pub fn move_up(&mut self, id: &str) {
        self.move_item(id, -1);
    }

    pub fn move_down(&mut self, id: &str) {
        self.move_item(id, 1);
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    pub fn take_next(&mut self) -> Option<QueueItem> {
        (!self.items.is_empty()).then(|| self.items.remove(0))
    }

    pub fn sanitize(&mut self) {
        self.items.retain(|it| !it.text.trim().is_empty());
        self.items.truncate(QUEUE_MAX_ITEMS);
        for it in &mut self.items {
            if it.text.chars().count() > QUEUE_MAX_TEXT {
                it.text = it.text.chars().take(QUEUE_MAX_TEXT).collect();
            }
        }
    }
}

pub fn turn_ended(prev: Option<&str>, next: Option<&str>) -> bool {
    prev == Some("working") && next == Some("idle")
}

pub fn should_auto_fill(q: &PaneQueue, prev: Option<&str>, next: Option<&str>) -> bool {
    !q.paused && !q.items.is_empty() && turn_ended(prev, next)
}

pub fn prune(map: &mut BTreeMap<String, PaneQueue>, live_keys: &[String]) {
    map.retain(|k, q| live_keys.iter().any(|l| l == k) && (!q.items.is_empty() || q.paused));
}

pub fn parse_queue(raw: &str) -> PaneQueue {
    let mut q: PaneQueue = serde_json::from_str(raw).unwrap_or_default();
    q.sanitize();
    q
}

pub fn serialize_queue(q: &PaneQueue) -> Option<String> {
    (!q.items.is_empty() || q.paused).then(|| serde_json::to_string(q).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn three() -> PaneQueue {
        let mut q = PaneQueue::default();
        q.add("a", "1");
        q.add("b", "2");
        q.add("c", "3");
        q
    }

    fn ids(q: &PaneQueue) -> Vec<&str> {
        q.items.iter().map(|i| i.id.as_str()).collect()
    }

    #[test]
    fn adds_trimmed_items_and_skips_blanks_and_overflow() {
        let mut q = PaneQueue::default();
        assert!(q.add("  hi  ", "x"));
        assert_eq!(q.items, vec![QueueItem { id: "x".into(), text: "hi".into() }]);
        assert!(!q.add("   ", "y"));
        let mut q = PaneQueue::default();
        for i in 0..QUEUE_MAX_ITEMS + 3 {
            q.add(&format!("p{i}"), &i.to_string());
        }
        assert_eq!(q.len(), QUEUE_MAX_ITEMS);
        let mut q = PaneQueue::default();
        q.add(&"x".repeat(QUEUE_MAX_TEXT + 5), "big");
        assert_eq!(q.items[0].text.chars().count(), QUEUE_MAX_TEXT);
    }

    #[test]
    fn edits_and_removes() {
        let mut q = three();
        q.edit_item("2", " B ");
        assert_eq!(q.items.iter().map(|i| i.text.as_str()).collect::<Vec<_>>(), vec!["a", "B", "c"]);
        q.edit_item("2", "");
        assert_eq!(ids(&q), vec!["1", "3"]);
        q.remove("1");
        assert_eq!(ids(&q), vec!["3"]);
    }

    #[test]
    fn moves_items_and_clamps_at_the_ends() {
        let mut q = three();
        q.move_up("3");
        assert_eq!(ids(&q), vec!["1", "3", "2"]);
        let mut q = three();
        q.move_down("1");
        assert_eq!(ids(&q), vec!["2", "1", "3"]);
        let mut q = three();
        q.move_up("1");
        assert_eq!(q, three());
        q.move_item("2", 9);
        assert_eq!(ids(&q), vec!["1", "3", "2"]);
        q.move_item("zz", 1);
        assert_eq!(ids(&q), vec!["1", "3", "2"]);
    }

    #[test]
    fn takes_the_head_item() {
        let mut q = three();
        assert_eq!(q.take_next(), Some(QueueItem { id: "1".into(), text: "a".into() }));
        assert_eq!(ids(&q), vec!["2", "3"]);
        assert_eq!(PaneQueue::default().take_next(), None);
    }

    #[test]
    fn fills_only_on_a_working_to_idle_edge_while_not_paused() {
        assert!(turn_ended(Some("working"), Some("idle")));
        assert!(!turn_ended(Some("working"), Some("waiting")));
        assert!(!turn_ended(Some("idle"), Some("idle")));
        assert!(!turn_ended(None, Some("idle")));
        assert!(should_auto_fill(&three(), Some("working"), Some("idle")));
        let mut p = three();
        p.set_paused(true);
        assert!(!should_auto_fill(&p, Some("working"), Some("idle")));
        assert!(!should_auto_fill(&PaneQueue::default(), Some("working"), Some("idle")));
    }

    #[test]
    fn round_trips_storage_and_rejects_junk() {
        let mut q = three();
        q.set_paused(true);
        assert_eq!(parse_queue(&serialize_queue(&q).unwrap()), q);
        assert_eq!(serialize_queue(&PaneQueue::default()), None);
        assert_eq!(parse_queue("{bad"), PaneQueue::default());
        let q = parse_queue(r#"{"items":[{"id":"a","text":" "},{"id":"b","text":"ok"}]}"#);
        assert_eq!(q.items, vec![QueueItem { id: "b".into(), text: "ok".into() }]);
    }

    #[test]
    fn prunes_dead_and_empty_queues() {
        let mut map = BTreeMap::new();
        map.insert("a".to_owned(), three());
        map.insert("b".to_owned(), three());
        map.insert("c".to_owned(), PaneQueue::default());
        prune(&mut map, &["a".to_owned(), "c".to_owned()]);
        assert_eq!(map.keys().collect::<Vec<_>>(), vec!["a"]);
    }
}
