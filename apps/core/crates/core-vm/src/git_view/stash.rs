use crate::derive::local::{civil_from_days, Zone};
use crate::js::js_trim;

pub fn default_stash_name(branch: Option<&str>, now_ms: i64, zone: &dyn Zone) -> String {
    let t = now_ms + i64::from(zone.offset_min(now_ms)) * 60_000;
    let (y, m, d) = civil_from_days(t.div_euclid(86_400_000));
    let sec = t.rem_euclid(86_400_000) / 1000;
    let b = branch.filter(|b| !b.is_empty()).unwrap_or("HEAD");
    format!("{b} {y}-{m:02}-{d:02} {:02}:{:02}", sec / 3600, sec % 3600 / 60)
}

pub fn stash_title(message: &str, index: i64) -> String {
    let t = js_trim(message);
    if t.is_empty() {
        format!("stash@{{{index}}}")
    } else {
        t.to_string()
    }
}

const STASH_ERRORS: [&str; 8] = ["nothing", "no-commit", "conflict", "dirty", "gone", "timeout", "denied", "unavailable"];
const UNDO_ERRORS: [&str; 8] = ["no-commit", "stale", "root-commit", "merge", "pushed", "timeout", "denied", "unavailable"];

pub fn stash_error_key(error: &str) -> String {
    format!("v112stash.error.{}", if STASH_ERRORS.contains(&error) { error } else { "failed" })
}

pub fn undo_error_key(error: &str) -> String {
    format!("v112stash.undoError.{}", if UNDO_ERRORS.contains(&error) { error } else { "failed" })
}

pub fn can_offer_undo(commit: Option<(&str, usize)>, head_hash: Option<&str>, ahead: i64, has_upstream: bool) -> bool {
    let (Some((hash, parents)), Some(head)) = (commit, head_hash) else {
        return false;
    };
    if head.is_empty() || hash != head || parents != 1 {
        return false;
    }
    !has_upstream || ahead > 0
}
