use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Mutex, MutexGuard};

pub use crate::web_gate::{Answer, Miss, WebGate};
use std::time::{Duration, Instant};

use core_serve::config::ServeConfig;
use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager};

use crate::appearance;
use crate::pty::PtyHost;
use crate::serve::Serve;
use crate::strings::{strings, Strings};

pub const MAIN: &str = "main";

pub struct Shell {
    pub port: u16,
    pub key: String,
    pub origin: String,
    pub data_dir: PathBuf,
    pub webview_dir: PathBuf,
    pub init_script: String,
    pub pty: PtyHost,
    pub serve: Mutex<Option<Serve>>,
    pub serve_cfg: ServeConfig,
    pub look: Mutex<appearance::Store>,
    pub replies: Mutex<HashMap<String, mpsc::Sender<Value>>>,
    pub gate: WebGate,
    pub link_times: Mutex<Vec<Instant>>,
    pub quitting: AtomicBool,
    pub stopped: AtomicBool,
    pub before_stop: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    pub prefs: std::sync::Arc<core_prefs::Prefs>,
}

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Shell {
    pub fn t(&self) -> &'static Strings {
        strings(lock(&self.look).locale())
    }

    pub fn is_app_url(&self, url: &tauri::Url) -> bool {
        url.origin().ascii_serialization() == self.origin
    }

    pub fn reply(&self, id: &str, value: Value) -> bool {
        match lock(&self.replies).remove(id) {
            Some(tx) => tx.send(value).is_ok(),
            None => false,
        }
    }

    pub fn ask(&self, app: &AppHandle, id: &str, event: &str, payload: Value, timeout: Duration) -> Option<Value> {
        match self.ask_page(app, id, event, payload, timeout, false) {
            Answer::Reply(v) => Some(v),
            _ => None,
        }
    }

    pub fn ask_page(&self, app: &AppHandle, id: &str, event: &str, payload: Value, wait: Duration, park: bool) -> Answer {
        if app.get_webview_window(MAIN).is_none() {
            return Answer::Failed(Miss::NoWindow);
        }
        let _awake = crate::wake::Activity::begin();
        let emit = |p: Value| app.emit_to(MAIN, event, p).is_ok();
        self.gate.ask(&self.replies, id, payload, wait, park, &emit)
    }

    pub fn resume_page(&self, app: &AppHandle, id: &str, event: &str, wait: Duration) -> Result<Value, Miss> {
        let _awake = crate::wake::Activity::begin();
        crate::wake::keep_main_running(app);
        let emit = |p: Value| app.get_webview_window(MAIN).is_some() && app.emit_to(MAIN, event, p).is_ok();
        self.gate.resume(&self.replies, id, wait, &emit)
    }

    pub fn take_link_slot(&self, now: Instant) -> bool {
        take_slot(&mut lock(&self.link_times), now, 10, Duration::from_secs(60))
    }

    pub fn shutdown(&self) {
        if self.stopped.swap(true, Ordering::SeqCst) {
            return;
        }
        if let Some(f) = lock(&self.before_stop).take() {
            f();
        }
        if let Err(e) = self.prefs.flush() {
            eprintln!("[shell] prefs flush: {e}");
        }
        self.pty.stop();
        if let Some(mut serve) = lock(&self.serve).take() {
            serve.stop();
        }
    }
}

pub fn take_slot(times: &mut Vec<Instant>, now: Instant, max: usize, window: Duration) -> bool {
    times.retain(|t| now.duration_since(*t) < window);
    if times.len() >= max {
        return false;
    }
    times.push(now);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_slots_allow_ten_a_minute() {
        let mut times = Vec::new();
        let start = Instant::now();
        for _ in 0..10 {
            assert!(take_slot(&mut times, start, 10, Duration::from_secs(60)));
        }
        assert!(!take_slot(&mut times, start + Duration::from_secs(59), 10, Duration::from_secs(60)));
        assert!(take_slot(&mut times, start + Duration::from_secs(60), 10, Duration::from_secs(60)));
    }
}
