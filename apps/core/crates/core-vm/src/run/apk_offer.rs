use std::collections::HashSet;

use serde::Deserialize;

use super::apk::should_auto_offer;
use super::ui::RunSession;

pub const OFFER_TOAST_ID: &str = "run-apk-offer";
pub const OFFER_TOAST_MS: u64 = 4000;
pub const BLOCKED_TOAST_KEY: &str = "buildCheck.blocked";
pub const BLOCKED_TOAST_MS: u64 = 6000;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct OfferApkResult {
    pub ok: bool,
    pub sent: u32,
    pub error: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferToast {
    pub id: &'static str,
    pub kind: &'static str,
    pub key: String,
    pub n: u32,
    pub timeout_ms: u64,
}

pub fn offer_toast_key(res: &OfferApkResult) -> String {
    if res.ok {
        return if res.sent > 0 { "runApk.sent" } else { "runApk.none" }.to_string();
    }
    let error = if res.error == "invalid" { "unavailable" } else { res.error.as_str() };
    format!("runApk.{error}")
}

pub fn offer_toast(res: &OfferApkResult) -> OfferToast {
    let sent = if res.ok { res.sent } else { 0 };
    OfferToast { id: OFFER_TOAST_ID, kind: if res.ok && sent > 0 { "info" } else { "warning" }, key: offer_toast_key(res), n: sent, timeout_ms: OFFER_TOAST_MS }
}

#[derive(Debug, Clone, Default)]
pub struct Offered {
    ids: HashSet<String>,
}

impl Offered {
    pub fn forget(&mut self, session_id: &str) {
        self.ids.remove(session_id);
    }

    pub fn contains(&self, session_id: &str) -> bool {
        self.ids.contains(session_id)
    }

    pub fn maybe_auto_offer(&mut self, prev: Option<&RunSession>, next: &RunSession, roots: &[String], has_push_phone: bool) -> bool {
        if prev.is_none() || !should_auto_offer(prev, next, roots, &self.ids) {
            return false;
        }
        self.ids.insert(next.id.clone());
        has_push_phone
    }
}
