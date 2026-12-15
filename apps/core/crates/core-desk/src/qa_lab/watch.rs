use super::crash_sig::{crashes, row_of, split_carry, wanted_level, Row};
use super::watch_state::{push_text, remote_alert, sig_value, PushGate, Store};
use super::{clean_label, fail, Mask, EVENT};
use crate::devices::manager::DeviceManager;
use crate::devices::parse::is_ok;
use crate::github::HostIo;
use crate::run::proc::{kill_pid_only, pump_lines};
use crate::util::{now_ms, write_atomic};
use crate::{Caller, Ctx, Emitter, HostLink};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const FILE: &str = "crash-watch.json";
pub const WATCH_MAX: usize = 4;
const FLUSH: Duration = Duration::from_millis(1500);
const BUF_MAX: usize = 600;

struct Live {
    label: String,
    since: i64,
    pid: u32,
    stop: Arc<AtomicBool>,
}

pub struct Watch {
    m: Arc<DeviceManager>,
    emitter: Emitter,
    host: HostLink,
    caller: Caller,
    mask: Mask,
    file: PathBuf,
    store: Mutex<Store>,
    gate: Mutex<PushGate>,
    live: Mutex<HashMap<String, Live>>,
}

impl Watch {
    pub fn new(m: Arc<DeviceManager>, emitter: Emitter, host: HostLink, caller: Caller, mask: Mask, data_dir: &std::path::Path) -> Arc<Self> {
        let file = data_dir.join(FILE);
        let store = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).map(|v| Store::from_value(&v)).unwrap_or_default();
        Arc::new(Watch { m, emitter, host, caller, mask, file, store: Mutex::new(store), gate: Mutex::new(PushGate::default()), live: Mutex::new(HashMap::new()) })
    }

    pub fn state(&self) -> Value {
        let live: Vec<Value> = self.live.lock().unwrap().iter().map(|(id, l)| json!({"device": id, "label": l.label, "since": l.since})).collect();
        let mut sigs: Vec<Value> = self.store.lock().unwrap().list.iter().map(sig_value).collect();
        sigs.sort_by_key(|s| std::cmp::Reverse(s["last"].as_i64().unwrap_or(0)));
        json!({"ok": true, "live": live, "sigs": sigs, "max": WATCH_MAX})
    }

    fn changed(&self, kind: &str, extra: Value) {
        let mut v = json!({"kind": "watch", "type": kind, "state": self.state()});
        if let Value::Object(m) = extra {
            for (k, x) in m {
                v[k] = x;
            }
        }
        self.emitter.emit(EVENT, v);
    }

    pub fn set(self: &Arc<Self>, device: &str, on: bool, label: &str) -> Value {
        if !on {
            let gone = self.live.lock().unwrap().remove(device);
            if let Some(l) = gone {
                l.stop.store(true, Ordering::SeqCst);
                kill_pid_only(l.pid);
            }
            self.changed("state", json!({}));
            return self.state();
        }
        {
            let live = self.live.lock().unwrap();
            if live.contains_key(device) {
                return self.state();
            }
            if live.len() >= WATCH_MAX {
                return fail("limit");
            }
        }
        let ready = self.m.ready_check(device);
        if !is_ok(&ready) {
            return ready;
        }
        let args: Vec<String> = ["logcat", "-v", "threadtime", "-T", "1", "*:E"].iter().map(|s| s.to_string()).collect();
        let Some(mut child) = self.m.adb.spawn_adb(device, &args, false) else { return fail("adb-missing") };
        let pid = child.id();
        let stop = Arc::new(AtomicBool::new(false));
        let label = clean_label(label);
        let (tx, rx) = mpsc::channel::<String>();
        if let Some(out) = child.stdout.take() {
            pump_lines(out, move |line| {
                let _ = tx.send(line.to_string());
            });
        }
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        self.live.lock().unwrap().insert(device.to_string(), Live { label: label.clone(), since: now_ms() as i64, pid, stop: stop.clone() });
        let (me, dev) = (self.clone(), device.to_string());
        std::thread::spawn(move || me.pump(&dev, &label, rx, &stop));
        self.changed("state", json!({}));
        self.state()
    }

    fn pump(&self, device: &str, label: &str, rx: mpsc::Receiver<String>, stop: &AtomicBool) {
        let mut buf: Vec<Row> = Vec::new();
        loop {
            match rx.recv_timeout(FLUSH) {
                Ok(line) => {
                    let row = row_of(&line, now_ms() as i64);
                    if wanted_level(&row) {
                        buf.push(row);
                    }
                    if buf.len() >= BUF_MAX {
                        let at = split_carry(&buf);
                        let carry = buf.split_off(at);
                        self.flush(label, &buf);
                        buf = if carry.len() >= BUF_MAX { Vec::new() } else { carry };
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    if !buf.is_empty() {
                        self.flush(label, &buf);
                        buf.clear();
                    }
                    self.try_push();
                }
                Err(RecvTimeoutError::Disconnected) => {
                    self.flush(label, &buf);
                    break;
                }
            }
            if stop.load(Ordering::SeqCst) {
                return;
            }
        }
        let ended = {
            let mut live = self.live.lock().unwrap();
            let mine = live.get(device).is_some_and(|l| std::ptr::eq(Arc::as_ptr(&l.stop), stop));
            if mine {
                live.remove(device);
            }
            mine
        };
        if ended {
            self.changed("stopped", json!({"device": device}));
        }
    }

    fn flush(&self, label: &str, rows: &[Row]) {
        let found = crashes(rows);
        if found.is_empty() {
            return;
        }
        let now = now_ms() as i64;
        let mut new_keys = Vec::new();
        {
            let mut st = self.store.lock().unwrap();
            for c in &found {
                st.note(c, label, &*self.mask);
                new_keys.push(c.key.clone());
            }
            let _ = write_atomic(&self.file, &serde_json::to_string(&st.to_value()).unwrap_or_default());
        }
        {
            let mut g = self.gate.lock().unwrap();
            for k in &new_keys {
                g.offer(k, now);
            }
        }
        self.changed("crash", json!({"keys": new_keys}));
        self.try_push();
    }

    fn try_push(&self) {
        let now = now_ms() as i64;
        let Some(keys) = self.gate.lock().unwrap().take(now) else { return };
        let vi = matches!(self.host.call("phone.locale", Value::Null), Ok(Value::String(s)) if s == "vi");
        let (text, remote) = {
            let st = self.store.lock().unwrap();
            let sigs: Vec<&super::watch_state::Sig> = keys.iter().filter_map(|k| st.get(k)).collect();
            (push_text(&sigs, vi), remote_alert(&sigs))
        };
        if let Some(r) = remote {
            let _ = self.host.call("remote.crash", r);
        }
        let Some((name, body)) = text else { return };
        let io = HostIo { host: self.host.clone(), emitter: self.emitter.clone() };
        let ctx = Ctx::new(&io, 0);
        let episode = format!("crash-watch:{now}");
        let _ = self.caller.call(&ctx, "desk:phone-episode", json!([{"episode": episode, "reason": "note", "name": name, "text": body}]));
    }

    pub fn clear(&self, key: Option<&str>) -> Value {
        {
            let mut st = self.store.lock().unwrap();
            st.remove(key);
            let _ = write_atomic(&self.file, &serde_json::to_string(&st.to_value()).unwrap_or_default());
        }
        self.changed("state", json!({}));
        self.state()
    }

    pub fn dispose(&self) {
        for (_, l) in self.live.lock().unwrap().drain() {
            l.stop.store(true, Ordering::SeqCst);
            kill_pid_only(l.pid);
        }
    }
}
