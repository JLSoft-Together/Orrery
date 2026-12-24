use super::github::{is_allowed_native_download, is_allowed_native_hop, is_feed_download, Feed, FeedRelease};
use super::net;
use super::pick::FeedAsset;
use super::semver::parse_semver;
use serde_json::Value;
use std::io::Read;
use std::time::Duration;
use url::Url;

const FEED_LIMIT: u64 = 1024 * 1024;
const NOTES_MAX: usize = 40_000;
const MAX_FEED_HOPS: usize = 5;

pub fn platform_key(asset_kind: &str, arch: &str) -> Option<&'static str> {
    match (asset_kind, arch) {
        ("nsis", "x64") => Some("windows-x86_64"),
        ("mac", "arm64") => Some("darwin-aarch64"),
        ("mac", "x64") => Some("darwin-x86_64"),
        _ => None,
    }
}

pub fn expected_name(channel: &str, asset_kind: &str, arch: &str, version: &str) -> Option<String> {
    let stem = match channel {
        "preview" => "Orrery_Preview",
        "stable" => "Orrery",
        _ => return None,
    };
    match (asset_kind, arch) {
        ("nsis", _) => Some(format!("{stem}_Setup_{version}.exe")),
        ("mac", "arm64" | "x64") => Some(format!("{stem}_{version}_{arch}.dmg")),
        _ => None,
    }
}

pub fn is_native_feed(raw: &str, allow_local: bool) -> bool {
    let Ok(u) = Url::parse(raw) else { return false };
    if is_feed_download(&u) {
        return true;
    }
    allow_local && u.scheme() == "http" && matches!(u.host_str(), Some("127.0.0.1" | "localhost")) && u.path().ends_with("/latest.json")
}

fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned)
}

fn digest_hex(raw: &str) -> Option<String> {
    let hex = raw.get(..7).filter(|p| p.eq_ignore_ascii_case("sha256:")).and_then(|_| raw.get(7..)).unwrap_or(raw);
    (hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then(|| hex.to_ascii_lowercase())
}

fn macos_major_of(v: Option<&Value>) -> Option<u32> {
    let raw = match v? {
        Value::String(s) => s.clone(),
        o @ Value::Object(_) => text(o, "macos")?,
        _ => return None,
    };
    raw.split('.').next()?.parse().ok()
}

fn url_name(url: &str) -> Option<String> {
    let name = url.split(['?', '#']).next()?.rsplit('/').next()?;
    (!name.is_empty() && name.len() <= 120 && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_'))).then(|| name.to_owned())
}

pub fn parse_native(json: &Value, key: &str, allow_local: bool) -> Option<FeedRelease> {
    let raw_version = text(json, "version")?;
    parse_semver(&raw_version)?;
    let entry = json.get("platforms")?.get(key)?;
    let url = text(entry, "url").filter(|u| is_allowed_native_download(u, allow_local))?;
    let name = url_name(&url)?;
    let asset = FeedAsset {
        name,
        size: entry.get("size").and_then(Value::as_f64).filter(|n| *n > 0.0).unwrap_or(0.0),
        url,
        sha256: text(entry, "sha256").as_deref().and_then(digest_hex),
        signature: text(entry, "signature"),
    };
    let notes = text(json, "notes").map(|n| crate::js::slice(&n, NOTES_MAX)).unwrap_or_default();
    let min_macos = macos_major_of(entry.get("minOs")).or_else(|| macos_major_of(json.get("minOs")));
    Some(FeedRelease {
        version: raw_version.clone(),
        name: raw_version,
        date: text(json, "pubDate").or_else(|| text(json, "pub_date")),
        notes,
        min_macos,
        url: super::github::RELEASES_PAGE.to_string(),
        assets: vec![asset],
    })
}

pub fn fetch_native(feed: &str, allow_local: bool, timeout: Duration, key: Option<&str>) -> Feed {
    let Some(key) = key else { return Feed::Error("no-asset") };
    if !is_native_feed(feed, allow_local) {
        return Feed::Error("feed");
    }
    let agent = net::agent(Some(timeout), 0);
    let mut current = feed.to_string();
    let mut res = None;
    for _ in 0..MAX_FEED_HOPS {
        let r = match agent.get(&current).call() {
            Ok(r) => r,
            Err(_) => return Feed::Error("offline"),
        };
        if (300..400).contains(&r.status().as_u16()) {
            let Some(loc) = r.headers().get("location").and_then(|v| v.to_str().ok()) else { return Feed::Error("feed") };
            let Some(next) = Url::parse(&current).ok().and_then(|b| b.join(loc).ok()) else { return Feed::Error("feed") };
            if !is_allowed_native_hop(next.as_str(), allow_local) {
                return Feed::Error("feed");
            }
            current = next.to_string();
            continue;
        }
        res = Some(r);
        break;
    }
    let Some(mut res) = res else { return Feed::Error("feed") };
    let status = res.status().as_u16();
    if status == 404 {
        return Feed::Release(None);
    }
    if !(200..300).contains(&status) {
        return Feed::Error("feed");
    }
    let mut bytes = Vec::new();
    if res.body_mut().with_config().limit(FEED_LIMIT).reader().read_to_end(&mut bytes).is_err() {
        return Feed::Error("feed");
    }
    match serde_json::from_slice::<Value>(&bytes) {
        Ok(v) => Feed::Release(parse_native(&v, key, allow_local).map(Box::new)),
        Err(_) => Feed::Error("feed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn feed() -> Value {
        json!({
            "version": "5.0.0-preview.3", "minOs": {"windows": "10.0.17763", "macos": "15.0"}, "notes": "hi", "pubDate": "2026-12-16T00:00:00Z",
            "platforms": {
                "darwin-aarch64": {"url": "https://github.com/JLSoft-Together/Orrery/releases/download/preview-v5.0.0-preview.3/Orrery_Preview_5.0.0-preview.3_arm64.dmg", "signature": "sig", "sha256": "A".repeat(64), "size": 100},
                "windows-x86_64": {"url": "https://evil.example/Orrery_Preview_Setup_5.0.0-preview.3.exe", "signature": "sig", "sha256": "a".repeat(64)}
            }
        })
    }

    #[test]
    fn picks_the_platform_entry() {
        let r = parse_native(&feed(), "darwin-aarch64", false).unwrap();
        assert_eq!((r.version.as_str(), r.min_macos, r.assets.len()), ("5.0.0-preview.3", Some(15), 1));
        let a = &r.assets[0];
        assert_eq!(a.name, "Orrery_Preview_5.0.0-preview.3_arm64.dmg");
        assert_eq!((a.size, a.signature.as_deref(), a.sha256.as_deref()), (100.0, Some("sig"), Some("a".repeat(64).as_str())));
        assert!(parse_native(&feed(), "darwin-x86_64", false).is_none());
    }

    #[test]
    fn rejects_downloads_outside_github() {
        assert!(parse_native(&feed(), "windows-x86_64", false).is_none());
        let mut local = feed();
        local["platforms"]["windows-x86_64"]["url"] = json!("http://127.0.0.1:9/Orrery_Preview_Setup_5.0.0-preview.3.exe");
        assert!(parse_native(&local, "windows-x86_64", false).is_none());
        assert!(parse_native(&local, "windows-x86_64", true).is_some());
    }

    #[test]
    fn bad_digest_is_dropped_not_guessed() {
        let mut f = feed();
        f["platforms"]["darwin-aarch64"]["sha256"] = json!("xyz");
        assert!(parse_native(&f, "darwin-aarch64", false).unwrap().assets[0].sha256.is_none());
    }

    #[test]
    fn unsigned_entry_keeps_a_prefixed_digest() {
        let mut f = feed();
        let entry = &mut f["platforms"]["darwin-aarch64"];
        entry["sha256"] = json!(format!("SHA256:{}", "B".repeat(64)));
        entry.as_object_mut().unwrap().remove("signature");
        let a = &parse_native(&f, "darwin-aarch64", false).unwrap().assets[0];
        assert_eq!((a.sha256.as_deref(), a.signature.as_deref()), (Some("b".repeat(64).as_str()), None));
        f["platforms"]["darwin-aarch64"]["sha256"] = json!("sha256:");
        assert!(parse_native(&f, "darwin-aarch64", false).unwrap().assets[0].sha256.is_none());
    }

    #[test]
    fn feed_gate_and_platform_keys() {
        assert!(is_native_feed("https://github.com/JLSoft-Together/Orrery/releases/download/feed-stable/latest.json", false));
        assert!(!is_native_feed("https://api.github.com/repos/JLSoft-Together/Orrery/releases/latest", false));
        assert!(!is_native_feed("http://127.0.0.1:1/latest.json", false));
        assert!(is_native_feed("http://127.0.0.1:1/latest.json", true));
        assert!(!is_native_feed("http://127.0.0.1:1/other.json", true));
        assert_eq!(platform_key("nsis", "x64"), Some("windows-x86_64"));
        assert_eq!(platform_key("mac", "arm64"), Some("darwin-aarch64"));
        assert_eq!(platform_key("mac", "x64"), Some("darwin-x86_64"));
        assert_eq!(platform_key("nsis", "arm64"), None);
        assert_eq!(platform_key("dev", "x64"), None);
    }
}
