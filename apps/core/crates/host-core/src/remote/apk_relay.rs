use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::Mutex;

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use serde_json::{json, Value};

use super::config::now_secs;
use super::dashboard::{error, Phone};
use crate::sync::lock;

pub const CHUNK: u64 = 256 * 1024;
pub const TTL: u64 = 600;
pub const SLOTS: usize = 4;
const TOKEN_BYTES: usize = 16;
const TICKET_MAX: usize = 64;

#[derive(Clone)]
struct Slot {
    token: String,
    path: PathBuf,
    size: u64,
    exp: u64,
    device: Option<String>,
}

#[derive(Default)]
pub struct Book {
    slots: Mutex<Vec<Slot>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grant {
    pub path: PathBuf,
    pub size: u64,
    pub len: u64,
    pub last: bool,
}

fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub fn valid_ticket(t: &str) -> bool {
    (16..=TICKET_MAX).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

impl Book {
    pub fn issue(&self, path: PathBuf, size: u64, now: u64) -> Option<(String, u64)> {
        let mut raw = [0u8; TOKEN_BYTES];
        getrandom::fill(&mut raw).ok()?;
        let token = URL_SAFE_NO_PAD.encode(raw);
        let exp = now + TTL;
        let mut slots = lock(&self.slots);
        slots.retain(|s| now < s.exp);
        if slots.len() >= SLOTS {
            let victim = slots.iter().position(|s| s.device.is_none()).unwrap_or(0);
            slots.remove(victim);
        }
        slots.push(Slot { token: token.clone(), path, size, exp, device: None });
        Some((token, exp))
    }

    pub fn clear(&self) {
        lock(&self.slots).clear();
    }

    pub fn len(&self) -> usize {
        lock(&self.slots).len()
    }

    pub fn claim(&self, token: &str, device: &str, offset: u64, now: u64) -> Result<Grant, &'static str> {
        if !valid_ticket(token) || device.is_empty() {
            return Err("invalid");
        }
        let mut slots = lock(&self.slots);
        slots.retain(|s| now < s.exp);
        let idx = slots.iter().position(|s| same(&s.token, token)).ok_or("expired")?;
        let slot = &mut slots[idx];
        match &slot.device {
            Some(d) if d != device => return Err("used"),
            Some(_) => {}
            None => {
                slot.device = Some(device.to_owned());
                slot.exp = now + TTL;
            }
        }
        if !offset.is_multiple_of(CHUNK) || offset >= slot.size {
            return Err("invalid");
        }
        let len = CHUNK.min(slot.size - offset);
        let last = offset + len >= slot.size;
        let grant = Grant { path: slot.path.clone(), size: slot.size, len, last };
        if last {
            slots.remove(idx);
        }
        Ok(grant)
    }
}

pub fn read_chunk(g: &Grant, offset: u64) -> Result<Vec<u8>, &'static str> {
    let mut file = std::fs::File::open(&g.path).map_err(|_| "gone")?;
    if file.metadata().map_err(|_| "gone")?.len() != g.size {
        return Err("gone");
    }
    file.seek(SeekFrom::Start(offset)).map_err(|_| "gone")?;
    let mut buf = vec![0u8; g.len as usize];
    file.read_exact(&mut buf).map_err(|_| "gone")?;
    Ok(buf)
}

pub fn chunk_reply(id: &str, g: &Grant, offset: u64, bytes: &[u8]) -> Value {
    json!({ "re": id, "ok": true, "b64": STANDARD.encode(bytes), "offset": offset, "total": g.size, "eof": g.last })
}

impl Phone {
    pub(super) async fn apk_chunk(&mut self, id: &str, v: &Value) -> bool {
        let token = v.get("ticket").and_then(Value::as_str).unwrap_or("");
        let Some(offset) = v.get("offset").and_then(Value::as_u64) else { return self.sec.json(&error(Value::from(id), "invalid")).await };
        let grant = match self.ctx.apk_relay.claim(token, &self.device, offset, now_secs()) {
            Ok(g) => g,
            Err(code) => return self.sec.json(&error(Value::from(id), code)).await,
        };
        let read = {
            let g = grant.clone();
            tokio::task::spawn_blocking(move || read_chunk(&g, offset)).await
        };
        let reply = match read {
            Ok(Ok(bytes)) => chunk_reply(id, &grant, offset, &bytes),
            Ok(Err(code)) => error(Value::from(id), code),
            Err(_) => error(Value::from(id), "gone"),
        };
        self.sec.json(&reply).await
    }
}

#[cfg(test)]
#[path = "apk_relay_tests.rs"]
mod tests;
