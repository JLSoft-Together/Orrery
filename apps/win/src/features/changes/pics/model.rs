use crate::ui::kit::{DIFF_BLOCK, DIFF_THRESHOLD, DiffReport, diff_blocks};
use crate::vm::channels::{Channels, Reply};
use crate::vm::devtools::base64_bytes;
use crate::vm::file_view::{IMAGE_EXT, ext_of};
use crate::vm::git::{GitChangeKind, GitFileChange};
use crate::vm::image_load::{IMAGE_MAX_BYTES, ImageInfo, ImageIssue, decode_image, read_image};
use gpui::RenderImage;
use serde_json::{Value, json};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

pub fn is_compared(path: &str) -> bool {
    let ext = ext_of(path);
    ext != "svg" && IMAGE_EXT.contains(&ext.as_str())
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Target {
    pub root: String,
    pub path: String,
    pub old_path: String,
    pub deleted: bool,
}

impl Target {
    pub fn of(root: &str, f: &GitFileChange) -> Target {
        Target { root: root.to_owned(), path: f.path.clone(), old_path: f.old_path.clone().unwrap_or_else(|| f.path.clone()), deleted: f.kind == GitChangeKind::Deleted }
    }
}

#[derive(Clone)]
pub enum Side {
    Absent,
    Shown(Arc<RenderImage>, ImageInfo),
    Failed(&'static str),
}

pub struct Pair {
    pub old: Side,
    pub new: Side,
    pub diff: Option<DiffReport>,
    pub stamp: u64,
}

fn issue_key(e: &ImageIssue) -> &'static str {
    match e {
        ImageIssue::TooBig(_) | ImageIssue::Pixels(..) => "filehist.image.err.tooLarge",
        ImageIssue::Unsupported(_) => "filehist.image.err.unsupported",
        ImageIssue::Unreadable => "filehist.image.err.failed",
    }
}

enum Raw {
    Absent,
    Failed(&'static str),
    Url(String),
    Bytes(Vec<u8>),
}

impl Raw {
    fn mark(&self, h: &mut DefaultHasher) {
        std::mem::discriminant(self).hash(h);
        match self {
            Raw::Absent => {}
            Raw::Failed(k) => k.hash(h),
            Raw::Url(u) => u.hash(h),
            Raw::Bytes(b) => b.hash(h),
        }
    }
}

fn is_lfs_pointer(bytes: &[u8]) -> bool {
    bytes.len() < 1024 && bytes.starts_with(b"version https://git-lfs.github.com/spec/")
}

fn data_bytes(url: &str) -> Result<Vec<u8>, ImageIssue> {
    let data = url.split_once(";base64,").map(|(_, d)| d).ok_or(ImageIssue::Unreadable)?;
    if data.len() as u64 > IMAGE_MAX_BYTES * 4 / 3 + 4 {
        return Err(ImageIssue::TooBig(data.len() as u64 / 4 * 3));
    }
    base64_bytes(data).ok_or(ImageIssue::Unreadable)
}

fn picture(path: &str, bytes: Result<Vec<u8>, ImageIssue>) -> Side {
    let bytes = match bytes {
        Ok(b) if is_lfs_pointer(&b) => return Side::Failed("filehist.image.err.lfs"),
        other => other,
    };
    match bytes.and_then(|b| decode_image(path, &b)) {
        Ok(p) => Side::Shown(p.image, p.info),
        Err(e) => Side::Failed(issue_key(&e)),
    }
}

fn decode(path: &str, raw: Raw) -> Side {
    match raw {
        Raw::Absent => Side::Absent,
        Raw::Failed(k) => Side::Failed(k),
        Raw::Url(u) => picture(path, data_bytes(&u)),
        Raw::Bytes(b) => picture(path, Ok(b)),
    }
}

fn old_raw(reply: Reply) -> Raw {
    let Ok(v) = reply else { return Raw::Failed("filehist.image.err.failed") };
    if v.get("ok").and_then(Value::as_bool) == Some(true) {
        return Raw::Url(v.get("dataUrl").and_then(Value::as_str).unwrap_or_default().to_owned());
    }
    match v.get("error").and_then(Value::as_str) {
        Some("missing") => Raw::Absent,
        Some("too-large") => Raw::Failed("filehist.image.err.tooLarge"),
        Some("unsupported") => Raw::Failed("filehist.image.err.unsupported"),
        Some("denied") => Raw::Failed("filehist.image.err.denied"),
        _ => Raw::Failed("filehist.image.err.failed"),
    }
}

fn new_raw(reply: Reply) -> Raw {
    let Ok(v) = reply else { return Raw::Failed("filehist.image.err.failed") };
    match v.get("kind").and_then(Value::as_str) {
        Some("image") => match read_image(v.get("path").and_then(Value::as_str).unwrap_or_default()) {
            Ok(b) => Raw::Bytes(b),
            Err(e) => Raw::Failed(issue_key(&e)),
        },
        Some("missing") => Raw::Absent,
        Some("denied") => Raw::Failed("filehist.image.err.denied"),
        _ => Raw::Failed("filehist.image.err.failed"),
    }
}

fn report(old: &Side, new: &Side) -> Option<DiffReport> {
    let (Side::Shown(a, ai), Side::Shown(b, bi)) = (old, new) else { return None };
    if (ai.width, ai.height) != (bi.width, bi.height) {
        return None;
    }
    Some(diff_blocks(a.as_bytes(0)?, b.as_bytes(0)?, ai.width, ai.height, DIFF_BLOCK, DIFF_THRESHOLD))
}

pub fn load_pair(hub: &dyn Channels, t: &Target, known: Option<u64>) -> Option<Pair> {
    let old = old_raw(hub.call("ccm:git-show-image", &[json!({"root": t.root, "path": t.old_path})]));
    let new = if t.deleted {
        Raw::Absent
    } else {
        let full = format!("{}/{}", t.root.trim_end_matches(['/', '\\']), t.path);
        new_raw(hub.call("ccm:read-file", &[json!(full)]))
    };
    let mut h = DefaultHasher::new();
    old.mark(&mut h);
    new.mark(&mut h);
    let stamp = h.finish();
    if known == Some(stamp) {
        return None;
    }
    let (old, new) = (decode(&t.old_path, old), decode(&t.path, new));
    let diff = report(&old, &new);
    Some(Pair { old, new, diff, stamp })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::channels::FakeChannels;
    use crate::vm::devtools::base64_encode;

    fn target(deleted: bool) -> Target {
        Target { root: "/r/".into(), path: "a.png".into(), old_path: "a.png".into(), deleted }
    }

    fn kind(s: &Side) -> &str {
        match s {
            Side::Absent => "absent",
            Side::Shown(..) => "shown",
            Side::Failed(k) => k,
        }
    }

    #[test]
    fn svg_stays_a_text_diff() {
        assert!(is_compared("x/A.PNG") && is_compared("a.webp"));
        assert!(!is_compared("a.svg") && !is_compared("a.rs"));
    }

    #[test]
    fn a_rename_reads_head_under_the_old_name() {
        let mut f = GitFileChange::new("new.png", GitChangeKind::Renamed, true);
        f.old_path = Some("old.png".into());
        let t = Target::of("/r", &f);
        assert_eq!((t.old_path.as_str(), t.path.as_str(), t.deleted), ("old.png", "new.png", false));
    }

    #[test]
    fn missing_sides_and_errors_are_states() {
        let hub = FakeChannels::default().with("ccm:git-show-image", json!({"ok": false, "error": "missing"})).with("ccm:read-file", json!({"kind": "denied"}));
        let p = load_pair(&hub, &target(false), None).expect("pair");
        assert_eq!((kind(&p.old), kind(&p.new), p.diff), ("absent", "filehist.image.err.denied", None));
        let hub = FakeChannels::default().with("ccm:git-show-image", json!({"ok": false, "error": "too-large"}));
        let p = load_pair(&hub, &target(true), None).expect("pair");
        assert_eq!((kind(&p.old), kind(&p.new)), ("filehist.image.err.tooLarge", "absent"));
        assert_eq!(hub.called("ccm:read-file"), 0);
    }

    #[test]
    fn broken_data_url_and_offline_fail_cleanly() {
        let url = format!("data:image/png;base64,{}", base64_encode("not a png", false));
        let hub = FakeChannels::default().with("ccm:git-show-image", json!({"ok": true, "dataUrl": url}));
        let p = load_pair(&hub, &target(false), None).expect("pair");
        assert_eq!((kind(&p.old), kind(&p.new)), ("filehist.image.err.unsupported", "filehist.image.err.failed"));
        assert_ne!(p.stamp, load_pair(&hub, &target(true), None).expect("pair").stamp);
        assert!(load_pair(&hub, &target(false), Some(p.stamp)).is_none(), "same bytes are not decoded again");
    }

    #[test]
    fn an_lfs_pointer_is_not_called_a_broken_image() {
        let pointer = "version https://git-lfs.github.com/spec/v1\noid sha256:00\nsize 12\n";
        let url = format!("data:image/png;base64,{}", base64_encode(pointer, false));
        let hub = FakeChannels::default().with("ccm:git-show-image", json!({"ok": true, "dataUrl": url}));
        let p = load_pair(&hub, &target(true), None).expect("pair");
        assert_eq!(kind(&p.old), "filehist.image.err.lfs");
    }
}
