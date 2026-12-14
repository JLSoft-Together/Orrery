use std::hash::{Hash, Hasher};
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use core_remote_proto::session::accept;
use core_remote_proto::MIN_PROTO;
use serde_json::{json, Value};
use tokio::sync::mpsc;
use tokio::time::{timeout_at, Instant};

use super::access_log::Entry;
use super::config::now_secs;
use super::ctx::{Admit, Ctx};
use super::dashboard::{error, Phone};
use super::guard_hooks::link_ip;
use super::guest_filter::{guest_allows, guest_snapshot};
use super::link::{Link, Out, Secure, CLOSE_DEVICE, CLOSE_HANDSHAKE, CLOSE_PROTO, CLOSE_RATE};
use super::pair;
use super::session::HELLO_WAIT;
use crate::state::lock;

pub const GUEST_NAME: &str = "guest";

pub struct Scope {
    pub id: String,
    pub panes: Vec<String>,
    pub exp: u64,
    pub sent: Option<u64>,
}

pub async fn until(scope: &Option<Scope>) {
    match scope {
        Some(s) => tokio::time::sleep(Duration::from_secs(s.exp.saturating_sub(now_secs()))).await,
        None => std::future::pending().await,
    }
}

fn row(ip: Option<IpAddr>, country: Option<&str>, result: &str, why: &str, id: Option<&str>) -> Entry {
    let mut e = Entry::row(now_secs(), ip.map_or_else(|| "?".to_owned(), |ip| ip.to_string()), "relay", result, why);
    e.country = country.filter(|c| c.len() == 2 && c.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())).map(str::to_owned);
    if let Some(id) = id {
        e.device = Some(GUEST_NAME.to_owned());
        e.dev = Some(id.to_owned());
    }
    e
}

async fn fail(ctx: &Ctx, link: &Link, code: u16, reason: &'static str, strike: Option<&'static str>, id: Option<&str>) {
    ctx.log_row(row(link_ip(link), link.origin.country.as_deref(), "fail", "guest", id));
    if let Some(why) = strike {
        let _ = link.out.send(Out::Strike(why)).await;
    }
    link.out.close(code, reason).await;
}

pub async fn serve(ctx: Arc<Ctx>, mut link: Link, deadline: Instant) {
    let msg1 = match timeout_at(deadline, link.rx.recv()).await {
        Ok(Some(m)) => m,
        Ok(None) => return,
        Err(_) => return fail(&ctx, &link, CLOSE_HANDSHAKE, "timeout", Some("timeout"), None).await,
    };
    if pair::is_pair_msg1(&msg1) {
        return fail(&ctx, &link, CLOSE_HANDSHAKE, "handshake", Some("handshake"), None).await;
    }
    let now = now_secs();
    let accepted = {
        let book = lock(&ctx.guests.book);
        accept(&ctx.keys.noise, &msg1, |id, key| book.may_admit(id, key, now))
    };
    let (session, msg2) = match accepted {
        Ok(v) => v,
        Err(core_remote_proto::Error::ProtoTooOld { .. }) => return link.out.close(CLOSE_PROTO, "old").await,
        Err(core_remote_proto::Error::ProtoTooNew { .. }) => return link.out.close(CLOSE_PROTO, "new").await,
        Err(core_remote_proto::Error::Unauthorized) => return fail(&ctx, &link, CLOSE_DEVICE, "device", Some("device"), None).await,
        Err(_) => return fail(&ctx, &link, CLOSE_HANDSHAKE, "handshake", Some("handshake"), None).await,
    };
    let id = session.device_id.clone();
    let Some((panes, exp)) = lock(&ctx.guests.book).admit(&id, &session.device_static, now_secs()) else {
        return fail(&ctx, &link, CLOSE_DEVICE, "device", None, Some(&id)).await;
    };
    ctx.guests.bump();
    if !link.out.send(Out::Msg(msg2)).await {
        return ctx.guest_gone(&id);
    }
    let sec = Secure { transport: session.transport, out: link.out.clone() };
    let mut phone = Phone::new(ctx.clone(), sec, id.clone());
    phone.guest = Some(Scope { id: id.clone(), panes, exp, sent: None });
    let Ok(Some(first)) = timeout_at(Instant::now() + HELLO_WAIT, link.rx.recv()).await else {
        fail(&ctx, &link, CLOSE_HANDSHAKE, "hello", None, Some(&id)).await;
        return ctx.guest_gone(&id);
    };
    let Some((rid, hello)) = phone.first_hello(&first) else {
        fail(&ctx, &link, CLOSE_HANDSHAKE, "hello", None, Some(&id)).await;
        return ctx.guest_gone(&id);
    };
    let (ctl_tx, ctl_rx) = mpsc::channel(4);
    let (every, dead) = *lock(&ctx.keepalive);
    phone.watch(every, dead);
    let live = match ctx.admit_guest(&id, ctl_tx) {
        Ok(n) => n,
        Err(Admit::Full | Admit::Held | Admit::Revoked) => {
            link.out.close(CLOSE_RATE, "sessions").await;
            return ctx.guest_gone(&id);
        }
    };
    if !lock(&ctx.guests.book).holds(&id, now_secs()) {
        ctx.drop_live(live);
        link.out.close(CLOSE_DEVICE, "revoked").await;
        return ctx.guest_gone(&id);
    }
    phone.via = "relay";
    phone.ip = link_ip(&link);
    link.budget.open();
    let opened = row(phone.ip, link.origin.country.as_deref(), "ok", "guest", Some(&id));
    ctx.log_row(opened.clone());
    ctx.changed();
    phone.start(&rid, &hello, link.rx, ctl_rx).await;
    let mut closed = opened;
    closed.at = now_secs();
    closed.result = "closed".to_owned();
    closed.why = "guest_end".to_owned();
    ctx.log_row(closed);
    ctx.drop_live(live);
    ctx.guest_gone(&id);
}

impl Ctx {
    pub fn guest_gone(&self, id: &str) {
        lock(&self.guests.book).closed(id);
        self.guests.bump();
        self.changed();
    }
}

fn digest(v: &Value) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    v.to_string().hash(&mut h);
    h.finish()
}

impl Phone {
    pub(super) fn guest_denied(&mut self) {
        let Some(scope) = self.guest.as_ref() else { return };
        let mut e = row(self.ip, None, "denied", "guest", Some(&scope.id));
        e.via = self.via.to_owned();
        self.ctx.log_row(e);
    }

    pub(super) async fn guest_command(&mut self, id: &str, t: &str, v: &Value) -> bool {
        if !guest_allows(t) {
            self.guest_denied();
            let mut reply = error(Value::from(id), "denied");
            reply["detail"] = Value::from("guest");
            return self.sec.json(&reply).await;
        }
        match t {
            "hello" => self.guest_hello(id, v).await,
            _ if !self.hello => self.sec.json(&error(Value::from(id), "invalid")).await,
            "ws.get" => {
                if let Some(s) = self.guest.as_mut() {
                    s.sent = None;
                }
                self.sec.json(&json!({ "re": id, "ok": true })).await && self.guest_ws().await
            }
            _ => {
                let pane = v["paneKey"].as_str().unwrap_or("");
                let inside = self.guest.as_ref().is_some_and(|s| s.panes.iter().any(|k| k == pane));
                if !inside {
                    return self.sec.json(&error(Value::from(id), "notFound")).await;
                }
                self.chat_command(id, t, v).await
            }
        }
    }

    pub(super) async fn guest_hello(&mut self, id: &str, v: &Value) -> bool {
        let proto = v.get("proto").and_then(Value::as_u64).unwrap_or(0);
        if proto < u64::from(MIN_PROTO) {
            let mut reply = error(Value::from(id), "proto");
            reply["min"] = Value::from(MIN_PROTO);
            self.sec.json(&reply).await;
            self.sec.close(CLOSE_PROTO, "old").await;
            return false;
        }
        self.hello = true;
        let Some(scope) = self.guest.as_ref() else { return false };
        let w = self.ctx.host.welcome();
        let reply = json!({
            "re": id,
            "ok": true,
            "guest": true,
            "name": self.ctx.name,
            "version": w.version,
            "proto": core_remote_proto::PROTO,
            "minProto": MIN_PROTO,
            "theme": w.theme,
            "locale": w.locale,
            "exp": scope.exp,
            "panes": scope.panes.len(),
            "chat": core_transcript::chat::PROTO,
            "control": false,
        });
        if !self.sec.json(&reply).await {
            return false;
        }
        if self.ctx.summary().is_none() {
            return self.refresh_summary().await;
        }
        self.guest_ws().await
    }

    pub(super) async fn guest_ws(&mut self) -> bool {
        let Some(summary) = self.ctx.summary() else { return true };
        let Some(scope) = self.guest.as_mut() else { return true };
        let event = guest_snapshot(&summary, &scope.panes, scope.exp);
        let mut probe = event.clone();
        probe["rev"] = Value::Null;
        let sig = digest(&probe);
        if scope.sent == Some(sig) {
            return true;
        }
        scope.sent = Some(sig);
        self.sec.json(&event).await
    }
}
