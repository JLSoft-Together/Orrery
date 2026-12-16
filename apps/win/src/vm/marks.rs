use super::dto::Terminal;
use super::dto_marks::SnoozeEntry;
use std::collections::{BTreeMap, HashMap};

pub const SNOOZE_SHORT_MIN: i64 = 15;
pub const SNOOZE_LONG_MIN: i64 = 60;
pub const NOTE_MAX: usize = 1000;
pub const LOCAL_NOTES_MAX: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalSnooze {
    pub until_ms: i64,
    pub since: Option<String>,
}

fn since_of(t: &Terminal) -> Option<&str> {
    t.status_since.as_deref().or(t.last_activity_at.as_deref())
}

fn holds(until_ms: i64, since: Option<&str>, t: &Terminal, now_ms: i64) -> bool {
    until_ms > now_ms && since.is_none_or(|s| Some(s) == since_of(t))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snoozes {
    local: HashMap<String, LocalSnooze>,
}

impl Snoozes {
    pub fn set(&mut self, t: &Terminal, minutes: Option<i64>, now_ms: i64) {
        match minutes {
            Some(m) if m > 0 => {
                let entry = LocalSnooze { until_ms: now_ms + m * 60_000, since: since_of(t).map(str::to_owned) };
                self.local.insert(t.id.clone(), entry);
            }
            _ => {
                self.local.remove(&t.id);
            }
        }
    }

    pub fn until(&self, t: &Terminal, core: &BTreeMap<String, SnoozeEntry>, now_ms: i64) -> Option<i64> {
        let local = self.local.get(&t.id).filter(|e| holds(e.until_ms, e.since.as_deref(), t, now_ms)).map(|e| e.until_ms);
        let remote = core.get(&t.id).map(|e| (e.until as i64, e.since.as_deref())).filter(|(u, s)| holds(*u, *s, t, now_ms)).map(|(u, _)| u);
        local.max(remote)
    }

    pub fn prune(&mut self, terminals: &[Terminal], now_ms: i64) -> bool {
        let before = self.local.len();
        self.local.retain(|id, e| terminals.iter().find(|t| &t.id == id).is_some_and(|t| holds(e.until_ms, e.since.as_deref(), t, now_ms)));
        before != self.local.len()
    }

    pub fn is_empty(&self) -> bool {
        self.local.is_empty()
    }
}

pub fn pin_key(machine: &str, id: &str) -> String {
    if machine == super::machines::LOCAL_ID { id.to_owned() } else { format!("{machine}\u{1}{id}") }
}

pub fn migrate_pin_keys(order: &mut [String], in_local: impl Fn(&str) -> bool, peer_of: impl Fn(&str) -> Option<String>) -> bool {
    let mut changed = false;
    for key in order.iter_mut() {
        if key.contains('\u{1}') || in_local(key) {
            continue;
        }
        if let Some(machine) = peer_of(key) {
            *key = pin_key(&machine, key);
            changed = true;
        }
    }
    changed
}

pub fn clean_note(raw: &str) -> Option<String> {
    let s: String = raw.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let s = s.trim();
    (!s.is_empty()).then(|| s.chars().take(NOTE_MAX).collect())
}

pub fn set_local_note(notes: &mut BTreeMap<String, String>, id: &str, note: Option<String>) {
    match note {
        Some(n) => {
            notes.insert(id.to_owned(), n);
        }
        None => {
            notes.remove(id);
        }
    }
    while notes.len() > LOCAL_NOTES_MAX {
        let Some(first) = notes.keys().next().cloned() else { break };
        notes.remove(&first);
    }
}

pub fn move_pin(order: &mut Vec<String>, id: &str, before: &str) -> bool {
    if id == before || !order.iter().any(|p| p == before) {
        return false;
    }
    let Some(from) = order.iter().position(|p| p == id) else { return false };
    let item = order.remove(from);
    let at = order.iter().position(|p| p == before).unwrap_or(order.len());
    order.insert(at, item);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn term(id: &str, since: &str) -> Terminal {
        Terminal { id: id.into(), status: "waiting".into(), status_since: Some(since.into()), ..Default::default() }
    }

    #[test]
    fn snooze_expires_and_releases_when_wait_changes() {
        let mut s = Snoozes::default();
        let t = term("a", "s1");
        s.set(&t, Some(SNOOZE_SHORT_MIN), 0);
        let core = BTreeMap::new();
        assert_eq!(s.until(&t, &core, 1), Some(15 * 60_000));
        assert_eq!(s.until(&t, &core, 15 * 60_000), None);
        assert_eq!(s.until(&term("a", "s2"), &core, 1), None);
        assert!(s.prune(&[term("a", "s2")], 1));
        assert!(s.is_empty());
        let remote: BTreeMap<String, SnoozeEntry> = [("a".to_owned(), SnoozeEntry { until: 9e6, since: None })].into();
        assert_eq!(s.until(&t, &remote, 1), Some(9_000_000));
        s.set(&t, Some(SNOOZE_LONG_MIN), 0);
        s.set(&t, None, 0);
        assert!(s.is_empty());
    }

    #[test]
    fn notes_are_cleaned_and_capped() {
        assert_eq!(clean_note("  hi\nthere "), Some("hi there".into()));
        assert_eq!(clean_note("   "), None);
        assert_eq!(clean_note(&"x".repeat(2000)).map(|n| n.len()), Some(NOTE_MAX));
        let mut m = BTreeMap::new();
        for i in 0..(LOCAL_NOTES_MAX + 3) {
            set_local_note(&mut m, &format!("{i:04}"), Some("n".into()));
        }
        assert_eq!(m.len(), LOCAL_NOTES_MAX);
        set_local_note(&mut m, "0100", None);
        assert!(!m.contains_key("0100"));
    }

    #[test]
    fn pin_keys_are_machine_scoped_and_local_stays_plain() {
        assert_eq!(pin_key("local", "a"), "a");
        assert_ne!(pin_key("m1", "a"), pin_key("local", "a"));
        assert_ne!(pin_key("m1", "a"), pin_key("m2", "a"));
    }

    #[test]
    fn pins_move_before_target() {
        let mut o: Vec<String> = ["a", "b", "c"].map(String::from).to_vec();
        assert!(move_pin(&mut o, "c", "a"));
        assert_eq!(o, ["c", "a", "b"]);
        assert!(move_pin(&mut o, "c", "b"));
        assert_eq!(o, ["a", "c", "b"]);
        assert!(!move_pin(&mut o, "a", "a"));
        assert!(!move_pin(&mut o, "z", "a"));
    }
}
