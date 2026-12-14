use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use serde_json::Value;
use ureq::tls::{RootCerts, TlsConfig};

use super::install::{is_apk, MAX_APK};

pub const REPO: &str = "JLSoft-Together/Orrery";
pub const ASSET: &str = "orrery-remote.apk";
pub const TAG_PREFIX: &str = "remote-apk-v";
const DIR: &str = "apk";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
const RESPONSE_TIMEOUT: Duration = Duration::from_secs(30);
const BODY_TIMEOUT: Duration = Duration::from_secs(30 * 60);
const MAX_LIST: u64 = 2 * 1024 * 1024;
pub const RETRY_AFTER_SECS: u64 = 10 * 60;

static BUSY: AtomicBool = AtomicBool::new(false);
static FAILED_AT: AtomicU64 = AtomicU64::new(0);

pub fn cache_dir(data: &Path) -> PathBuf {
    data.join(DIR)
}

pub fn file_name(version: &str) -> String {
    let v: String = version.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+')).collect();
    format!("orrery-remote-{v}.apk")
}

pub fn version_of(path: &Path) -> String {
    path.file_name()
        .and_then(|n| n.to_str())
        .and_then(|n| n.strip_prefix("orrery-remote-"))
        .and_then(|n| n.strip_suffix(".apk"))
        .unwrap_or("")
        .to_owned()
}

pub fn download_url(version: &str) -> String {
    format!("https://github.com/{REPO}/releases/download/{TAG_PREFIX}{version}/{ASSET}")
}

fn version_key(v: &str) -> Vec<u64> {
    v.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).map(|p| p.parse().unwrap_or(0)).collect()
}

pub fn cached(data: &Path, want: &str) -> Option<(PathBuf, String)> {
    let dir = cache_dir(data);
    let exact = dir.join(file_name(want));
    if is_apk(&exact) {
        return Some((exact, want.to_owned()));
    }
    std::fs::read_dir(&dir)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| is_apk(p) && !version_of(p).is_empty())
        .max_by_key(|p| version_key(&version_of(p)))
        .map(|p| {
            let v = version_of(&p);
            (p, v)
        })
}

pub fn latest_tag(list: &Value) -> Option<String> {
    list.as_array()?
        .iter()
        .filter(|r| r["draft"] != Value::Bool(true))
        .filter(|r| r["assets"].as_array().is_some_and(|a| a.iter().any(|x| x["name"].as_str() == Some(ASSET))))
        .filter_map(|r| r["tag_name"].as_str()?.strip_prefix(TAG_PREFIX).map(str::to_owned))
        .max_by_key(|v| version_key(v))
}

pub fn is_zip(head: &[u8]) -> bool {
    head.starts_with(b"PK\x03\x04")
}

fn agent() -> ureq::Agent {
    let tls = TlsConfig::builder().root_certs(RootCerts::PlatformVerifier).build();
    ureq::Agent::config_builder().timeout_connect(Some(CONNECT_TIMEOUT)).timeout_recv_response(Some(RESPONSE_TIMEOUT)).timeout_recv_body(Some(BODY_TIMEOUT)).max_redirects(5).http_status_as_error(false).tls_config(tls).build().into()
}

fn fetch_to(agent: &ureq::Agent, url: &str, dest: &Path) -> bool {
    let Ok(mut res) = agent.get(url).header("user-agent", "orrery-desktop").call() else { return false };
    if res.status().as_u16() != 200 {
        return false;
    }
    let part = dest.with_extension("part");
    let Ok(mut out) = std::fs::File::create(&part) else { return false };
    let mut reader = res.body_mut().with_config().limit(MAX_APK).reader();
    let mut buf = vec![0u8; 64 * 1024];
    let mut total = 0u64;
    let mut head = Vec::new();
    loop {
        let n = match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(_) => {
                drop(out);
                let _ = std::fs::remove_file(&part);
                return false;
            }
        };
        if head.len() < 4 {
            head.extend_from_slice(&buf[..n.min(4)]);
        }
        total += n as u64;
        if out.write_all(&buf[..n]).is_err() {
            drop(out);
            let _ = std::fs::remove_file(&part);
            return false;
        }
    }
    drop(out);
    if total == 0 || !is_zip(&head) || std::fs::rename(&part, dest).is_err() {
        let _ = std::fs::remove_file(&part);
        return false;
    }
    true
}

fn list_tag(agent: &ureq::Agent) -> Option<String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases?per_page=50");
    let mut res = agent.get(&url).header("user-agent", "orrery-desktop").header("accept", "application/vnd.github+json").call().ok()?;
    if res.status().as_u16() != 200 {
        return None;
    }
    let text = res.body_mut().with_config().limit(MAX_LIST).read_to_string().ok()?;
    latest_tag(&serde_json::from_str(&text).ok()?)
}

pub fn fetch(data: &Path, want: &str) -> Option<(PathBuf, String)> {
    let dir = cache_dir(data);
    std::fs::create_dir_all(&dir).ok()?;
    let agent = agent();
    let exact = dir.join(file_name(want));
    if !want.is_empty() && fetch_to(&agent, &download_url(want), &exact) {
        return Some((exact, want.to_owned()));
    }
    let tag = list_tag(&agent)?;
    let dest = dir.join(file_name(&tag));
    if is_apk(&dest) || fetch_to(&agent, &download_url(&tag), &dest) {
        return Some((dest, tag));
    }
    None
}

pub fn busy() -> bool {
    BUSY.load(Ordering::SeqCst)
}

pub fn may_retry(now: u64, failed_at: u64) -> bool {
    failed_at == 0 || now.saturating_sub(failed_at) >= RETRY_AFTER_SECS
}

pub fn ensure(data: PathBuf, want: String) {
    let now = super::config::now_secs();
    if !may_retry(now, FAILED_AT.load(Ordering::SeqCst)) || cached(&data, &want).is_some_and(|(_, v)| v == want) || BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    let spawned = std::thread::Builder::new().name("apk-release".into()).spawn(move || {
        let ok = fetch(&data, &want).is_some_and(|(_, v)| v == want);
        if !ok {
            FAILED_AT.store(super::config::now_secs(), Ordering::SeqCst);
            eprintln!("[remote] apk release fetch for {want} did not get that version");
        }
        BUSY.store(false, Ordering::SeqCst);
    });
    if spawned.is_err() {
        BUSY.store(false, Ordering::SeqCst);
    }
}
