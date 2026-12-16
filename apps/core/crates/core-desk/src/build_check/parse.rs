use serde_json::{json, Value};

pub const TEST_AD_PREFIX: &str = "ca-app-pub-3940256099942544";
const ID_TAIL_MAX: usize = 14;
const FOUND_MAX: usize = 5;

fn utf16(s: &str) -> Vec<u8> {
    s.encode_utf16().flat_map(|u| u.to_le_bytes()).collect()
}

fn find_all(hay: &[u8], needle: &[u8]) -> Vec<usize> {
    let mut at = Vec::new();
    if needle.is_empty() || hay.len() < needle.len() {
        return at;
    }
    let first = needle[0];
    let last = hay.len() - needle.len();
    let mut i = 0;
    while i <= last {
        match hay[i..=last].iter().position(|b| *b == first) {
            None => break,
            Some(p) => {
                let s = i + p;
                if &hay[s..s + needle.len()] == needle {
                    at.push(s);
                    i = s + needle.len();
                } else {
                    i = s + 1;
                }
            }
        }
    }
    at
}

fn tail_ok(c: char) -> bool {
    c.is_ascii_digit() || c == '~' || c == '/'
}

fn complete(prefix_end: &str) -> String {
    let tail: String = prefix_end.chars().take_while(|c| tail_ok(*c)).take(ID_TAIL_MAX).collect();
    format!("{TEST_AD_PREFIX}{tail}")
}

pub fn find_test_ads(hay: &[u8]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |id: String| {
        if out.len() < FOUND_MAX && !out.contains(&id) {
            out.push(id);
        }
    };
    for s in find_all(hay, TEST_AD_PREFIX.as_bytes()) {
        let rest = &hay[s + TEST_AD_PREFIX.len()..];
        let take = rest.len().min(ID_TAIL_MAX * 2);
        push(complete(&String::from_utf8_lossy(&rest[..take])));
    }
    let wide = utf16(TEST_AD_PREFIX);
    for s in find_all(hay, &wide) {
        let rest = &hay[s + wide.len()..];
        let units: Vec<u16> = rest.as_chunks::<2>().0.iter().take(ID_TAIL_MAX * 2).map(|c| u16::from_le_bytes(*c)).collect();
        push(complete(&String::from_utf16_lossy(&units)));
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Ok,
    Unknown,
    Warn,
    Fail,
}

impl Status {
    pub fn id(self) -> &'static str {
        match self {
            Status::Ok => "ok",
            Status::Unknown => "unknown",
            Status::Warn => "warn",
            Status::Fail => "fail",
        }
    }

    pub fn from_id(s: &str) -> Status {
        match s {
            "ok" => Status::Ok,
            "warn" => Status::Warn,
            "fail" => Status::Fail,
            _ => Status::Unknown,
        }
    }

    pub fn rank(self) -> u8 {
        self as u8
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CertFact {
    Unreadable(&'static str),
    Unsigned,
    Signed { sha256: String, debug_key: bool, remembered: Option<String> },
}

pub struct Facts {
    pub manifest: bool,
    pub debuggable: bool,
    pub test_ads: Option<Vec<String>>,
    pub cert: CertFact,
}

fn short(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    if c.len() <= 17 {
        return s.to_string();
    }
    format!("{}...{}", c[..11].iter().collect::<String>(), c[c.len() - 5..].iter().collect::<String>())
}

fn row(id: &str, source: &str, status: Status, reason: &str, params: Vec<(&str, Value)>) -> Value {
    let mut p = serde_json::Map::new();
    for (k, v) in params {
        p.insert(k.into(), v);
    }
    json!({"id": id, "source": source, "status": status.id(), "reason": reason, "params": p})
}

pub fn evaluate(f: &Facts) -> Vec<Value> {
    let mut rows = Vec::new();
    rows.push(if f.manifest { row("manifest", "manifest", Status::Ok, "read", vec![]) } else { row("manifest", "manifest", Status::Unknown, "unreadable", vec![]) });
    if f.manifest {
        rows.push(if f.debuggable { row("debuggable", "manifest", Status::Warn, "debuggable", vec![]) } else { row("debuggable", "manifest", Status::Ok, "off", vec![]) });
    }
    rows.push(match &f.test_ads {
        None => row("testAds", "strings", Status::Unknown, "notScanned", vec![]),
        Some(l) if l.is_empty() => row("testAds", "strings", Status::Ok, "none", vec![]),
        Some(l) => row("testAds", "strings", if f.debuggable { Status::Warn } else { Status::Fail }, if f.debuggable { "foundDebug" } else { "found" }, vec![("ids", json!(l)), ("n", json!(l.len()))]),
    });
    rows.push(match &f.cert {
        CertFact::Unreadable(code) => row("cert", "signature", Status::Unknown, code, vec![]),
        CertFact::Unsigned => row("cert", "signature", if f.debuggable { Status::Warn } else { Status::Fail }, "unsigned", vec![]),
        CertFact::Signed { sha256, debug_key, .. } if *debug_key => row("cert", "signature", if f.debuggable { Status::Warn } else { Status::Fail }, "debugKey", vec![("sha", json!(short(sha256)))]),
        CertFact::Signed { sha256, remembered: None, .. } => row("cert", "signature", Status::Ok, "first", vec![("sha", json!(short(sha256)))]),
        CertFact::Signed { sha256, remembered: Some(r), .. } if r == sha256 => row("cert", "signature", Status::Ok, "match", vec![("sha", json!(short(sha256)))]),
        CertFact::Signed { sha256, remembered: Some(r), .. } => row("cert", "signature", Status::Fail, "mismatch", vec![("sha", json!(short(sha256))), ("prev", json!(short(r)))]),
    });
    rows
}

pub fn overall(rows: &[Value]) -> Status {
    let mut worst = Status::Ok;
    for r in rows {
        let s = Status::from_id(r["status"].as_str().unwrap_or(""));
        if s.rank() > worst.rank() {
            worst = s;
        }
    }
    worst
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "ca-app-pub-3940256099942544~3347511713";

    #[test]
    fn finds_utf8_and_utf16_ids() {
        let mut hay = b"xx".to_vec();
        hay.extend_from_slice(ID.as_bytes());
        hay.extend_from_slice(b"\0\0yy");
        hay.extend(utf16("ca-app-pub-3940256099942544/1033173712"));
        hay.extend_from_slice(&[0, 0, 0x41, 0]);
        let found = find_test_ads(&hay);
        assert_eq!(found, vec![ID.to_string(), "ca-app-pub-3940256099942544/1033173712".to_string()]);
        assert!(find_test_ads(b"ca-app-pub-1234567890123456~1").is_empty());
        assert!(find_test_ads(b"").is_empty());
    }

    #[test]
    fn dedupes_and_caps() {
        let mut hay = Vec::new();
        for i in 0..9 {
            hay.extend_from_slice(format!("ca-app-pub-3940256099942544/{i}000 ").as_bytes());
            hay.extend_from_slice(format!("ca-app-pub-3940256099942544/{i}000 ").as_bytes());
        }
        assert_eq!(find_test_ads(&hay).len(), FOUND_MAX);
    }

    fn facts(debuggable: bool, ads: Option<Vec<String>>, cert: CertFact) -> Facts {
        Facts { manifest: true, debuggable, test_ads: ads, cert }
    }

    fn status_of(rows: &[Value], id: &str) -> String {
        rows.iter().find(|r| r["id"] == id).map(|r| r["status"].as_str().unwrap().to_string()).unwrap()
    }

    #[test]
    fn release_with_test_ads_fails() {
        let signed = CertFact::Signed { sha256: "AA".into(), debug_key: false, remembered: Some("AA".into()) };
        let rows = evaluate(&facts(false, Some(vec![ID.into()]), signed));
        assert_eq!(status_of(&rows, "testAds"), "fail");
        assert_eq!(status_of(&rows, "cert"), "ok");
        assert_eq!(overall(&rows), Status::Fail);
    }

    #[test]
    fn debug_build_only_warns() {
        let signed = CertFact::Signed { sha256: "AA".into(), debug_key: true, remembered: None };
        let rows = evaluate(&facts(true, Some(vec![ID.into()]), signed));
        assert_eq!(status_of(&rows, "testAds"), "warn");
        assert_eq!(status_of(&rows, "cert"), "warn");
        assert_eq!(overall(&rows), Status::Warn);
    }

    #[test]
    fn cert_cases() {
        let sig = |r: Option<&str>| CertFact::Signed { sha256: "AA:BB".into(), debug_key: false, remembered: r.map(String::from) };
        assert_eq!(status_of(&evaluate(&facts(false, Some(vec![]), sig(None))), "cert"), "ok");
        assert_eq!(status_of(&evaluate(&facts(false, Some(vec![]), sig(Some("CC")))), "cert"), "fail");
        assert_eq!(status_of(&evaluate(&facts(false, Some(vec![]), CertFact::Unreadable("no-jdk"))), "cert"), "unknown");
        assert_eq!(status_of(&evaluate(&facts(false, Some(vec![]), CertFact::Unsigned)), "cert"), "fail");
    }

    #[test]
    fn unknown_does_not_mask_ok_and_unscanned_is_unknown() {
        let rows = evaluate(&facts(false, None, CertFact::Unreadable("no-apksigner")));
        assert_eq!(status_of(&rows, "testAds"), "unknown");
        assert_eq!(overall(&rows), Status::Unknown);
        let none = Facts { manifest: false, debuggable: false, test_ads: Some(vec![]), cert: CertFact::Unreadable("failed") };
        assert_eq!(status_of(&evaluate(&none), "manifest"), "unknown");
    }
}
