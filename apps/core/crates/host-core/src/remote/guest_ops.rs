use std::time::Instant;

use serde_json::{json, Value};

use super::config::now_secs;
use super::ctx::{Control, Ctx};
use super::guest_link::{clean_panes, fragment, fresh_secret, Refusal};
use super::Remote;
use crate::sync::lock;

fn reply(ok: bool, error: Option<&str>, links: Value) -> Value {
    match error {
        Some(e) => json!({ "ok": ok, "error": e, "links": links }),
        None => json!({ "ok": ok, "links": links }),
    }
}

pub const GUEST_PRESETS: [&str; 3] = ["claude", "codex", "shell"];

pub fn shareable(pane: &Value) -> bool {
    let kind = pane["kind"].as_str().unwrap_or("term");
    let preset = pane["agent"].as_str().or_else(|| pane["preset"].as_str());
    kind == "term" && preset.is_some_and(|p| GUEST_PRESETS.contains(&p))
}

fn summary_panes(summary: &Value) -> Vec<(String, bool)> {
    summary["tabs"].as_array().into_iter().flatten().flat_map(|t| t["panes"].as_array().into_iter().flatten()).filter_map(|p| p["key"].as_str().map(|k| (k.to_owned(), shareable(p)))).collect()
}

impl Ctx {
    pub fn guest_links(&self) -> Value {
        let now = now_secs();
        let mut book = lock(&self.guests.book);
        book.prune(now);
        book.json(now)
    }

    pub fn guest_create(&self, arg: &Value) -> Value {
        let (url, registered) = {
            let cfg = lock(&self.config);
            (cfg.relay.url.trim_end_matches('/').to_owned(), cfg.relay.registered)
        };
        if url.is_empty() || !registered {
            return reply(false, Some("no_relay"), self.guest_links());
        }
        let Some(panes) = clean_panes(&arg["panes"]) else { return reply(false, Some("invalid"), self.guest_links()) };
        let known = self.summary().map(|s| summary_panes(&s)).unwrap_or_default();
        if panes.iter().any(|p| !known.iter().any(|(k, _)| k == p)) {
            return reply(false, Some("invalid"), self.guest_links());
        }
        if panes.iter().any(|p| !known.iter().any(|(k, ok)| k == p && *ok)) {
            return reply(false, Some("kind"), self.guest_links());
        }
        let ttl = arg["ttl"].as_u64().unwrap_or(0);
        let Some(secret) = fresh_secret() else { return reply(false, Some(Refusal::Internal.code()), self.guest_links()) };
        let now = now_secs();
        let added = lock(&self.guests.book).add(&secret, panes, ttl, now, Instant::now());
        let exp = match added {
            Ok(exp) => exp,
            Err(r) => return reply(false, Some(r.code()), self.guest_links()),
        };
        let code = fragment(&self.machine_id(), self.keys.noise.public(), &secret, exp);
        self.guests.bump();
        self.changed();
        let mut out = reply(true, None, self.guest_links());
        out["id"] = Value::from(secret.id.clone());
        out["url"] = Value::from(format!("{url}/app/g#{code}"));
        out["exp"] = Value::from(exp);
        out
    }

    pub fn guest_revoke(&self, id: &str) -> Value {
        let gone = lock(&self.guests.book).revoke(id);
        if !gone {
            return reply(false, Some("notFound"), self.guest_links());
        }
        self.kick(&[id.to_owned()], Control::Revoked);
        self.guests.bump();
        self.changed();
        reply(true, None, self.guest_links())
    }

    pub fn guest_revoke_all(&self) {
        let ids = lock(&self.guests.book).revoke_all();
        if ids.is_empty() {
            return;
        }
        self.kick(&ids, Control::Revoked);
        self.guests.bump();
        self.changed();
    }

    pub fn guest_op(&self, arg: &Value) -> Value {
        match arg["op"].as_str() {
            Some("list") => reply(true, None, self.guest_links()),
            Some("create") => self.guest_create(arg),
            Some("revoke") => match arg["id"].as_str().filter(|id| id.starts_with(super::guest_link::ID_PREFIX) && id.len() <= 64) {
                Some(id) => self.guest_revoke(id),
                None => reply(false, Some("invalid"), self.guest_links()),
            },
            _ => reply(false, Some("invalid"), self.guest_links()),
        }
    }
}

impl Remote {
    pub fn guest_summary(&self) -> Option<Value> {
        self.running_ctx().ok().and_then(|c| c.summary())
    }

    pub(super) fn guest_call(&self, arg: &Value) -> Value {
        match self.running_ctx() {
            Ok(ctx) => ctx.guest_op(arg),
            Err(_) => reply(false, Some("off"), Value::Array(Vec::new())),
        }
    }
}
