use std::collections::VecDeque;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;

use super::gate::Latest;

const EARLY_MAX: usize = 32;
const RUN_MAX: usize = 64;

#[derive(Default)]
pub struct Searches {
    running: Latest,
    early: Mutex<VecDeque<String>>,
}

pub fn run_id(query: &Value) -> Option<&str> {
    query.get("run").and_then(Value::as_str).filter(|r| !r.is_empty() && r.len() <= RUN_MAX)
}

pub fn wants_stop(query: &Value) -> bool {
    query.get("cancel") == Some(&Value::Bool(true))
}

fn key_of(sender: u64, run: Option<&str>) -> String {
    run.map_or_else(|| sender.to_string(), |r| format!("{sender}|{r}"))
}

impl Searches {
    pub fn start(&self, sender: u64, run: Option<&str>) -> Option<(String, Arc<AtomicBool>)> {
        let key = key_of(sender, run);
        let mut early = self.early.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(i) = early.iter().position(|k| *k == key) {
            early.remove(i);
            return None;
        }
        let flag = self.running.start(&key);
        Some((key, flag))
    }

    pub fn finish(&self, key: &str, flag: &Arc<AtomicBool>) {
        self.running.finish(key, flag);
    }

    pub fn stop(&self, sender: u64, run: Option<&str>) -> bool {
        let key = key_of(sender, run);
        let mut early = self.early.lock().unwrap_or_else(PoisonError::into_inner);
        if self.running.cancel(&key) {
            return true;
        }
        if run.is_some() {
            if early.len() >= EARLY_MAX {
                early.pop_front();
            }
            early.push_back(key);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::Ordering;

    use serde_json::json;

    use super::*;

    #[test]
    fn stopping_one_run_leaves_the_others_alone() {
        let s = Searches::default();
        let (ka, a) = s.start(1, Some("a")).unwrap();
        let (_, b) = s.start(1, Some("b")).unwrap();
        assert!(!a.load(Ordering::SeqCst));
        assert!(s.stop(1, Some("a")));
        assert!(a.load(Ordering::SeqCst) && !b.load(Ordering::SeqCst));
        s.finish(&ka, &a);
        assert!(!s.stop(2, Some("b")));
        assert!(!b.load(Ordering::SeqCst));
    }

    #[test]
    fn a_stop_that_comes_first_ends_that_run_only_once() {
        let s = Searches::default();
        assert!(!s.stop(1, Some("a")));
        assert!(s.start(1, Some("a")).is_none());
        assert!(s.start(1, Some("a")).is_some());
        for i in 0..EARLY_MAX + 5 {
            s.stop(1, Some(&format!("x{i}")));
        }
        assert_eq!(s.early.lock().unwrap().len(), EARLY_MAX);
        assert!(s.start(1, Some("x0")).is_some());
        assert!(s.start(1, Some("x36")).is_none());
    }

    #[test]
    fn callers_without_a_run_keep_the_old_rule() {
        let s = Searches::default();
        assert!(!s.stop(1, None));
        let (_, old) = s.start(1, None).unwrap();
        let (_, new) = s.start(1, None).unwrap();
        assert!(old.load(Ordering::SeqCst) && !new.load(Ordering::SeqCst));
        assert_eq!(run_id(&json!({ "q": "a" })), None);
        assert_eq!(run_id(&json!({ "run": "r1" })), Some("r1"));
        assert_eq!(run_id(&json!({ "run": "x".repeat(65) })), None);
        assert!(wants_stop(&json!({ "cancel": true })) && !wants_stop(&json!({ "cancel": 1 })));
    }
}
