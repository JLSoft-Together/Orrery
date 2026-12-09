use regex::Regex;
use std::cmp::Ordering;
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Semver {
    pub core: [u32; 3],
    pub pre: Vec<String>,
}

pub fn parse_semver(raw: &str) -> Option<Semver> {
    static R: OnceLock<Regex> = OnceLock::new();
    let re = R.get_or_init(|| Regex::new(r"^v?([0-9]{1,6})\.([0-9]{1,6})(?:\.([0-9]{1,6}))?(?:-([^+]*))?(?:\+.*)?$").expect("regex"));
    let c = re.captures(crate::claude::js_trim(raw))?;
    let n = |i: usize| c.get(i).map_or(0, |m| m.as_str().parse().unwrap_or(0));
    let pre: Vec<String> = match c.get(4) {
        None => Vec::new(),
        Some(m) => m.as_str().split('.').map(str::to_string).collect(),
    };
    if pre.iter().any(String::is_empty) {
        return None;
    }
    Some(Semver { core: [n(1), n(2), n(3)], pre })
}

pub fn parse_version(raw: &str) -> Option<[u32; 3]> {
    parse_semver(raw).map(|v| v.core)
}

pub fn is_prerelease(raw: &str) -> bool {
    parse_semver(raw).is_some_and(|v| !v.pre.is_empty())
}

pub fn clean_version(raw: &str) -> Option<String> {
    parse_version(raw).map(|v| format!("{}.{}.{}", v[0], v[1], v[2]))
}

fn cmp_pre(a: &[String], b: &[String]) -> Ordering {
    match (a.is_empty(), b.is_empty()) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Greater,
        (false, true) => return Ordering::Less,
        _ => {}
    }
    for (x, y) in a.iter().zip(b) {
        let o = match (x.parse::<u64>(), y.parse::<u64>()) {
            (Ok(i), Ok(j)) => i.cmp(&j),
            (Ok(_), Err(_)) => Ordering::Less,
            (Err(_), Ok(_)) => Ordering::Greater,
            (Err(_), Err(_)) => x.cmp(y),
        };
        if o != Ordering::Equal {
            return o;
        }
    }
    a.len().cmp(&b.len())
}

pub fn compare_versions(a: &str, b: &str) -> i32 {
    let (Some(x), Some(y)) = (parse_semver(a), parse_semver(b)) else { return 0 };
    let o = x.core.cmp(&y.core).then_with(|| cmp_pre(&x.pre, &y.pre));
    o as i32
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    parse_version(latest).is_some() && parse_version(current).is_some() && compare_versions(latest, current) > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_like_the_ts_twin() {
        assert!(is_newer("2.10.0", "2.9.0"));
        assert!(!is_newer("2.5.0", "2.5.0"));
        assert!(is_newer("v2.5.0", "2.4.0"));
        assert!(!is_newer("2.5.0-beta.1", "2.5.0"));
        assert_eq!(compare_versions("2.4.10", "2.4.9"), 1);
        assert_eq!(compare_versions("1.0", "1.0.0"), 0);
        assert_eq!(parse_version("2.5.0+abc"), Some([2, 5, 0]));
        assert_eq!(parse_version("latest"), None);
        assert!(!is_newer("garbage", "2.4.0"));
        assert_eq!(clean_version("v3.1").as_deref(), Some("3.1.0"));
    }

    #[test]
    fn prerelease_order() {
        assert_eq!(compare_versions("5.0.0-preview.9", "5.0.0"), -1);
        assert_eq!(compare_versions("5.0.0", "5.0.0-preview.9"), 1);
        assert_eq!(compare_versions("5.0.0-preview.2", "5.0.0-preview.10"), -1);
        assert_eq!(compare_versions("5.0.0-preview.10", "5.0.0-preview.2"), 1);
        assert_eq!(compare_versions("5.0.0-preview.2", "5.0.0-preview.2"), 0);
        assert_eq!(compare_versions("5.0.0-alpha", "5.0.0-alpha.1"), -1);
        assert_eq!(compare_versions("5.0.0-1", "5.0.0-alpha"), -1);
        assert_eq!(compare_versions("5.0.0-rc.1", "5.0.1-preview.1"), -1);
        assert_eq!(compare_versions("5.0.0-preview.1+build7", "5.0.0-preview.1"), 0);
        assert!(is_newer("5.0.0", "5.0.0-preview.9"));
        assert!(!is_newer("5.0.0-preview.9", "5.0.0"));
        assert!(is_newer("5.0.0-preview.10", "5.0.0-preview.2"));
        assert_eq!(parse_semver("v5.0.0-preview.3").unwrap().pre, vec!["preview", "3"]);
        assert!(is_prerelease("5.0.0-preview.3"));
        assert!(!is_prerelease("5.0.0+meta"));
        assert!(!is_prerelease("4.2.0"));
        assert_eq!(parse_semver("5.0.0-"), None);
        assert_eq!(parse_semver("5.0.0-preview."), None);
        assert_eq!(parse_semver("5.0.0-a..b"), None);
        assert_eq!(parse_semver("5.0.0-+x"), None);
        assert!(!is_newer("5.0.0-", "4.0.0"));
        assert_eq!(clean_version("5.0.0-preview.3").as_deref(), Some("5.0.0"));
    }
}
