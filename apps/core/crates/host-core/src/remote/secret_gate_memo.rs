use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::sync::lock;

pub const KEEP: Duration = Duration::from_secs(300);
const WAIT: Duration = Duration::from_secs(200);

#[derive(Default)]
struct Slot {
    done: Mutex<Option<(Value, Option<String>, Instant)>>,
    ready: Condvar,
}

#[derive(Default)]
pub struct Memo {
    slots: Mutex<HashMap<String, Arc<Slot>>>,
}

struct Open<'a> {
    memo: &'a Memo,
    key: &'a str,
    slot: Arc<Slot>,
}

impl Open<'_> {
    fn close(&self, out: Value, next: Option<String>) {
        let keep = next.is_some();
        *lock(&self.slot.done) = Some((out, next, Instant::now()));
        if !keep {
            self.memo.forget(self.key, &self.slot);
        }
        self.slot.ready.notify_all();
    }
}

impl Drop for Open<'_> {
    fn drop(&mut self) {
        if lock(&self.slot.done).is_none() {
            self.close(json!({ "error": "internal" }), None);
        }
    }
}

enum Turn {
    Mine(Arc<Slot>),
    Wait(Arc<Slot>),
    Past(Arc<Slot>, Value, Option<String>),
}

impl Memo {
    fn forget(&self, key: &str, slot: &Arc<Slot>) {
        let mut slots = lock(&self.slots);
        if slots.get(key).is_some_and(|s| Arc::ptr_eq(s, slot)) {
            slots.remove(key);
        }
    }

    fn turn(&self, key: &str) -> Turn {
        let mut slots = lock(&self.slots);
        slots.retain(|_, s| lock(&s.done).as_ref().is_none_or(|(_, _, at)| at.elapsed() < KEEP));
        if let Some(slot) = slots.get(key).cloned() {
            let past = lock(&slot.done).clone();
            return match past {
                Some((out, next, _)) => Turn::Past(slot, out, next),
                None => Turn::Wait(slot),
            };
        }
        let slot = Arc::new(Slot::default());
        slots.insert(key.to_owned(), slot.clone());
        Turn::Mine(slot)
    }

    pub fn run(&self, key: &str, now: impl Fn() -> Option<String>, work: impl FnOnce() -> (Value, Option<String>)) -> Value {
        loop {
            match self.turn(key) {
                Turn::Mine(slot) => {
                    let open = Open { memo: self, key, slot };
                    let (out, next) = work();
                    open.close(out.clone(), next);
                    return out;
                }
                Turn::Wait(slot) => {
                    let held = lock(&slot.done);
                    let Ok((held, _)) = slot.ready.wait_timeout_while(held, WAIT, |d| d.is_none()) else { return json!({ "error": "internal" }) };
                    match held.as_ref() {
                        Some((out, next, _)) if next.is_some() || out["raw"]["ok"] == true => return out.clone(),
                        Some(_) => {}
                        None => return json!({ "error": "timeout" }),
                    }
                }
                Turn::Past(slot, out, next) => {
                    if next.is_some() && now() == next {
                        return out;
                    }
                    self.forget(key, &slot);
                }
            }
        }
    }
}
