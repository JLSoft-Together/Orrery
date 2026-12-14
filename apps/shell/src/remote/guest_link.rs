use std::sync::Mutex;
use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use core_remote_proto::pair::PairTicket;
use core_remote_proto::relay::GuestTicket;
use core_remote_proto::StaticKeypair;
use serde_json::{json, Value};
use tokio::sync::watch;

use crate::state::{lock, take_slot};

pub const MIN_TTL: u64 = 1800;
pub const MAX_TTL: u64 = 86_400;
pub const MAX_LINKS: usize = 5;
pub const MAX_PANES: usize = 16;
pub const CREATE_MAX: usize = 10;
pub const CREATE_WINDOW: Duration = Duration::from_secs(3600);
pub const ID_PREFIX: &str = "guest-";
pub const FRAGMENT_VERSION: u64 = 1;
const PANE_KEY_MAX: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub id: String,
    pub key: [u8; 32],
    pub hash: [u8; 32],
    pub panes: Vec<String>,
    pub exp: u64,
    pub created: u64,
    pub used: bool,
    pub live: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Invalid,
    Full,
    Rate,
    Internal,
}

impl Refusal {
    pub fn code(self) -> &'static str {
        match self {
            Refusal::Invalid => "invalid",
            Refusal::Full => "full",
            Refusal::Rate => "rate",
            Refusal::Internal => "internal",
        }
    }
}

pub struct Secret {
    pub private: [u8; 32],
    pub public: [u8; 32],
    pub ticket: String,
    pub hash: [u8; 32],
    pub id: String,
}

pub fn fresh_secret() -> Option<Secret> {
    let pair = StaticKeypair::generate().ok()?;
    let ticket = PairTicket::generate().ok()?;
    let id = format!("{ID_PREFIX}{}", crate::config::try_random_hex(8).ok()?);
    Some(Secret { private: *pair.export_private(), public: *pair.public(), ticket: ticket.as_str().to_owned(), hash: ticket.hash(), id })
}

pub fn fragment(machine: &str, mkey: &[u8; 32], secret: &Secret, exp: u64) -> String {
    let body = json!({
        "v": FRAGMENT_VERSION,
        "m": machine,
        "k": URL_SAFE_NO_PAD.encode(mkey),
        "d": secret.id,
        "s": URL_SAFE_NO_PAD.encode(secret.private),
        "t": secret.ticket,
        "e": exp,
    });
    URL_SAFE_NO_PAD.encode(body.to_string())
}

#[cfg(test)]
pub fn read_fragment(code: &str) -> Option<Value> {
    let raw = URL_SAFE_NO_PAD.decode(code).ok()?;
    let v: Value = serde_json::from_slice(&raw).ok()?;
    (v["v"].as_u64() == Some(FRAGMENT_VERSION)).then_some(v)
}

pub fn valid_ttl(ttl: u64) -> bool {
    (MIN_TTL..=MAX_TTL).contains(&ttl)
}

pub fn clean_panes(raw: &Value) -> Option<Vec<String>> {
    let list = raw.as_array()?;
    let mut out: Vec<String> = Vec::new();
    for item in list {
        let key = item.as_str().filter(|k| !k.is_empty() && k.len() <= PANE_KEY_MAX && !k.chars().any(char::is_control))?;
        if !out.iter().any(|k| k == key) {
            out.push(key.to_owned());
        }
    }
    (!out.is_empty() && out.len() <= MAX_PANES).then_some(out)
}

#[derive(Default)]
pub struct Book {
    links: Vec<Link>,
    made: Vec<Instant>,
}

impl Book {
    pub fn prune(&mut self, now: u64) -> bool {
        let before = self.links.len();
        self.links.retain(|l| l.exp > now);
        before != self.links.len()
    }

    pub fn add(&mut self, secret: &Secret, panes: Vec<String>, ttl: u64, now: u64, at: Instant) -> Result<u64, Refusal> {
        if !valid_ttl(ttl) || panes.is_empty() || panes.len() > MAX_PANES {
            return Err(Refusal::Invalid);
        }
        self.prune(now);
        if self.links.len() >= MAX_LINKS {
            return Err(Refusal::Full);
        }
        if !take_slot(&mut self.made, at, CREATE_MAX, CREATE_WINDOW) {
            return Err(Refusal::Rate);
        }
        let exp = now + ttl;
        self.links.push(Link { id: secret.id.clone(), key: secret.public, hash: secret.hash, panes, exp, created: now, used: false, live: false });
        Ok(exp)
    }

    pub fn may_admit(&self, id: &str, key: &[u8; 32], now: u64) -> bool {
        self.links.iter().any(|l| l.id == id && l.key == *key && !l.used && l.exp > now)
    }

    pub fn admit(&mut self, id: &str, key: &[u8; 32], now: u64) -> Option<(Vec<String>, u64)> {
        let link = self.links.iter_mut().find(|l| l.id == id && l.key == *key && !l.used && l.exp > now)?;
        link.used = true;
        link.live = true;
        Some((link.panes.clone(), link.exp))
    }

    pub fn holds(&self, id: &str, now: u64) -> bool {
        self.links.iter().any(|l| l.id == id && l.exp > now)
    }

    pub fn closed(&mut self, id: &str) {
        if let Some(l) = self.links.iter_mut().find(|l| l.id == id) {
            l.live = false;
        }
    }

    pub fn revoke(&mut self, id: &str) -> bool {
        let before = self.links.len();
        self.links.retain(|l| l.id != id);
        before != self.links.len()
    }

    pub fn revoke_all(&mut self) -> Vec<String> {
        self.links.drain(..).map(|l| l.id).collect()
    }

    #[cfg(test)]
    pub fn expire_at(&mut self, id: &str, exp: u64) {
        if let Some(l) = self.links.iter_mut().find(|l| l.id == id) {
            l.exp = exp;
        }
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.links.len()
    }

    pub fn tickets(&self, now: u64) -> Vec<GuestTicket> {
        self.links.iter().filter(|l| l.exp > now).map(|l| GuestTicket { hash: l.hash, ttl: (l.exp - now).min(MAX_TTL), used: l.used }).collect()
    }

    pub fn json(&self, now: u64) -> Value {
        let rows: Vec<Value> = self
            .links
            .iter()
            .filter(|l| l.exp > now)
            .map(|l| json!({ "id": l.id, "panes": l.panes, "exp": l.exp, "created": l.created, "used": l.used, "live": l.live }))
            .collect();
        Value::Array(rows)
    }
}

pub struct Guests {
    pub book: Mutex<Book>,
    rev: watch::Sender<u64>,
}

impl Default for Guests {
    fn default() -> Guests {
        Guests { book: Mutex::new(Book::default()), rev: watch::channel(0).0 }
    }
}

impl Guests {
    pub fn bump(&self) {
        self.rev.send_modify(|r| *r += 1);
    }

    pub fn rev(&self) -> u64 {
        *self.rev.borrow()
    }

    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.rev.subscribe()
    }

    pub fn tickets(&self, now: u64) -> Vec<GuestTicket> {
        let mut book = lock(&self.book);
        book.prune(now);
        book.tickets(now)
    }
}
