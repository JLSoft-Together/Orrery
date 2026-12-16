use super::*;

impl Ctx {
    pub fn relay_token(&self, device: &str, now: u64) -> Option<Value> {
        let (url, token, exp) = {
            let cfg = lock(&self.config);
            if !cfg.relay.registered || cfg.relay.url.is_empty() {
                return None;
            }
            let exp = now + EXPIRE_SECS;
            let token = issue_token(&self.keys.relay, &cfg.machine_id, device, exp).ok()?;
            (cfg.relay.url.clone(), token, exp)
        };
        let mut devices = lock(&self.devices);
        devices.find(device)?;
        devices.set_token_exp(device, exp);
        drop(devices);
        Some(json!({ "relay": url, "relayToken": token, "relayExp": exp }))
    }

    pub fn renew_token(&self, device: &str, now: u64) -> Option<Value> {
        let exp = lock(&self.devices).find(device)?.token_exp;
        if exp > now + RENEW_BEFORE {
            return None;
        }
        let fresh = self.relay_token(device, now)?;
        Some(json!({ "t": "relay.token", "token": fresh["relayToken"], "exp": fresh["relayExp"], "relay": fresh["relay"] }))
    }

    pub fn welcome(&self, re: &str) -> Value {
        let w = self.host.welcome();
        let mut out = json!({
            "re": re,
            "ok": true,
            "machine": self.machine_id(),
            "name": self.name,
            "version": w.version,
            "proto": PROTO,
            "minProto": MIN_PROTO,
            "os": std::env::consts::OS,
            "theme": w.theme,
            "locale": w.locale,
            "control": self.host.control(),
            "chat": core_transcript::chat::PROTO,
            "caps": DESKTOP_CAPS,
        });
        let cfg = lock(&self.config);
        out["dangerRules"] = super::super::danger::rules_json(&cfg.danger_rules);
        if cfg.relay.registered && !cfg.relay.url.is_empty() {
            out["relay"] = Value::from(cfg.relay.url.clone());
        }
        out
    }

    pub fn revoke(&self, ids: &[String]) -> usize {
        self.hold.clear(ids);
        let gone = {
            let mut devices = lock(&self.devices);
            let gone = devices.remove(ids);
            self.kick(&gone, Control::Revoked);
            gone
        };
        if gone.is_empty() {
            return 0;
        }
        {
            let mut cfg = lock(&self.config);
            if cfg.relay.registered {
                for id in &gone {
                    if !cfg.relay.pending_revoke.contains(id) {
                        cfg.relay.pending_revoke.push(id.clone());
                    }
                }
                cfg.save(&self.dir);
            }
        }
        self.relay_wake.notify_one();
        self.changed();
        gone.len()
    }

    pub fn sweep(&self, now: u64) -> usize {
        let expired = lock(&self.devices).expired(now);
        self.revoke(&expired)
    }
}
