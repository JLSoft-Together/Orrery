use serde::{Deserialize, Serialize};

use crate::js::js_trim;

#[derive(Debug, Clone, PartialEq)]
pub struct LibVersion {
    pub nums: Vec<f64>,
    pub qual: String,
    pub pre: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BumpKind {
    Major,
    Minor,
    Patch,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VulnSeverity {
    Critical,
    High,
    Moderate,
    Low,
    Unknown,
}

impl VulnSeverity {
    pub fn as_str(self) -> &'static str {
        match self {
            VulnSeverity::Critical => "critical",
            VulnSeverity::High => "high",
            VulnSeverity::Moderate => "moderate",
            VulnSeverity::Low => "low",
            VulnSeverity::Unknown => "unknown",
        }
    }
}

pub fn vuln_rank(s: VulnSeverity) -> i32 {
    match s {
        VulnSeverity::Unknown => 0,
        VulnSeverity::Low => 1,
        VulnSeverity::Moderate => 2,
        VulnSeverity::High => 3,
        VulnSeverity::Critical => 4,
    }
}

pub fn worst_severity(list: impl IntoIterator<Item = VulnSeverity>) -> Option<VulnSeverity> {
    let mut worst: Option<VulnSeverity> = None;
    for s in list {
        if worst.is_none_or(|w| vuln_rank(s) > vuln_rank(w)) {
            worst = Some(s);
        }
    }
    worst
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

pub fn is_lib_name(eco: &str, name: &str) -> bool {
    if utf16_len(name) > 214 {
        return false;
    }
    match eco {
        "maven" => {
            let parts: Vec<&str> = name.split(':').collect();
            parts.len() == 2 && parts.iter().all(|p| re!(r"^[A-Za-z0-9_][A-Za-z0-9_.-]{0,199}$", "").is_match(p) && !p.contains(".."))
        }
        "pub" => re!(r"^[a-z][a-z0-9_]{0,63}$", "").is_match(name),
        "npm" => {
            let Some(m) = re!(r"^(?:@([^/]+)/)?([^/]+)$", "").exec(name) else { return false };
            let part = |s: &str| re!(r"^[a-z0-9][a-z0-9._~-]*$", "").is_match(s);
            let scope_ok = m.get(1).and_then(|s| s.as_deref()).is_none_or(part);
            scope_ok && m.get(2).and_then(|s| s.as_deref()).is_some_and(part)
        }
        _ => false,
    }
}

pub fn is_lib_version(v: &str) -> bool {
    re!(r"^[0-9A-Za-z][0-9A-Za-z.+_-]{0,63}$", "").is_match(v)
}

pub fn parse_lib_version(v: &str) -> Option<LibVersion> {
    let m = re!(r"^v?(\d+(?:\.\d+)*)(?:[-.+_]?(.*))?$", "i").exec(js_trim(v))?;
    let lower = m.get(2).and_then(|s| s.clone()).unwrap_or_default().to_lowercase();
    let qual = match lower.find('+') {
        Some(i) => lower[..i].to_string(),
        None => lower,
    };
    let nums = m.get(1).and_then(|s| s.as_deref()).unwrap_or("").split('.').map(|n| n.parse::<f64>().unwrap_or(f64::NAN)).collect();
    let pre = re!(r"(?:^|[^a-z])(alpha|beta|rc|cr|snapshot|dev|eap|preview|pre|milestone|m\d+|ea|canary|next|nightly|experimental|a\d|b\d)", "").is_match(&qual);
    Some(LibVersion { nums, qual, pre })
}

pub fn is_prerelease_version(v: &str) -> bool {
    parse_lib_version(v).is_some_and(|p| p.pre)
}

fn rank(t: &str) -> f64 {
    match t {
        "dev" | "snapshot" | "nightly" | "canary" | "experimental" => 0.0,
        "eap" | "ea" | "preview" | "pre" | "alpha" | "a" => 1.0,
        "beta" | "b" | "milestone" | "m" | "next" => 2.0,
        "rc" | "cr" => 3.0,
        _ => 5.0,
    }
}

fn tokens(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut digit = false;
    for c in s.chars() {
        let d = c.is_ascii_digit();
        let l = c.is_ascii_lowercase();
        if d || l {
            if !cur.is_empty() && digit != d {
                out.push(std::mem::take(&mut cur));
            }
            digit = d;
            cur.push(c);
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn sign(d: f64) -> i32 {
    if d > 0.0 {
        1
    } else if d < 0.0 {
        -1
    } else {
        0
    }
}

fn compare_qual(a: &str, b: &str) -> i32 {
    let ta = tokens(a);
    let tb = tokens(b);
    for i in 0..ta.len().max(tb.len()) {
        let (x, y) = match (ta.get(i), tb.get(i)) {
            (None, _) => return -1,
            (_, None) => return 1,
            (Some(x), Some(y)) => (x, y),
        };
        let nx = x.as_bytes()[0].is_ascii_digit();
        let ny = y.as_bytes()[0].is_ascii_digit();
        if nx && ny {
            let d = sign(x.parse::<f64>().unwrap_or(0.0) - y.parse::<f64>().unwrap_or(0.0));
            if d != 0 {
                return d;
            }
        } else if !nx && !ny {
            let d = sign(rank(x) - rank(y));
            if d != 0 {
                return d;
            }
            if x != y {
                return if x < y { -1 } else { 1 };
            }
        } else {
            return if nx { 1 } else { -1 };
        }
    }
    0
}

pub fn compare_lib_versions(a: &str, b: &str) -> i32 {
    let (x, y) = match (parse_lib_version(a), parse_lib_version(b)) {
        (Some(x), Some(y)) => (x, y),
        (Some(_), None) => return 1,
        (None, Some(_)) => return -1,
        (None, None) => return 0,
    };
    for i in 0..x.nums.len().max(y.nums.len()) {
        let d = sign(x.nums.get(i).copied().unwrap_or(0.0) - y.nums.get(i).copied().unwrap_or(0.0));
        if d != 0 {
            return d;
        }
    }
    if x.pre != y.pre {
        return if x.pre { -1 } else { 1 };
    }
    compare_qual(&x.qual, &y.qual)
}

pub fn bump_kind(current: &str, latest: &str) -> BumpKind {
    if compare_lib_versions(latest, current) <= 0 {
        return BumpKind::None;
    }
    let (Some(a), Some(b)) = (parse_lib_version(current), parse_lib_version(latest)) else { return BumpKind::Major };
    let at = |v: &LibVersion, i: usize| v.nums.get(i).copied().unwrap_or(0.0);
    if at(&b, 0) != at(&a, 0) {
        BumpKind::Major
    } else if at(&b, 1) != at(&a, 1) {
        BumpKind::Minor
    } else {
        BumpKind::Patch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_and_names() {
        assert!(is_lib_name("maven", "androidx.core:core-ktx"));
        assert!(!is_lib_name("maven", "a:b:c"));
        assert!(is_lib_name("npm", "@vue/shared"));
        assert!(!is_lib_name("npm", "@a/b/c"));
        assert!(!is_lib_name("pub", "Http"));
        assert_eq!(compare_lib_versions("1.10.0-alpha02", "1.10.0-beta01"), -1);
        assert_eq!(compare_lib_versions("1.0", "1.0.0"), 0);
        assert_eq!(compare_lib_versions("1.0.0-rc1", "1.0.0"), -1);
        assert!(is_prerelease_version("2.0.0-M1"));
        assert!(!is_prerelease_version("33.0.0-jre"));
        assert_eq!(bump_kind("1.0.0", "1.0.1"), BumpKind::Patch);
        assert_eq!(bump_kind("1.0.0", "2.0.0"), BumpKind::Major);
        assert_eq!(bump_kind("1.0.0", "1.0.0"), BumpKind::None);
        assert!(is_lib_version("1.2.3-rc1"));
        assert!(!is_lib_version("x y"));
    }
}
