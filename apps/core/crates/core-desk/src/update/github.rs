use super::net;
use super::pick::FeedAsset;
use super::semver::{clean_version, is_prerelease};
use crate::js;
use regex::Regex;
use serde_json::Value;
use std::io::Read;
use std::time::Duration;
use url::Url;

pub const DEFAULT_FEED: &str = "https://api.github.com/repos/JLSoft-Together/Orrery/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/JLSoft-Together/Orrery/releases/latest";
const NOTES_MAX: usize = 40_000;
const MAX_FEED_HOPS: usize = 5;
const FEED_LIMIT: u64 = 8 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct FeedRelease {
    pub version: String,
    pub name: String,
    pub date: Option<String>,
    pub notes: String,
    pub min_macos: Option<u32>,
    pub url: String,
    pub assets: Vec<FeedAsset>,
}

pub enum Feed {
    Release(Option<Box<FeedRelease>>),
    Error(&'static str),
}

pub fn parse_digest(raw: Option<&Value>) -> Option<String> {
    let s = raw?.as_str()?;
    let t = crate::claude::js_trim(s);
    let hex = t.get(..7).filter(|p| p.eq_ignore_ascii_case("sha256:")).and_then(|_| t.get(7..))?;
    (hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then(|| hex.to_lowercase())
}

fn parse_url(raw: &str) -> Option<Url> {
    Url::parse(raw).ok()
}

fn is_local(u: &Url) -> bool {
    u.scheme() == "http" && matches!(u.host_str(), Some("127.0.0.1" | "localhost"))
}

const FEED_REPO: &str = "JLSoft-Together/Orrery";

pub fn is_feed_download(u: &Url) -> bool {
    if u.scheme() != "https" || u.host_str() != Some("github.com") || !u.username().is_empty() || u.password().is_some() || u.port().is_some() || u.query().is_some() || u.fragment().is_some() {
        return false;
    }
    let Some(seg) = u.path_segments().map(|p| p.collect::<Vec<_>>()) else { return false };
    let &[owner, repo, "releases", "download", tag, "latest.json"] = seg.as_slice() else { return false };
    format!("{owner}/{repo}") == FEED_REPO && tag.strip_prefix("feed-").is_some_and(|t| !t.is_empty() && t.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_')))
}

pub fn is_allowed_feed(raw: &str, allow_local: bool) -> bool {
    parse_url(raw).is_some_and(|u| (u.scheme() == "https" && u.host_str() == Some("api.github.com")) || is_feed_download(&u) || (allow_local && is_local(&u)))
}

pub fn is_allowed_hop(raw: &str, allow_local: bool) -> bool {
    is_allowed_feed(raw, allow_local) || is_allowed_download(raw, allow_local)
}

pub fn parse_min_macos(notes: &str) -> Option<u32> {
    static R: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re = R.get_or_init(|| Regex::new(r"^<!--\s*min-macos:\s*([0-9]{1,3})(?:\.[0-9]{1,3}){0,2}\s*-->").expect("regex"));
    re.captures(crate::claude::js_trim(notes)).and_then(|c| c.get(1)?.as_str().parse().ok())
}

pub fn is_allowed_download(raw: &str, allow_local: bool) -> bool {
    let Some(u) = parse_url(raw) else { return false };
    if allow_local && is_local(&u) {
        return true;
    }
    if u.scheme() != "https" || !u.username().is_empty() || u.password().is_some() {
        return false;
    }
    let host = u.host_str().unwrap_or("");
    host == "github.com" || host.ends_with(".githubusercontent.com")
}

fn plain_https(u: &Url) -> bool {
    u.scheme() == "https" && u.username().is_empty() && u.password().is_none() && u.port().is_none() && u.fragment().is_none()
}

pub fn is_allowed_native_download(raw: &str, allow_local: bool) -> bool {
    let Some(u) = parse_url(raw) else { return false };
    if allow_local && is_local(&u) {
        return true;
    }
    if !plain_https(&u) || u.query().is_some() || u.host_str() != Some("github.com") {
        return false;
    }
    let Some(seg) = u.path_segments().map(|p| p.collect::<Vec<_>>()) else { return false };
    let &[owner, repo, "releases", "download", tag, name] = seg.as_slice() else { return false };
    format!("{owner}/{repo}") == FEED_REPO && !tag.is_empty() && !name.is_empty() && !tag.contains("..") && !name.contains("..")
}

pub fn is_allowed_native_hop(raw: &str, allow_local: bool) -> bool {
    if is_allowed_native_download(raw, allow_local) {
        return true;
    }
    let Some(u) = parse_url(raw) else { return false };
    plain_https(&u) && matches!(u.host_str(), Some("objects.githubusercontent.com" | "release-assets.githubusercontent.com"))
}

pub fn is_allowed_page(raw: &str, allow_local: bool) -> bool {
    parse_url(raw).is_some_and(|u| (u.scheme() == "https" && u.host_str() == Some("github.com")) || (allow_local && is_local(&u)))
}

fn valid_date(s: &str) -> bool {
    let re = Regex::new(r"^\d{4}-(0[1-9]|1[0-2])-(0[1-9]|[12]\d|3[01])(?:[T ]([01]\d|2[0-3]):[0-5]\d(?::[0-5]\d(?:\.\d+)?)?(?:Z|[+-]\d{2}:?\d{2})?)?$").expect("regex");
    re.is_match(s)
}

pub fn parse_release(json: &Value, allow_local: bool) -> Option<FeedRelease> {
    let r = json.as_object()?;
    if r.get("draft") == Some(&Value::Bool(true)) || r.get("prerelease") == Some(&Value::Bool(true)) {
        return None;
    }
    let tag = r.get("tag_name")?.as_str()?;
    if is_prerelease(tag) {
        return None;
    }
    let version = clean_version(tag)?;
    let url = match r.get("html_url").and_then(Value::as_str) {
        Some(u) if is_allowed_page(u, allow_local) => u.to_string(),
        _ => RELEASES_PAGE.to_string(),
    };
    let mut assets = Vec::new();
    if let Some(list) = r.get("assets").and_then(Value::as_array) {
        for raw in list {
            let Some(a) = raw.as_object() else { continue };
            let (Some(name), Some(dl), Some(size)) = (a.get("name").and_then(Value::as_str), a.get("browser_download_url").and_then(Value::as_str), a.get("size").and_then(Value::as_f64)) else { continue };
            if size.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) || !is_allowed_download(dl, allow_local) {
                continue;
            }
            assets.push(FeedAsset { name: name.to_string(), size, url: dl.to_string(), sha256: parse_digest(a.get("digest")), signature: None });
        }
    }
    let date = r.get("published_at").and_then(Value::as_str).filter(|d| valid_date(d)).map(str::to_string);
    let notes = r.get("body").and_then(Value::as_str).map(|b| js::slice(b, NOTES_MAX)).unwrap_or_default();
    let min_macos = parse_min_macos(&notes);
    let name = match r.get("name").and_then(Value::as_str).map(crate::claude::js_trim) {
        Some(n) if !n.is_empty() => js::slice(n, 200),
        _ => version.clone(),
    };
    Some(FeedRelease { version, name, date, notes, min_macos, url, assets })
}

pub fn fetch_latest(feed: &str, allow_local: bool, timeout: Duration) -> Feed {
    if !is_allowed_feed(feed, allow_local) {
        return Feed::Error("feed");
    }
    let agent = net::agent(Some(timeout), 0);
    let mut current = feed.to_string();
    let mut res = None;
    for _ in 0..MAX_FEED_HOPS {
        let r = match agent.get(&current).header("accept", "application/vnd.github+json").header("x-github-api-version", "2022-11-28").call() {
            Ok(r) => r,
            Err(_) => return Feed::Error("offline"),
        };
        if (300..400).contains(&r.status().as_u16()) {
            let Some(loc) = r.headers().get("location").and_then(|v| v.to_str().ok()) else { return Feed::Error("feed") };
            let Some(next) = parse_url(&current).and_then(|b| b.join(loc).ok()) else { return Feed::Error("feed") };
            if !is_allowed_hop(next.as_str(), allow_local) {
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
        Ok(v) => Feed::Release(parse_release(&v, allow_local).map(Box::new)),
        Err(_) => Feed::Error("feed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn allow_lists() {
        assert!(is_allowed_feed(DEFAULT_FEED, false));
        assert!(!is_allowed_feed("https://evil.example/x", false));
        assert!(!is_allowed_feed("http://127.0.0.1:1/x", false));
        assert!(is_allowed_feed("http://127.0.0.1:1/x", true));
        assert!(is_allowed_download("https://github.com/a/b/releases/download/v1/x.exe", false));
        assert!(is_allowed_download("https://objects.githubusercontent.com/x", false));
        assert!(!is_allowed_download("https://user:pw@github.com/x", false));
        assert!(!is_allowed_download("http://github.com/x", false));
        assert!(is_allowed_page(RELEASES_PAGE, false));
        assert!(!is_allowed_page("https://github.com.evil.example/x", false));
    }

    #[test]
    fn feed_download_allow_list() {
        let ok = |t: &str| is_allowed_feed(&format!("https://github.com/JLSoft-Together/Orrery/releases/download/{t}/latest.json"), false);
        assert!(ok("feed-stable"));
        assert!(ok("feed-preview"));
        assert!(!ok("feed-"));
        assert!(!ok("v5.0.0"));
        assert!(!ok("feedstable"));
        assert!(!ok("feed-a/b"));
        assert!(!is_allowed_feed("https://github.com/Evil/Orrery/releases/download/feed-stable/latest.json", false));
        assert!(!is_allowed_feed("https://github.com/JLSoft-Together/Other/releases/download/feed-stable/latest.json", false));
        assert!(!is_allowed_feed("https://github.com/JLSoft-Together/Orrery/releases/download/feed-stable/Orrery_Setup_5.0.0.exe", false));
        assert!(!is_allowed_feed("https://github.com/JLSoft-Together/Orrery/releases/download/feed-stable/latest.json?x=1", false));
        assert!(!is_allowed_feed("https://github.com/JLSoft-Together/Orrery/releases/download/feed-stable/../v1/latest.json", false));
        assert!(!is_allowed_feed("https://github.com/JLSoft-Together/Orrery/releases/latest", false));
        assert!(!is_allowed_feed("http://github.com/JLSoft-Together/Orrery/releases/download/feed-stable/latest.json", false));
        assert!(!is_allowed_feed("https://user:pw@github.com/JLSoft-Together/Orrery/releases/download/feed-stable/latest.json", false));
        assert!(!is_allowed_feed("https://github.com:8443/JLSoft-Together/Orrery/releases/download/feed-stable/latest.json", false));
        assert!(!is_allowed_feed("https://github.com.evil.example/JLSoft-Together/Orrery/releases/download/feed-stable/latest.json", false));
        assert!(!is_allowed_feed("https://objects.githubusercontent.com/JLSoft-Together/Orrery/releases/download/feed-stable/latest.json", false));
    }

    #[test]
    fn native_download_allow_list_is_narrow() {
        let ok = |u: &str| is_allowed_native_download(u, false);
        assert!(ok("https://github.com/JLSoft-Together/Orrery/releases/download/v5.0.1/Orrery_Setup_5.0.1.exe"));
        assert!(!ok("https://github.com/Evil/Orrery/releases/download/v5.0.1/a.exe"));
        assert!(!ok("https://github.com/JLSoft-Together/Orrery/raw/main/a.exe"));
        assert!(!ok("https://github.com/JLSoft-Together/Orrery/releases/download/v5.0.1/a/b.exe"));
        assert!(!ok("https://github.com/JLSoft-Together/Orrery/releases/download/v5.0.1/a.exe?x=1"));
        assert!(!ok("https://objects.githubusercontent.com/x"));
        assert!(!ok("https://github.com:444/JLSoft-Together/Orrery/releases/download/v5.0.1/a.exe"));
        assert!(!ok("http://github.com/JLSoft-Together/Orrery/releases/download/v5.0.1/a.exe"));
        assert!(!ok("https://u:p@github.com/JLSoft-Together/Orrery/releases/download/v5.0.1/a.exe"));
        assert!(!is_allowed_native_download("http://127.0.0.1:1/a.exe", false));
        assert!(is_allowed_native_download("http://127.0.0.1:1/a.exe", true));
        assert!(is_allowed_native_hop("https://objects.githubusercontent.com/x?sig=1", false));
        assert!(is_allowed_native_hop("https://release-assets.githubusercontent.com/x?sig=1", false));
        assert!(!is_allowed_native_hop("https://evil.githubusercontent.com/x", false));
        assert!(!is_allowed_native_hop("https://github.com/evil/x", false));
        assert!(is_allowed_download("https://evil.githubusercontent.com/x", false));
    }

    #[test]
    fn feed_redirects_stay_on_github() {
        assert!(is_allowed_hop("https://github.com/JLSoft-Together/Orrery/releases/download/feed-stable/latest.json", false));
        assert!(is_allowed_hop("https://objects.githubusercontent.com/x", false));
        assert!(is_allowed_hop("https://api.github.com/repos/a/b/releases/latest", false));
        assert!(!is_allowed_hop("https://evil.example/latest.json", false));
        assert!(!is_allowed_hop("https://github.com.evil.example/x", false));
        assert!(!is_allowed_hop("http://github.com/x", false));
        assert!(!is_allowed_hop("https://user:pw@github.com/x", false));
        assert!(!is_allowed_hop("http://127.0.0.1:1/x", false));
        assert!(is_allowed_hop("http://127.0.0.1:1/x", true));
    }

    #[test]
    fn min_macos_line() {
        assert_eq!(parse_min_macos("<!-- min-macos: 15 -->\nnotes"), Some(15));
        assert_eq!(parse_min_macos("\n  <!--min-macos:15.0-->"), Some(15));
        assert_eq!(parse_min_macos("<!-- min-macos: 14.6.1 -->"), Some(14));
        assert_eq!(parse_min_macos("notes\n<!-- min-macos: 15 -->"), None);
        assert_eq!(parse_min_macos("<!-- min-macos: x -->"), None);
        assert_eq!(parse_min_macos("<!-- min-macos: -->"), None);
        assert_eq!(parse_min_macos(""), None);
        let v = json!({"tag_name": "v5.0.0", "body": "<!-- min-macos: 15 -->\nhi"});
        assert_eq!(parse_release(&v, false).unwrap().min_macos, Some(15));
        assert_eq!(parse_release(&json!({"tag_name": "v5.0.0", "body": "hi"}), false).unwrap().min_macos, None);
    }

    #[test]
    fn prerelease_never_reaches_the_main_channel() {
        assert!(parse_release(&json!({"tag_name": "v5.0.0-preview.3"}), false).is_none());
        assert!(parse_release(&json!({"tag_name": "v5.0.0", "prerelease": true}), false).is_none());
        assert!(parse_release(&json!({"tag_name": "feed-stable"}), false).is_none());
        assert!(parse_release(&json!({"tag_name": "v5.0.0+build"}), false).is_some());
    }

    #[test]
    fn parses_releases() {
        let digest = format!("sha256:{}", "A".repeat(64));
        let v = json!({"tag_name": "v2.5.0", "html_url": "https://github.com/x/y/releases/tag/v2.5.0", "name": "  Big  ", "body": "notes", "published_at": "2026-01-02T03:04:05Z",
            "assets": [{"name": "Orrery-Setup-2.5.0.exe", "size": 10, "browser_download_url": "https://github.com/x/y/releases/download/v2.5.0/a.exe", "digest": digest},
                {"name": "bad", "size": 0, "browser_download_url": "https://github.com/x"}, {"name": "evil", "size": 5, "browser_download_url": "https://evil.example/x"}]});
        let r = parse_release(&v, false).unwrap();
        assert_eq!((r.version.as_str(), r.name.as_str(), r.assets.len()), ("2.5.0", "Big", 1));
        assert_eq!(r.assets[0].sha256.as_deref(), Some("a".repeat(64).as_str()));
        assert_eq!(r.date.as_deref(), Some("2026-01-02T03:04:05Z"));
        assert!(parse_release(&json!({"tag_name": "v1.0.0", "draft": true}), false).is_none());
        assert!(parse_release(&json!({"tag_name": "nope"}), false).is_none());
        assert_eq!(parse_release(&json!({"tag_name": "v1.0.0", "html_url": "https://evil.example"}), false).unwrap().url, RELEASES_PAGE);
        assert_eq!(parse_digest(Some(&json!("sha256:xyz"))), None);
    }
}
