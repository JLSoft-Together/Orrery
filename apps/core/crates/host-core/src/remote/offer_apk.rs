use std::io::Read;
use std::net::IpAddr;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Instant;

use ring::digest::{Context, SHA256};
use serde_json::{json, Value};

use super::super::config::now_secs;
use super::super::ctx::Ctx;
use super::super::devices::Device;
use super::super::install::{is_apk, url_path, TicketKind};
use super::super::lan::is_private_v4;
use super::super::push_content::{clean, mask_text};
use super::super::viewer_events::run_log::valid_id;
use super::{now_ms, Extra, Job};
use crate::sync::lock;

const OWNER: &str = "offer-apk";
const SESSIONS: &str = "ccm:run-sessions";
const URLS_MAX: usize = 3;
const NAME_MAX: usize = 80;
const PATH_MAX: usize = 4096;
const BUILD: &str = "build";
const OUTPUTS: &str = "outputs";
const VERSION_MAX: usize = 40;
const NOTES_MAX: usize = 240;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Built {
    pub path: PathBuf,
    pub size: u64,
    pub app: String,
    pub variant: String,
}

pub fn find_session<'a>(list: &'a Value, id: &str) -> Option<&'a Value> {
    list.as_array()?.iter().find(|s| s["id"].as_str() == Some(id))
}

pub fn in_build(root: &Path, apk: &Path) -> bool {
    let Ok(rel) = apk.strip_prefix(root) else { return false };
    let parts: Vec<&std::ffi::OsStr> = rel.components().filter_map(|c| if let Component::Normal(p) = c { Some(p) } else { None }).collect();
    parts.windows(2).any(|w| w[0] == BUILD && w[1] == OUTPUTS)
}

fn text<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str).filter(|s| !s.is_empty() && s.len() <= PATH_MAX && !s.contains('\0'))
}

pub fn vet(session: &Value) -> Result<Built, &'static str> {
    let apk = session.get("apk").filter(|a| a.is_object()).ok_or("noApk")?;
    let (raw, cwd) = (text(apk, "path").ok_or("noApk")?, text(session, "cwd").ok_or("noApk")?);
    let path = std::fs::canonicalize(raw).map_err(|_| "gone")?;
    let root = std::fs::canonicalize(cwd).map_err(|_| "outside")?;
    if !in_build(&root, &path) {
        return Err("outside");
    }
    if !is_apk(&path) {
        return Err(if path.is_file() { "notApk" } else { "gone" });
    }
    let size = std::fs::metadata(&path).map_err(|_| "gone")?.len();
    let name = |key: &str| clean(apk.get(key).and_then(Value::as_str).unwrap_or(""), &mask_text, NAME_MAX);
    Ok(Built { path, size, app: name("applicationId"), variant: name("variant") })
}

pub fn sha256_hex(path: &Path) -> Option<String> {
    let mut file = std::fs::File::open(path).ok()?;
    let mut ctx = Context::new(&SHA256);
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        ctx.update(&buf[..n]);
    }
    Some(ctx.finish().as_ref().iter().map(|b| format!("{b:02x}")).collect())
}

pub fn urls_of(lan: &[std::net::SocketAddr], token_path: &str) -> Vec<String> {
    lan.iter().filter(|a| matches!(a.ip(), IpAddr::V4(v4) if is_private_v4(v4))).take(URLS_MAX).map(|a| format!("http://{}:{}{token_path}", a.ip(), a.port())).collect()
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Notes {
    pub version: String,
    pub notes: String,
}

impl Notes {
    pub fn from(arg: &Value) -> Notes {
        let field = |k: &str, max: usize| clean(arg.get(k).and_then(Value::as_str).unwrap_or(""), &mask_text, max);
        Notes { version: field("version", VERSION_MAX), notes: field("changelog", NOTES_MAX) }
    }
}

pub fn offer_value(built: &Built, sha: &str, urls: &[String], exp: u64, ticket: Option<&str>, notes: &Notes) -> Value {
    let mut v = json!({ "url": urls.first(), "urls": urls, "size": built.size, "sha256": sha, "app": built.app, "variant": built.variant, "exp": exp });
    if let Some(t) = ticket {
        v["ticket"] = json!(t);
    }
    if !notes.version.is_empty() {
        v["version"] = json!(notes.version);
    }
    if !notes.notes.is_empty() {
        v["notes"] = json!(notes.notes);
    }
    v
}

pub fn vet_file(root: &str, raw: &str) -> Result<Built, &'static str> {
    if raw.is_empty() || raw.len() > PATH_MAX || raw.contains('\0') || root.is_empty() || root.len() > PATH_MAX {
        return Err("invalid");
    }
    let path = std::fs::canonicalize(raw).map_err(|_| "gone")?;
    let base = std::fs::canonicalize(root).map_err(|_| "outside")?;
    if path.strip_prefix(&base).is_err() {
        return Err("outside");
    }
    if !is_apk(&path) {
        return Err(if path.is_file() { "notApk" } else { "gone" });
    }
    let size = std::fs::metadata(&path).map_err(|_| "gone")?.len();
    let name = path.file_stem().map(|s| clean(&s.to_string_lossy(), &mask_text, NAME_MAX)).unwrap_or_default();
    Ok(Built { path, size, app: name, variant: String::new() })
}

impl Ctx {
    pub fn offer_targets(&self) -> Vec<Job> {
        self.push_targets(Device::content_on).into_iter().filter(|j| j.web.is_some() || j.seal_key.is_some()).collect()
    }

    fn session_list(&self) -> Option<Value> {
        let env = self.host.viewer(OWNER, SESSIONS, json!([]), &[]);
        env.get("raw").filter(|r| r.is_array()).cloned()
    }

    pub fn queue_apk(&self, targets: Vec<Job>, apk: &Value, now: Instant) -> usize {
        let at = now_ms();
        let mut queued = 0;
        {
            let mut st = lock(&self.push);
            for job in targets.into_iter().filter(|j| j.content) {
                if !st.admit_kind(&job.device, "", "apk", now, at) {
                    continue;
                }
                st.push(Job { kind: "apk", extra: Extra { apk: Some(apk.clone()), ..Extra::default() }, ..job });
                queued += 1;
            }
        }
        if queued > 0 {
            self.push_wake.notify_one();
        }
        queued
    }

    fn ready_targets(&self) -> Result<Vec<Job>, &'static str> {
        if !self.running.load(Ordering::SeqCst) {
            return Err("off");
        }
        let targets = self.offer_targets();
        if targets.is_empty() {
            return Err("none");
        }
        if urls_of(&self.lan(), "").is_empty() && !self.relay_ready() {
            return Err("lan");
        }
        Ok(targets)
    }

    fn relay_ready(&self) -> bool {
        self.relay_state() != "off"
    }

    fn offer_built(&self, targets: Vec<Job>, built: &Built, notes: &Notes, now: Instant) -> Result<usize, &'static str> {
        let sha = sha256_hex(&built.path).ok_or("gone")?;
        let lan = self.lan();
        let urls = if urls_of(&lan, "").is_empty() {
            Vec::new()
        } else {
            let (token, _) = self.install.issue_with(TicketKind::ApkOffer, built.path.clone(), built.variant.clone(), now_secs()).ok_or("rng")?;
            urls_of(&lan, &url_path(&token))
        };
        let relay = if self.relay_ready() { self.apk_relay.issue(built.path.clone(), built.size, now_secs()) } else { None };
        if urls.is_empty() && relay.is_none() {
            return Err("lan");
        }
        let exp = now_secs() + super::super::apk_relay::TTL;
        let value = offer_value(built, &sha, &urls, exp, relay.as_ref().map(|(t, _)| t.as_str()), notes);
        match self.queue_apk(targets, &value, now) {
            0 => Err("limit"),
            n => Ok(n),
        }
    }

    pub fn offer_apk(&self, session_id: &str, now: Instant) -> Result<usize, &'static str> {
        if !self.running.load(Ordering::SeqCst) {
            return Err("off");
        }
        if !valid_id(session_id) {
            return Err("invalid");
        }
        let targets = self.ready_targets()?;
        let list = self.session_list().ok_or("offline")?;
        let session = find_session(&list, session_id).ok_or("notFound")?;
        let built = vet(session)?;
        self.offer_built(targets, &built, &Notes::default(), now)
    }

    pub fn offer_file(&self, root: &str, path: &str, notes: &Notes, now: Instant) -> Result<usize, &'static str> {
        let targets = self.ready_targets()?;
        let built = vet_file(root, path)?;
        self.offer_built(targets, &built, notes, now)
    }
}

impl super::super::Remote {
    pub fn offer_file(&self, arg: &Value) -> Value {
        let (root, path) = (arg["root"].as_str().unwrap_or(""), arg["path"].as_str().unwrap_or(""));
        let Some(ctx) = lock(&self.ctx).clone() else { return json!({ "ok": false, "error": "off" }) };
        match ctx.offer_file(root, path, &Notes::from(arg), Instant::now()) {
            Ok(sent) => json!({ "ok": true, "sent": sent }),
            Err(error) => json!({ "ok": false, "error": error }),
        }
    }

    pub fn offer_apk(&self, arg: &Value) -> Value {
        let id = arg.as_str().or_else(|| arg["sessionId"].as_str()).unwrap_or("");
        let Some(ctx) = lock(&self.ctx).clone() else { return json!({ "ok": false, "error": "off" }) };
        match ctx.offer_apk(id, Instant::now()) {
            Ok(sent) => json!({ "ok": true, "sent": sent }),
            Err(error) => json!({ "ok": false, "error": error }),
        }
    }
}

#[cfg(test)]
#[path = "offer_apk_tests.rs"]
mod tests;
