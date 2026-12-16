use std::collections::BTreeMap;

use core_desk::update::github::is_allowed_native_download;
use core_desk::update::semver::{is_newer, parse_semver};
use serde_json::Value;

use super::error::UpdateError;
use crate::channel::Channel;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    Windows,
    MacOs,
}

impl Os {
    pub fn current() -> Os {
        if cfg!(windows) {
            Os::Windows
        } else {
            Os::MacOs
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeAsset {
    pub url: String,
    pub signature: String,
    pub sha256: Option<String>,
    pub size: Option<u64>,
    pub min_os: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeFeed {
    pub version: String,
    pub notes: String,
    pub pub_date: Option<String>,
    pub min_windows: Option<String>,
    pub min_macos: Option<String>,
    pub platforms: BTreeMap<String, NativeAsset>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub version: String,
    pub name: String,
    pub asset: NativeAsset,
}

pub fn normalize_arch(raw: &str) -> &str {
    match raw {
        "aarch64" => "arm64",
        "x86_64" | "amd64" => "x64",
        other => other,
    }
}

pub fn platform_key(os: Os, arch: &str) -> Option<&'static str> {
    match (os, normalize_arch(arch)) {
        (Os::Windows, "x64") => Some("windows-x86_64"),
        (Os::MacOs, "arm64") => Some("darwin-aarch64"),
        (Os::MacOs, "x64") => Some("darwin-x86_64"),
        _ => None,
    }
}

pub fn asset_stem(channel: Channel) -> Option<&'static str> {
    match channel {
        Channel::Preview => Some("Orrery_Preview"),
        Channel::Stable => Some("Orrery"),
        Channel::Tauri => None,
    }
}

pub fn expected_name(channel: Channel, os: Os, arch: &str, version: &str) -> Option<String> {
    let stem = asset_stem(channel)?;
    match os {
        Os::Windows => Some(format!("{stem}_Setup_{version}.exe")),
        Os::MacOs => {
            let arch = normalize_arch(arch);
            matches!(arch, "arm64" | "x64").then(|| format!("{stem}_{version}_{arch}.dmg"))
        }
    }
}

fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned)
}

fn min_os_of(v: Option<&Value>) -> (Option<String>, Option<String>) {
    match v {
        Some(Value::String(s)) => (Some(s.clone()), Some(s.clone())),
        Some(o @ Value::Object(_)) => (text(o, "windows"), text(o, "macos")),
        _ => (None, None),
    }
}

fn parse_asset(v: &Value) -> Option<NativeAsset> {
    let url = text(v, "url")?;
    let (w, m) = min_os_of(v.get("minOs"));
    let min_os = if cfg!(windows) { w } else { m };
    Some(NativeAsset {
        url,
        signature: text(v, "signature").unwrap_or_default(),
        sha256: text(v, "sha256"),
        size: v.get("size").and_then(Value::as_u64).filter(|n| *n > 0),
        min_os,
    })
}

pub fn parse_feed(raw: &str) -> Result<NativeFeed, UpdateError> {
    let v: Value = serde_json::from_str(raw).map_err(|_| UpdateError::BadFeed)?;
    let version = text(&v, "version").ok_or(UpdateError::BadFeed)?;
    parse_semver(&version).ok_or(UpdateError::BadFeed)?;
    let (min_windows, min_macos) = min_os_of(v.get("minOs"));
    let mut platforms = BTreeMap::new();
    for (k, p) in v.get("platforms").and_then(Value::as_object).ok_or(UpdateError::BadFeed)? {
        if let Some(a) = parse_asset(p) {
            platforms.insert(k.clone(), a);
        }
    }
    Ok(NativeFeed {
        version,
        notes: text(&v, "notes").unwrap_or_default(),
        pub_date: text(&v, "pubDate").or_else(|| text(&v, "pub_date")),
        min_windows,
        min_macos,
        platforms,
    })
}

fn dotted(s: &str) -> Option<Vec<u32>> {
    let parts: Option<Vec<u32>> = s.trim().split('.').map(|p| p.parse().ok()).collect();
    parts.filter(|p| !p.is_empty())
}

pub fn os_version_ok(min: &str, have: Option<&str>) -> bool {
    let (Some(need), Some(have)) = (dotted(min), have.and_then(dotted)) else { return false };
    let n = need.len().max(have.len());
    let pad = |v: &[u32]| (0..n).map(|i| v.get(i).copied().unwrap_or(0)).collect::<Vec<_>>();
    pad(&have) >= pad(&need)
}

pub fn url_name(url: &str) -> Option<String> {
    let path = url.split(['?', '#']).next()?;
    let name = path.rsplit('/').next()?;
    let ok = !name.is_empty() && name.len() <= 120 && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_'));
    ok.then(|| name.to_owned())
}

pub struct Query<'a> {
    pub channel: Channel,
    pub os: Os,
    pub arch: &'a str,
    pub current: &'a str,
    pub os_version: Option<&'a str>,
    pub allow_local: bool,
}

pub fn select(feed: &NativeFeed, q: &Query) -> Result<Selection, UpdateError> {
    asset_stem(q.channel).ok_or(UpdateError::WrongChannel)?;
    let key = platform_key(q.os, q.arch).ok_or(UpdateError::NoAsset)?;
    let asset = feed.platforms.get(key).ok_or(UpdateError::NoAsset)?;
    if !is_newer(&feed.version, q.current) {
        return Err(UpdateError::NotNewer);
    }
    let feed_min = if q.os == Os::Windows { feed.min_windows.as_deref() } else { feed.min_macos.as_deref() };
    for min in [feed_min, asset.min_os.as_deref()].into_iter().flatten() {
        if !os_version_ok(min, q.os_version) {
            return Err(UpdateError::OsTooOld);
        }
    }
    if !is_allowed_native_download(&asset.url, q.allow_local) {
        return Err(UpdateError::BadUrl);
    }
    let name = url_name(&asset.url).ok_or(UpdateError::BadName)?;
    if expected_name(q.channel, q.os, q.arch, &feed.version).as_deref() != Some(name.as_str()) {
        return Err(UpdateError::BadName);
    }
    if asset.signature.is_empty() {
        return Err(UpdateError::SignatureMissing);
    }
    if asset.sha256.is_none() {
        return Err(UpdateError::ShaMissing);
    }
    Ok(Selection { version: feed.version.clone(), name, asset: asset.clone() })
}

pub fn check_downloaded_name(channel: Channel, os: Os, arch: &str, version: &str, file_name: &str) -> Result<(), UpdateError> {
    match expected_name(channel, os, arch, version) {
        Some(n) if n == file_name => Ok(()),
        Some(_) => Err(UpdateError::BadName),
        None => Err(UpdateError::WrongChannel),
    }
}
