use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use core_vm::toasts::{ToastAction, ToastInput, ToastKind};
use serde_json::Value;

use super::facts::{flag, KEY_NOTIFY};
use super::notify::mask_for_share;
use super::text::{text, Text};
use crate::core::HostCore;
use crate::sync::lock;
use crate::toast::tag_of;
use crate::ui::Notice;

pub const EVENT: &str = "ccm:gh-event";
pub const ACTION_OPEN: &str = "ci-open";
const GITHUB: &str = "https://github.com/";
const FAILED_SHOWN: usize = 3;
const LINKS_MAX: usize = 50;
const BAD_MS: u64 = 12_000;
const NORMAL_MS: u64 = 8_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Ok,
    Bad,
    Idle,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiDone {
    pub root: String,
    pub branch: String,
    pub state: String,
    pub failed: Vec<String>,
    pub url: Option<String>,
    pub timed_out: bool,
}

impl CiDone {
    pub fn parse(v: &Value) -> Option<CiDone> {
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
        Some(CiDone {
            root: s("root")?,
            branch: s("branch")?,
            state: s("state").unwrap_or_default(),
            failed: v.get("failed").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default(),
            url: s("url").filter(|u| u.starts_with(GITHUB)),
            timed_out: v.get("timedOut").and_then(Value::as_bool).unwrap_or(false),
        })
    }

    pub fn verdict(&self) -> Option<(Verdict, bool)> {
        if self.timed_out {
            return Some((Verdict::Idle, false));
        }
        match self.state.as_str() {
            "success" => Some((Verdict::Ok, false)),
            "failure" => Some((Verdict::Bad, !self.failed.is_empty())),
            "neutral" => Some((Verdict::Idle, false)),
            _ => None,
        }
    }

    pub fn title(&self, t: &Text) -> Option<&'static str> {
        let (verdict, _) = self.verdict()?;
        Some(match (verdict, self.timed_out) {
            (_, true) => t.ci_timeout,
            (Verdict::Ok, _) => t.ci_ok,
            (Verdict::Bad, _) => t.ci_bad,
            (Verdict::Idle, _) => t.ci_neutral,
        })
    }

    pub fn body(&self) -> String {
        match self.verdict() {
            Some((_, true)) => format!("{}: {}", self.branch, self.failed.iter().take(FAILED_SHOWN).cloned().collect::<Vec<_>>().join(", ")),
            _ => self.branch.clone(),
        }
    }

    pub fn toast_id(&self) -> String {
        format!("ci-done-{}-{}", self.root, self.branch)
    }

    pub fn notice_tag(&self) -> String {
        tag_of(&format!("ci|{}|{}", self.root, self.branch))
    }
}

#[derive(Default)]
pub struct CiLinks {
    urls: Mutex<HashMap<String, String>>,
}

impl CiLinks {
    pub fn remember(&self, toast_id: &str, url: &str) {
        let mut m = lock(&self.urls);
        if m.len() >= LINKS_MAX && !m.contains_key(toast_id) {
            m.clear();
        }
        m.insert(toast_id.to_owned(), url.to_owned());
    }

    pub fn url_of(&self, toast_id: &str) -> Option<String> {
        lock(&self.urls).get(toast_id).cloned()
    }
}

pub fn toast_for(t: &Text, ev: &CiDone) -> Option<ToastInput> {
    let (verdict, _) = ev.verdict()?;
    let actions = if ev.url.is_some() { vec![ToastAction { id: ACTION_OPEN.to_owned(), label: t.ci_open.to_owned(), primary: true }] } else { Vec::new() };
    Some(ToastInput {
        id: Some(ev.toast_id()),
        kind: ToastKind::Info,
        text: ev.title(t)?.to_owned(),
        title: None,
        detail: Some(ev.body()),
        meta: Some(ev.state.clone()),
        art: None,
        timeout_ms: Some(if verdict == Verdict::Bad { BAD_MS } else { NORMAL_MS }),
        actions,
    })
}

pub fn on_event(core: &Arc<HostCore>, payload: &Value) -> bool {
    let Some(ev) = CiDone::parse(payload) else { return false };
    let t = text(&core.locale());
    let Some(input) = toast_for(t, &ev) else { return false };
    let svc = core.services();
    if let Some(url) = &ev.url {
        svc.ci.remember(&ev.toast_id(), url);
    }
    svc.toasts.push(core, input);
    let ui = core.ui();
    if flag(core, KEY_NOTIFY, true) && !ui.window_focused() {
        let mut n = Notice::plain(ev.title(t).unwrap_or_default(), &ev.body());
        n.tag = Some(ev.notice_tag());
        n.link = ev.url.clone();
        if svc.share_on() {
            mask_for_share(t, &mut n);
            n.link = None;
        }
        ui.notify(&n);
    }
    true
}

pub fn on_act(core: &Arc<HostCore>, toast_id: &str, action_id: &str) -> bool {
    if action_id != ACTION_OPEN {
        return false;
    }
    let Some(url) = core.services().ci.url_of(toast_id).filter(|u| u.starts_with(GITHUB)) else { return true };
    core.ui().open_url(&url);
    true
}

#[cfg(test)]
mod tests;
