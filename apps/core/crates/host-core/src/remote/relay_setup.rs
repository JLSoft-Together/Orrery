use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use zeroize::Zeroizing;

use super::cf_api::{self, Account, Bundle, Res};
use super::cf_http::{Http, Req, UreqHttp, API_BASE};
use super::config::Config;
use super::keys::Read;
use super::Remote;
use crate::sync::lock;

mod deploy;

#[path = "relay_wrangler.rs"]
pub mod wrangler;

pub const TOKEN_SECRET: &str = "orrery-cf-token";
pub const VIA_WRANGLER: &str = "wrangler";
const CLIP_PREFIXES: [&str; 2] = ["cfut_", "cfat_"];
const MIN_TOKEN: usize = 20;
const MAX_TOKEN: usize = 256;
const CANCEL_WAIT: Duration = Duration::from_secs(90);
const CANCEL_POLL: Duration = Duration::from_millis(50);
const WORKER_JS: &str = include_str!("../../resources/relay/worker.js");
const WORKER_META: &str = include_str!("../../resources/relay/worker.json");

pub type HttpFactory = Box<dyn Fn(&str, &str) -> Box<dyn Http> + Send + Sync>;
pub type ConfirmFn = Box<dyn Fn() -> bool + Send + Sync>;
pub type ClipFn = Box<dyn Fn() -> Option<Zeroizing<String>> + Send + Sync>;

pub struct Env {
    pub factory: Option<HttpFactory>,
    pub health_wait: Duration,
    pub health_gap: Duration,
    pub wrangler: Option<Arc<dyn wrangler::Wrangler>>,
    pub clipboard: Option<ClipFn>,
}

impl Default for Env {
    fn default() -> Self {
        Env { factory: None, health_wait: Duration::from_secs(60), health_gap: Duration::from_secs(3), wrangler: None, clipboard: None }
    }
}

#[derive(Default)]
pub struct Setup {
    pub busy: Mutex<bool>,
    pub removing: AtomicBool,
    pub cancel: Arc<AtomicBool>,
    pub error: Mutex<Option<&'static str>>,
    pub warning: Mutex<Option<&'static str>>,
    pub env: Mutex<Env>,
    pub confirm: Mutex<Option<ConfirmFn>>,
}

pub fn bundle_meta() -> Value {
    serde_json::from_str(WORKER_META).unwrap_or(Value::Null)
}

pub fn bundle_hash() -> String {
    bundle_meta()["hash"].as_str().unwrap_or_default().to_owned()
}

pub fn clean_token(raw: &str) -> Option<&str> {
    let t = raw.trim();
    ((MIN_TOKEN..=MAX_TOKEN).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')).then_some(t)
}

pub fn clip_token(raw: &str) -> Option<&str> {
    clean_token(raw).filter(|t| CLIP_PREFIXES.iter().any(|p| t.starts_with(p)))
}

fn read_clipboard() -> Option<Zeroizing<String>> {
    super::phone_ws::clip::system_text().map(Zeroizing::new)
}

pub struct Failure {
    pub code: &'static str,
    pub extra: Value,
}

impl From<&'static str> for Failure {
    fn from(code: &'static str) -> Self {
        Failure { code, extra: Value::Null }
    }
}

pub struct BusyGuard<'a>(&'a Mutex<bool>);

impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        *lock(self.0) = false;
    }
}

impl Remote {
    pub fn set_delete_confirm(&self, f: ConfirmFn) {
        *lock(&self.setup.confirm) = Some(f);
    }

    fn http(&self, base: &str, token: &str) -> Box<dyn Http> {
        match lock(&self.setup.env).factory.as_ref() {
            Some(f) => f(base, token),
            None => Box::new(UreqHttp::new(base, token)),
        }
    }

    pub(super) fn edit_config<R>(&self, f: impl FnOnce(&mut Config) -> R) -> R {
        match lock(&self.ctx).clone() {
            Some(c) => {
                let mut cfg = lock(&c.config);
                let out = f(&mut cfg);
                cfg.save(&self.dir);
                out
            }
            None => {
                let mut cfg = Config::load(&self.dir);
                let out = f(&mut cfg);
                cfg.save(&self.dir);
                out
            }
        }
    }

    pub(super) fn read_config(&self) -> Config {
        match lock(&self.ctx).clone() {
            Some(c) => lock(&c.config).clone(),
            None => Config::load(&self.dir),
        }
    }

    fn saved_token(&self) -> Option<Zeroizing<String>> {
        match self.secrets.read(TOKEN_SECRET) {
            Read::Found(t) if clean_token(&t).is_some() => Some(Zeroizing::new(t.trim().to_owned())),
            _ => None,
        }
    }

    fn acquire(&self) -> Option<BusyGuard<'_>> {
        let mut busy = lock(&self.setup.busy);
        if *busy {
            return None;
        }
        *busy = true;
        Some(BusyGuard(&self.setup.busy))
    }

    fn cancelled(&self) -> Res<()> {
        if self.setup.cancel.load(Ordering::SeqCst) {
            Err("cancelled")
        } else {
            Ok(())
        }
    }

    fn restart_if_running(&self) {
        if lock(&self.running).is_some() {
            self.stop(super::Control::Restarting);
            if self.read_config().enabled {
                self.start();
            }
        }
    }

    pub fn relay_status(&self) -> Value {
        let cfg = self.read_config().relay;
        let error = *lock(&self.setup.error);
        let warning = *lock(&self.setup.warning);
        let managed = !cfg.account_id.is_empty();
        let state = if *lock(&self.setup.busy) {
            "deploying"
        } else if cfg.url.is_empty() {
            if error.is_some() {
                "error"
            } else {
                "none"
            }
        } else {
            "ready"
        };
        let mut out = json!({
            "state": state,
            "updateAvailable": managed && !cfg.url.is_empty() && cfg.deployed_hash != bundle_hash(),
            "hasToken": self.saved_token().is_some(),
        });
        if !cfg.url.is_empty() {
            out["url"] = Value::from(cfg.url);
        }
        if managed {
            out["via"] = Value::from(if cfg.via == VIA_WRANGLER { VIA_WRANGLER } else { "token" });
            out["account"] = Value::from(if cfg.account_name.is_empty() { cfg.account_id } else { cfg.account_name });
        }
        if let Some(e) = error {
            out["error"] = Value::from(e);
        }
        if let Some(w) = warning {
            out["warning"] = Value::from(w);
        }
        out
    }

    pub fn relay_token(&self, raw: &Value) -> Value {
        let Some(token) = raw.as_str().and_then(clean_token) else { return json!({ "ok": false, "error": "token_invalid" }) };
        let Some(_guard) = self.acquire() else { return json!({ "ok": false, "error": "busy" }) };
        match self.check_token(token) {
            Ok(accounts) => {
                *lock(&self.setup.error) = None;
                json!({ "ok": true, "accounts": accounts.iter().map(|a| json!({ "id": a.id, "name": a.name })).collect::<Vec<_>>() })
            }
            Err(e) => json!({ "ok": false, "error": e }),
        }
    }

    pub fn relay_clipboard(&self) -> Value {
        let text = {
            let env = lock(&self.setup.env);
            match env.clipboard.as_ref() {
                Some(f) => f(),
                None => read_clipboard(),
            }
        };
        match text.as_deref().and_then(|t| clip_token(t)) {
            Some(token) => self.relay_token(&Value::from(token)),
            None => json!({ "ok": false, "error": "none" }),
        }
    }

    pub fn relay_cancel(&self) -> Value {
        let busy = *lock(&self.setup.busy);
        if busy && !self.setup.removing.load(Ordering::SeqCst) {
            self.setup.cancel.store(true, Ordering::SeqCst);
        }
        json!({ "ok": busy })
    }

}
