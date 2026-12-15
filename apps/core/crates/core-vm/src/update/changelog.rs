use super::changelog_data::RECENT;
use super::changelog_old::OLDER;

pub const SEEN_KEY: &str = "ccm.whatsNew.seen";
pub const PRIOR_INSTALL_KEYS: [&str; 3] = ["ccm.setupDone", "ccm.tourDone", "ccm.tourWorkspaceDone"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChangeItem {
    pub en: &'static str,
    pub vi: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Release {
    pub version: &'static str,
    pub date: &'static str,
    pub items: &'static [ChangeItem],
}

pub fn changelog() -> Vec<Release> {
    RECENT.iter().chain(OLDER.iter()).copied().collect()
}

fn js_number(seg: &str) -> f64 {
    let t = crate::js::js_trim(seg);
    if t.is_empty() {
        return 0.0;
    }
    if t.bytes().all(|c| c.is_ascii_digit() || matches!(c, b'.' | b'e' | b'E' | b'+' | b'-')) {
        t.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

pub fn compare_semver(a: &str, b: &str) -> f64 {
    let pa: Vec<f64> = a.split('.').map(js_number).collect();
    let pb: Vec<f64> = b.split('.').map(js_number).collect();
    for i in 0..3 {
        let d = pa.get(i).copied().unwrap_or(0.0) - pb.get(i).copied().unwrap_or(0.0);
        if d != 0.0 && !d.is_nan() {
            return d;
        }
    }
    0.0
}

pub fn should_show_whats_new(seen: Option<&str>, current: &str) -> bool {
    !current.is_empty() && seen != Some(current)
}

pub fn is_fresh_install(stored: impl Fn(&str) -> bool) -> bool {
    PRIOR_INSTALL_KEYS.iter().all(|k| !stored(k))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_first_strictly_descending() {
        let list = &changelog();
        assert!(!list.is_empty());
        for w in list.windows(2) {
            assert!(compare_semver(w[0].version, w[1].version) > 0.0);
            assert!(w[0].date >= w[1].date);
        }
        for r in list {
            assert!(!r.items.is_empty() && r.items.len() <= 24);
            for i in r.items {
                assert!(!i.en.trim().is_empty() && !i.vi.trim().is_empty());
                assert!(i.en.encode_utf16().count() <= 100 && i.vi.encode_utf16().count() <= 100);
            }
        }
    }
}
