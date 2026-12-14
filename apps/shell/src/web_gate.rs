use std::collections::HashMap;
use std::sync::{mpsc, Condvar, Mutex};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::state::lock;

pub const PARK_MAX: Duration = Duration::from_secs(180);

pub type Replies = Mutex<HashMap<String, mpsc::Sender<Value>>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Miss {
    NoWindow,
    Loading,
    NoReply,
}

impl Miss {
    pub fn code(self) -> &'static str {
        match self {
            Miss::NoWindow => "offline",
            Miss::Loading => "loading",
            Miss::NoReply => "noReply",
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Answer {
    Reply(Value),
    Slow,
    Failed(Miss),
}

struct Parked {
    rx: mpsc::Receiver<Value>,
    payload: Value,
    sent_in: Option<u64>,
    at: Instant,
}

#[derive(Default)]
struct Page {
    ready: bool,
    load: u64,
}

#[derive(Default)]
pub struct WebGate {
    page: Mutex<Page>,
    cv: Condvar,
    parked: Mutex<HashMap<String, Parked>>,
}

impl WebGate {
    pub fn set_ready(&self, on: bool) {
        let mut p = lock(&self.page);
        if !on && p.ready {
            p.load += 1;
        }
        p.ready = on;
        self.cv.notify_all();
    }

    pub fn page_started(&self) {
        let mut p = lock(&self.page);
        p.load += 1;
        p.ready = false;
        self.cv.notify_all();
    }

    fn wait_ready(&self, until: Instant) -> Option<u64> {
        let mut p = lock(&self.page);
        while !p.ready {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return None;
            }
            p = match self.cv.wait_timeout(p, left) {
                Ok((g, _)) => g,
                Err(e) => e.into_inner().0,
            };
        }
        Some(p.load)
    }

    fn load(&self) -> u64 {
        lock(&self.page).load
    }

    pub fn ask(&self, replies: &Replies, id: &str, payload: Value, wait: Duration, park: bool, emit: &dyn Fn(Value) -> bool) -> Answer {
        let until = Instant::now() + wait;
        let (tx, rx) = mpsc::channel();
        lock(replies).insert(id.to_owned(), tx);
        let Some(load) = self.wait_ready(until) else {
            if park {
                self.park(replies, id, Parked { rx, payload, sent_in: None, at: Instant::now() });
                return Answer::Slow;
            }
            lock(replies).remove(id);
            return Answer::Failed(Miss::Loading);
        };
        if !emit(payload.clone()) {
            lock(replies).remove(id);
            return Answer::Failed(Miss::NoWindow);
        }
        match rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(v) => {
                lock(replies).remove(id);
                Answer::Reply(v)
            }
            Err(_) if park => {
                self.park(replies, id, Parked { rx, payload, sent_in: Some(load), at: Instant::now() });
                Answer::Slow
            }
            Err(_) => {
                lock(replies).remove(id);
                Answer::Failed(Miss::NoReply)
            }
        }
    }

    pub fn resume(&self, replies: &Replies, id: &str, wait: Duration, emit: &dyn Fn(Value) -> bool) -> Result<Value, Miss> {
        let Some(mut p) = lock(&self.parked).remove(id) else { return Err(Miss::NoReply) };
        let until = Instant::now() + wait;
        let out = self.finish(&mut p, until, emit);
        lock(replies).remove(id);
        out
    }

    fn finish(&self, p: &mut Parked, until: Instant, emit: &dyn Fn(Value) -> bool) -> Result<Value, Miss> {
        loop {
            if p.sent_in != Some(self.load()) {
                let Some(load) = self.wait_ready(until) else { return Err(Miss::Loading) };
                if !emit(p.payload.clone()) {
                    return Err(Miss::NoWindow);
                }
                p.sent_in = Some(load);
            }
            let left = until.saturating_duration_since(Instant::now());
            let step = left.min(Duration::from_millis(500));
            match p.rx.recv_timeout(step) {
                Ok(v) => return Ok(v),
                Err(mpsc::RecvTimeoutError::Disconnected) => return Err(Miss::NoReply),
                Err(mpsc::RecvTimeoutError::Timeout) if left <= step => return Err(Miss::NoReply),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
    }

    fn park(&self, replies: &Replies, id: &str, p: Parked) {
        let now = Instant::now();
        let mut parked = lock(&self.parked);
        let old: Vec<String> = parked.iter().filter(|(_, v)| now.duration_since(v.at) > PARK_MAX).map(|(k, _)| k.clone()).collect();
        for k in old {
            parked.remove(&k);
            lock(replies).remove(&k);
        }
        parked.insert(id.to_owned(), p);
    }

    #[cfg(test)]
    pub fn parked(&self) -> usize {
        lock(&self.parked).len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    fn reply_later(replies: &Arc<Replies>, id: &str, after: Duration, v: Value) {
        let (r, id) = (replies.clone(), id.to_owned());
        std::thread::spawn(move || {
            std::thread::sleep(after);
            if let Some(tx) = lock(&r).remove(&id) {
                let _ = tx.send(v);
            }
        });
    }

    #[test]
    fn a_ready_page_answers_at_once() {
        let gate = WebGate::default();
        gate.set_ready(true);
        let replies: Arc<Replies> = Arc::default();
        let r = replies.clone();
        let emit = move |p: Value| {
            if let Some(tx) = lock(&r).remove(p["id"].as_str().unwrap_or("")) {
                let _ = tx.send(json!({ "ok": true }));
            }
            true
        };
        assert_eq!(gate.ask(&replies, "a", json!({ "id": "a" }), Duration::from_secs(1), true, &emit), Answer::Reply(json!({ "ok": true })));
        assert!(lock(&replies).is_empty());
    }

    #[test]
    fn a_page_still_loading_queues_the_request_until_it_is_ready() {
        let gate = Arc::new(WebGate::default());
        let replies: Arc<Replies> = Arc::default();
        let sent = Arc::new(AtomicUsize::new(0));
        let s = sent.clone();
        let emit = move |_p: Value| {
            s.fetch_add(1, Ordering::SeqCst);
            true
        };
        assert_eq!(gate.ask(&replies, "b", json!({ "id": "b" }), Duration::from_millis(30), true, &emit), Answer::Slow);
        assert_eq!(sent.load(Ordering::SeqCst), 0);
        let g = gate.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            g.set_ready(true);
        });
        reply_later(&replies, "b", Duration::from_millis(150), json!({ "ok": true, "late": 1 }));
        assert_eq!(gate.resume(&replies, "b", Duration::from_secs(3), &emit), Ok(json!({ "ok": true, "late": 1 })));
        assert_eq!(sent.load(Ordering::SeqCst), 1);
        assert_eq!(gate.parked(), 0);
    }

    #[test]
    fn a_slow_page_keeps_the_same_request_and_does_not_send_it_twice() {
        let gate = WebGate::default();
        gate.set_ready(true);
        let replies: Arc<Replies> = Arc::default();
        let sent = Arc::new(AtomicUsize::new(0));
        let s = sent.clone();
        let emit = move |_p: Value| {
            s.fetch_add(1, Ordering::SeqCst);
            true
        };
        assert_eq!(gate.ask(&replies, "c", json!({ "id": "c" }), Duration::from_millis(20), true, &emit), Answer::Slow);
        reply_later(&replies, "c", Duration::from_millis(60), json!({ "ok": true }));
        assert_eq!(gate.resume(&replies, "c", Duration::from_secs(3), &emit), Ok(json!({ "ok": true })));
        assert_eq!(sent.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_reloaded_page_gets_the_request_again() {
        let gate = Arc::new(WebGate::default());
        gate.set_ready(true);
        let replies: Arc<Replies> = Arc::default();
        let sent = Arc::new(AtomicUsize::new(0));
        let s = sent.clone();
        let emit = move |_p: Value| {
            s.fetch_add(1, Ordering::SeqCst);
            true
        };
        assert_eq!(gate.ask(&replies, "d", json!({ "id": "d" }), Duration::from_millis(10), true, &emit), Answer::Slow);
        gate.page_started();
        let g = gate.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(40));
            g.set_ready(true);
        });
        reply_later(&replies, "d", Duration::from_millis(120), json!({ "ok": true }));
        assert_eq!(gate.resume(&replies, "d", Duration::from_secs(3), &emit), Ok(json!({ "ok": true })));
        assert_eq!(sent.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn misses_say_why() {
        let gate = WebGate::default();
        let replies: Replies = Mutex::default();
        let emit = |_p: Value| true;
        assert_eq!(gate.ask(&replies, "e", json!({}), Duration::from_millis(10), false, &emit), Answer::Failed(Miss::Loading));
        gate.set_ready(true);
        assert_eq!(gate.ask(&replies, "f", json!({}), Duration::from_millis(10), false, &emit), Answer::Failed(Miss::NoReply));
        assert_eq!(gate.ask(&replies, "g", json!({}), Duration::from_millis(10), false, &|_p: Value| false), Answer::Failed(Miss::NoWindow));
        assert_eq!(gate.ask(&replies, "h", json!({}), Duration::from_millis(10), true, &emit), Answer::Slow);
        assert_eq!(gate.resume(&replies, "h", Duration::from_millis(20), &emit), Err(Miss::NoReply));
        assert_eq!(gate.resume(&replies, "zz", Duration::from_millis(20), &emit), Err(Miss::NoReply));
        assert!(lock(&replies).is_empty());
        assert_eq!((Miss::NoWindow.code(), Miss::Loading.code(), Miss::NoReply.code()), ("offline", "loading", "noReply"));
    }
}
