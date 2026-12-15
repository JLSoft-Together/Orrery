use std::ops::Deref;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub use crate::web_gate::{Answer, Miss, WebGate};
pub use host_core::sync::lock;
pub use host_core::take_slot;

use host_core::HostCore;
use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager};

use crate::pty::PtyHost;
use crate::serve::Serve;

pub const MAIN: &str = "main";

pub struct Shell {
    pub core: Arc<HostCore>,
    pub webview_dir: PathBuf,
    pub init_script: String,
    pub pty: Arc<PtyHost>,
    pub serve: Arc<Mutex<Option<Serve>>>,
    pub gate: WebGate,
    pub prefs: Arc<core_prefs::Prefs>,
}

impl Deref for Shell {
    type Target = HostCore;

    fn deref(&self) -> &HostCore {
        &self.core
    }
}

impl Shell {
    pub fn new(core: Arc<HostCore>, webview_dir: PathBuf, init_script: String, pty: PtyHost, serve: Serve, prefs: Arc<core_prefs::Prefs>) -> Shell {
        let shell = Shell {
            core,
            webview_dir,
            init_script,
            pty: Arc::new(pty),
            serve: Arc::new(Mutex::new(Some(serve))),
            gate: WebGate::default(),
            prefs,
        };
        shell.stop_with_core();
        shell
    }

    fn stop_with_core(&self) {
        let prefs = self.prefs.clone();
        self.core.at_stop(move || {
            if let Err(e) = prefs.flush() {
                eprintln!("[shell] prefs flush: {e}");
            }
        });
        let pty = self.pty.clone();
        self.core.at_stop(move || pty.stop());
        let serve = self.serve.clone();
        self.core.at_stop(move || {
            if let Some(mut serve) = lock(&serve).take() {
                serve.stop();
            }
        });
    }

    pub fn is_app_url(&self, url: &tauri::Url) -> bool {
        url.origin().ascii_serialization() == self.origin
    }

    pub fn reply(&self, id: &str, value: Value) -> bool {
        self.asks().reply(id, value)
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
        self.gate.ask(self.asks().replies(), id, payload, wait, park, &emit)
    }

    pub fn resume_page(&self, app: &AppHandle, id: &str, event: &str, wait: Duration) -> Result<Value, Miss> {
        let _awake = crate::wake::Activity::begin();
        crate::wake::keep_main_running(app);
        let emit = |p: Value| app.get_webview_window(MAIN).is_some() && app.emit_to(MAIN, event, p).is_ok();
        self.gate.resume(self.asks().replies(), id, wait, &emit)
    }
}
