use serde_json::{json, Value};

use super::config::now_secs;
use super::dashboard::{error, Phone};
use super::devices::EXPIRE_SECS;
use crate::state::lock;

pub const RENEW_GAP: u64 = 60;

pub fn renew_refusal(token_exp: Option<u64>, now: u64) -> Option<&'static str> {
    match token_exp {
        None => Some("denied"),
        Some(exp) if exp > (now + EXPIRE_SECS).saturating_sub(RENEW_GAP) => Some("rate"),
        Some(_) => None,
    }
}

impl Phone {
    pub(super) async fn relay_renew(&mut self, id: &str) -> bool {
        let now = now_secs();
        let token_exp = lock(&self.ctx.devices).find(&self.device).map(|d| d.token_exp);
        if let Some(code) = renew_refusal(token_exp, now) {
            return self.sec.json(&error(Value::from(id), code)).await;
        }
        let Some(fresh) = self.ctx.relay_token(&self.device, now) else {
            let code = if lock(&self.ctx.devices).find(&self.device).is_some() { "no_relay" } else { "denied" };
            return self.sec.json(&error(Value::from(id), code)).await;
        };
        self.sec
            .json(&json!({ "re": id, "ok": true, "relay": fresh["relay"], "relayToken": fresh["relayToken"], "relayExp": fresh["relayExp"] }))
            .await
    }
}
