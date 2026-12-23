use std::collections::HashMap;
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::{broadcast, mpsc};

use super::confirm::{ask_event, command_of, Confirms, ASK_COMMAND};
use super::ctx::Asked;
use super::dashboard::{error, Phone};
use super::pty_bridge::{Attach, FromHub};
use super::viewer::{fits, with_accept, ViewerState};
use super::viewer_map::lookup;
use super::workspace::{patch_event, rev_of, snapshot_event, WsEvent, WS_COMMANDS, WS_GUARDED, WS_TEXT};
use crate::sync::lock;

#[path = "clip.rs"]
pub(super) mod clip;

pub const WS_TIMEOUT: Duration = Duration::from_secs(5);
pub const MAX_IN_FLIGHT: usize = 4;
pub const SUMMARY_GET: &str = "remote.summary.get";
const CODES: [&str; 13] = ["denied", "busy", "limit", "notFound", "invalid", "timeout", "offline", "rate", "proto", "internal", "stale", "notWaiting", "useMenu"];

pub struct Done {
    id: String,
    action: String,
    cmd: Value,
    confirmed: bool,
    result: Result<Value, &'static str>,
}

pub struct Extra {
    pub(super) done_tx: mpsc::Sender<Done>,
    pub(super) done_rx: mpsc::Receiver<Done>,
    pub(super) in_flight: usize,
    pub(super) confirms: Confirms,
    pub(super) ws_rx: broadcast::Receiver<WsEvent>,
    pub(super) ws_rev: Option<u64>,
    pub(super) attaches: HashMap<u32, Attach>,
    pub(super) next_gen: u64,
    pub(super) hub_tx: mpsc::Sender<FromHub>,
    pub(super) hub_rx: mpsc::Receiver<FromHub>,
    pub(super) backlog: Arc<AtomicUsize>,
    pub(super) nonce: String,
    pub(super) v: ViewerState,
    pub(super) chat: super::chat::ChatState,
    pub(super) clip: Option<broadcast::Receiver<Arc<str>>>,
}

impl Done {
    pub(super) fn new(id: String, action: String, cmd: Value, confirmed: bool, result: Result<Value, &'static str>) -> Done {
        Done { id, action, cmd, confirmed, result }
    }
}

impl Extra {
    pub fn new(ws_rx: broadcast::Receiver<WsEvent>, device: &str) -> Extra {
        let nonce = crate::config::try_random_hex(8).unwrap_or_default();
        let (done_tx, done_rx) = mpsc::channel(16);
        let (hub_tx, hub_rx) = mpsc::channel(64);
        Extra {
            done_tx,
            done_rx,
            in_flight: 0,
            confirms: Confirms::default(),
            ws_rx,
            ws_rev: None,
            attaches: HashMap::new(),
            next_gen: 0,
            hub_tx,
            hub_rx,
            backlog: Arc::new(AtomicUsize::new(0)),
            v: ViewerState::new(device, &nonce),
            chat: super::chat::ChatState::default(),
            clip: None,
            nonce,
        }
    }
}

pub fn error_code(raw: Option<&str>) -> &'static str {
    match raw {
        Some(c) if CODES.contains(&c) => CODES.iter().find(|x| **x == c).copied().unwrap_or("internal"),
        Some("args") => "invalid",
        Some("unavailable") => "offline",
        Some("source" | "unknown") => "denied",
        _ => "internal",
    }
}

pub fn reply_of(id: &str, v: &Value) -> Value {
    match v.as_object() {
        Some(obj) if obj.get("ok") == Some(&Value::Bool(true)) => {
            let mut out = obj.clone();
            out.insert("re".into(), Value::from(id));
            Value::Object(out)
        }
        Some(obj) => error(Value::from(id), error_code(obj.get("error").and_then(Value::as_str))),
        None => error(Value::from(id), "internal"),
    }
}

pub fn is_summary(v: &Value) -> bool {
    v["tabs"].is_array() && serde_json::to_vec(v).is_ok_and(|b| b.len() <= super::MAX_SUMMARY)
}

pub fn rid_of(nonce: &str, id: &str, confirmed: bool) -> String {
    let hex: String = id.bytes().map(|b| format!("{b:02x}")).collect();
    format!("{nonce}.{}{hex}", if confirmed { "c." } else { "" })
}

pub async fn next_ws(rx: &mut broadcast::Receiver<WsEvent>, live: bool) -> Option<WsEvent> {
    if !live {
        return std::future::pending().await;
    }
    match rx.recv().await {
        Ok(e) => Some(e),
        Err(RecvError::Lagged(_)) => None,
        Err(RecvError::Closed) => std::future::pending().await,
    }
}

impl Phone {
    pub(super) async fn send_ws_snapshot(&mut self) -> bool {
        if self.guest.is_some() {
            return self.guest_ws().await;
        }
        let Some(summary) = self.ctx.summary() else { return true };
        let rev = rev_of(&summary);
        if self.x.ws_rev == Some(rev) {
            return true;
        }
        let Some(event) = snapshot_event(&summary) else { return true };
        self.x.ws_rev = Some(rev);
        self.sec.json(&event).await
    }

    pub(super) async fn on_ws(&mut self, event: Option<WsEvent>) -> bool {
        let rail = event.as_ref().is_none_or(|e| e.ops.as_ref().is_none_or(|ops| ops.to_string().contains("/rail")));
        self.x.chat.nudge(rail);
        if self.guest.is_some() {
            return self.guest_ws().await;
        }
        let Some(e) = event else { return self.send_ws_snapshot().await };
        if self.x.ws_rev == Some(e.rev) {
            return true;
        }
        match patch_event(&e) {
            Some(p) if self.x.ws_rev.is_some() && e.base == self.x.ws_rev => {
                self.x.ws_rev = Some(e.rev);
                self.sec.json(&p).await
            }
            _ => self.send_ws_snapshot().await,
        }
    }

    pub(super) async fn extra(&mut self, id: &str, t: &str, v: &Value) -> bool {
        match t {
            "confirm.answer" => self.confirm_answer(id, v).await,
            "pty.attach" => self.pty_attach(id, v).await,
            "pty.detach" => self.pty_detach(id, v).await,
            "pty.resize" => self.pty_resize(id, v).await,
            "clip.push" => self.clip_push(id, v).await,
            "push.register" =>self.push_register(id, v).await,
            "push.unregister" => self.push_unregister(id).await,
            "relay.renew" => self.relay_renew(id).await,
            "access.mine" => self.access_mine(id).await,
            "apk.chunk" => self.apk_chunk(id, v).await,
            "chat.page" | "chat.watch" | "chat.unwatch" => self.chat_command(id, t, v).await,
            "ws.wake" => self.ws_wake(id, v).await,
            "ws.get" | "ws.open" | "ws.close" | "ws.rename" | "ws.move" | "ws.reopen" | "ws.compact" | "ws.handoff" | "ws.merge" | "ws.send" | "ws.keys" | "ws.menu" | "ws.snooze" | "ws.reply" => {
                if !self.ctx.board.take_rate(&self.device, Instant::now()) {
                    return self.sec.json(&error(Value::from(id), "rate")).await;
                }
                if t == "ws.get" {
                    return self.ws_get(id).await;
                }
                if WS_GUARDED.contains(&t) && !self.ctx.host.control() {
                    return self.sec.json(&error(Value::from(id), "denied")).await;
                }
                let mut cmd = command_of(v);
                if self.shell_text_denied(t, &cmd) {
                    return self.refuse(id, t).await;
                }
                if t == "ws.reply" {
                    let key = cmd["paneKey"].as_str().unwrap_or("");
                    if let Some(code) = self.ctx.summary().and_then(|s| super::workspace::reply_refusal(&s, key)) {
                        return self.sec.json(&error(Value::from(id), code)).await;
                    }
                }
                if WS_TEXT.contains(&t) {
                    let rules = lock(&self.ctx.config).danger_rules.clone();
                    let vi = self.ctx.host.welcome().locale == "vi";
                    if let Some(mut denied) = super::danger::needs_auth(&rules, &cmd, vi) {
                        denied["re"] = Value::from(id);
                        return self.sec.json(&denied).await;
                    }
                    super::danger::strip_authed(&mut cmd);
                }
                self.call(id, t, cmd, false).await
            }
            _ => match lookup(t) {
                Some(spec) => self.viewer_command(id, spec, v).await,
                None => self.sec.json(&error(Value::from(id), "denied")).await,
            },
        }
    }

    async fn ws_wake(&mut self, id: &str, v: &Value) -> bool {
        if !self.ctx.board.take_rate(&self.device, Instant::now()) {
            return self.sec.json(&error(Value::from(id), "rate")).await;
        }
        if !self.ctx.host.control() {
            return self.sec.json(&error(Value::from(id), "denied")).await;
        }
        let Some(key) = v.get("paneKey").and_then(Value::as_str).filter(|k| !k.is_empty() && k.len() <= super::phone_pty::MAX_SESSION_ID) else {
            return self.sec.json(&error(Value::from(id), "invalid")).await;
        };
        let reply = if self.ctx.host.wake(key) { json!({ "re": id, "ok": true }) } else { error(Value::from(id), "notFound") };
        self.sec.json(&reply).await
    }

    async fn ws_get(&mut self, id: &str) -> bool {
        self.call(id, SUMMARY_GET, json!({}), false).await
    }

    pub(super) async fn refresh_summary(&mut self) -> bool {
        self.call("", SUMMARY_GET, json!({}), false).await
    }

    async fn summary_done(&mut self, id: &str, got: Option<Value>) -> bool {
        if let Some(v) = got {
            self.ctx.publish(v);
        } else if id.is_empty() {
            return true;
        } else if self.ctx.summary().is_none() {
            return self.sec.json(&error(Value::from(id), "offline")).await;
        }
        if id.is_empty() {
            return self.send_ws_snapshot().await;
        }
        self.x.ws_rev = None;
        self.sec.json(&json!({ "re": id, "ok": true })).await && self.send_ws_snapshot().await
    }

    async fn call(&mut self, id: &str, action: &str, cmd: Value, confirmed: bool) -> bool {
        if self.x.in_flight >= MAX_IN_FLIGHT {
            if id.is_empty() {
                return true;
            }
            return self.sec.json(&error(Value::from(id), "busy")).await;
        }
        self.x.in_flight += 1;
        let args = if action == SUMMARY_GET {
            json!({})
        } else if confirmed {
            json!({ "device": self.device, "cmd": cmd, "confirmed": true, "rid": rid_of(&self.x.nonce, id, true) })
        } else {
            json!({ "device": self.device, "cmd": cmd, "rid": rid_of(&self.x.nonce, id, false) })
        };
        let host = self.ctx.host.clone();
        let tx = self.x.done_tx.clone();
        let (id, action) = (id.to_owned(), action.to_owned());
        let name = action.clone();
        tokio::spawn(async move {
            let asked = tokio::time::timeout(WS_TIMEOUT, tokio::task::spawn_blocking(move || host.ask(&name, args))).await;
            let result = match asked {
                Ok(Ok(Asked::Reply(v))) => Ok(v),
                Ok(Ok(Asked::Offline) | Err(_)) => Err("offline"),
                Err(_) => Err("timeout"),
            };
            let _ = tx.send(Done { id, action, cmd, confirmed, result }).await;
        });
        true
    }

    pub(super) async fn on_done(&mut self, done: Done) -> bool {
        self.x.in_flight = self.x.in_flight.saturating_sub(1);
        self.viewer_settle(&done.action, &done.cmd);
        let id = done.id.as_str();
        if done.action == SUMMARY_GET {
            let got = done.result.ok().filter(is_summary);
            return self.summary_done(id, got).await;
        }
        let v = match done.result {
            Ok(v) => v,
            Err(code) => return self.sec.json(&error(Value::from(id), code)).await,
        };
        let viewer = lookup(&done.action).is_some();
        if viewer {
            self.viewer_after(&done.action, &done.cmd, &v);
        }
        let Some(needs) = v.get("needsConfirm").filter(|n| n.is_object()) else {
            let reply = reply_of(id, &v);
            if viewer && !fits(&reply) {
                return self.sec.json(&error(Value::from(id), "limit")).await;
            }
            return self.sec.json(&reply).await;
        };
        if done.confirmed && !viewer {
            return self.sec.json(&error(Value::from(id), "busy")).await;
        }
        let cmd = if viewer { with_accept(done.cmd, needs) } else { done.cmd };
        let Some(cid) = self.x.confirms.add(cmd, Instant::now()) else { return self.sec.json(&error(Value::from(id), "internal")).await };
        let event = ask_event(&cid, id, needs);
        self.sec.json(&json!({ "re": id, "ok": true, "confirm": cid })).await && self.sec.json(&event).await
    }

    async fn confirm_answer(&mut self, id: &str, v: &Value) -> bool {
        let Some(cid) = v.get("cid").and_then(Value::as_str) else { return self.sec.json(&error(Value::from(id), "invalid")).await };
        let Some(cmd) = self.x.confirms.take(cid, Instant::now()) else { return self.sec.json(&error(Value::from(id), "notFound")).await };
        if cmd.get("t").and_then(Value::as_str) == Some(ASK_COMMAND) {
            let yes = v.get("ok") == Some(&Value::Bool(true)) && self.allowed("run.start");
            let answered = cmd.get("aid").and_then(Value::as_str).is_some_and(|aid| self.ctx.viewer.answer(aid, yes));
            let reply = if !answered { error(Value::from(id), "notFound") } else if yes { json!({ "re": id, "ok": true }) } else { json!({ "re": id, "ok": true, "cancelled": true }) };
            return self.sec.json(&reply).await;
        }
        if v.get("ok") != Some(&Value::Bool(true)) {
            return self.sec.json(&json!({ "re": id, "ok": true, "cancelled": true })).await;
        }
        let Some(t) = cmd.get("t").and_then(Value::as_str).map(str::to_owned) else {
            return self.sec.json(&error(Value::from(id), "invalid")).await;
        };
        if !self.allowed(&t) || self.shell_text_denied(&t, &cmd) {
            return self.refuse(id, &t).await;
        }
        if WS_COMMANDS.contains(&t.as_str()) {
            return self.call(id, &t, cmd, true).await;
        }
        match lookup(&t) {
            Some(spec) => {
                let now = Instant::now();
                if !self.ctx.viewer.take_rate(&self.device, now) || (spec.charges_write(&cmd) && !self.ctx.viewer.take_write(&self.device, now)) {
                    return self.sec.json(&error(Value::from(id), "rate")).await;
                }
                self.viewer_call(id, spec, cmd, true).await
            }
            None => self.sec.json(&error(Value::from(id), "invalid")).await,
        }
    }
}
