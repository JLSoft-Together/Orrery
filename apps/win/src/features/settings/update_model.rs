use serde_json::Value;

const PAGE_ONLY: [&str; 6] = ["no-asset", "no-digest", "no-key", "min-os", "channel", "asset-name"];

#[derive(Clone, Debug, PartialEq)]
pub struct UpdateSnapshot {
    pub current: String,
    pub kind: String,
    pub can_download: bool,
    pub phase: String,
    pub version: Option<String>,
    pub notes: String,
    pub asset_name: Option<String>,
    pub asset_size: u64,
    pub received: u64,
    pub total: u64,
    pub bps: u64,
    pub error: Option<String>,
    pub auto_check: bool,
    pub checked_at: Option<f64>,
}

fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn size(v: Option<&Value>, key: &str) -> u64 {
    v.and_then(|n| n.get(key)).and_then(Value::as_f64).map_or(0, |f| f.max(0.0) as u64)
}

pub fn error_key(code: &str) -> &'static str {
    match code {
        "offline" => "upd.error.offline",
        "feed" => "upd.error.feed",
        "no-asset" => "upd.error.no-asset",
        "no-digest" => "upd.error.no-digest",
        "digest" => "upd.error.digest",
        "signature" => "upd.error.signature",
        "asset-name" => "upd.error.asset-name",
        "no-key" => "upd.error.no-key",
        "min-os" => "upd.error.min-os",
        "channel" => "upd.error.channel",
        "not-newer" => "upd.error.not-newer",
        "download" => "upd.error.download",
        "disk" => "upd.error.disk",
        "install" => "upd.error.install",
        "incomplete" => "upd.error.incomplete",
        "denied" => "upd.error.denied",
        _ => "upd.error.unknown",
    }
}

pub fn megabytes(bytes: u64) -> String {
    let mb = bytes as f64 / 1_048_576.0;
    if bytes >= 104_857_600 { format!("{mb:.0}") } else { format!("{mb:.1}") }
}

impl UpdateSnapshot {
    pub fn from_value(v: &Value) -> UpdateSnapshot {
        let release = v.get("release").filter(|r| !r.is_null());
        let asset = release.and_then(|r| r.get("asset")).filter(|a| !a.is_null());
        let progress = v.get("progress").filter(|p| !p.is_null());
        UpdateSnapshot {
            current: text(v, "current").unwrap_or_else(|| "-".to_owned()),
            kind: text(v, "kind").unwrap_or_else(|| "win".to_owned()),
            can_download: v.get("canDownload").and_then(Value::as_bool).unwrap_or(true),
            phase: text(v, "phase").unwrap_or_else(|| "idle".to_owned()),
            version: release.and_then(|r| text(r, "version")),
            notes: release.and_then(|r| text(r, "notes")).unwrap_or_default(),
            asset_name: asset.and_then(|a| text(a, "name")),
            asset_size: size(asset, "size"),
            received: size(progress, "received"),
            total: size(progress, "total"),
            bps: size(progress, "bps"),
            error: text(v, "error"),
            auto_check: v.get("autoCheck").and_then(Value::as_bool).unwrap_or(true),
            checked_at: v.get("checkedAt").and_then(Value::as_f64),
        }
    }

    pub fn has_release(&self) -> bool {
        self.version.is_some() && matches!(self.phase.as_str(), "available" | "downloading" | "ready" | "installing")
    }

    pub fn downloading(&self) -> bool {
        self.phase == "downloading"
    }

    pub fn checking(&self) -> bool {
        self.phase == "checking"
    }

    pub fn installing(&self) -> bool {
        self.phase == "installing"
    }

    pub fn ready(&self) -> bool {
        self.phase == "ready"
    }

    pub fn busy(&self) -> bool {
        matches!(self.phase.as_str(), "checking" | "downloading" | "installing")
    }

    pub fn fraction(&self) -> Option<f32> {
        (self.total > 0).then(|| (self.received as f32 / self.total as f32).clamp(0.0, 1.0))
    }

    pub fn percent(&self) -> Option<u32> {
        self.fraction().map(|f| (f * 100.0).floor() as u32)
    }

    pub fn page_only(&self) -> bool {
        !self.can_download || self.asset_name.is_none() || self.error.as_deref().is_some_and(|e| PAGE_ONLY.contains(&e))
    }

    pub fn show_file(&self) -> bool {
        matches!(self.error.as_deref(), Some("install" | "incomplete"))
    }

    pub fn error_key(&self) -> Option<&'static str> {
        self.error.as_deref().map(error_key)
    }

    pub fn dev_build(&self) -> bool {
        matches!(self.kind.as_str(), "dev" | "unsupported")
    }

    pub fn checked_label(&self) -> Option<String> {
        let ms = self.checked_at?;
        let ts = jiff::Timestamp::from_millisecond(ms as i64).ok()?;
        Some(ts.to_zoned(jiff::tz::TimeZone::system()).strftime("%Y-%m-%d %H:%M").to_string())
    }

    pub fn can_install(&self) -> bool {
        self.ready() && !self.page_only()
    }

    pub fn total_or_asset(&self) -> u64 {
        if self.total > 0 { self.total } else { self.asset_size }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn snap(v: Value) -> UpdateSnapshot {
        UpdateSnapshot::from_value(&v)
    }

    fn release(phase: &str) -> Value {
        json!({"current": "5.0.0", "phase": phase, "release": {"version": "5.0.1", "notes": "n", "asset": {"name": "Orrery_Setup_5.0.1.exe", "size": 2_097_152}}})
    }

    #[test]
    fn empty_value_gets_safe_defaults() {
        let s = snap(Value::Null);
        assert_eq!((s.current.as_str(), s.phase.as_str(), s.can_download, s.auto_check), ("-", "idle", true, true));
        assert!(!s.has_release() && !s.busy() && s.error_key().is_none() && s.checked_at.is_none());
    }

    #[test]
    fn size_zero_has_no_percent() {
        let mut v = release("downloading");
        v["progress"] = json!({"received": 500, "total": 0, "bps": 100});
        let s = snap(v);
        assert_eq!((s.fraction(), s.percent()), (None, None));
        assert_eq!(s.total_or_asset(), 2_097_152);
    }

    #[test]
    fn known_size_gives_floor_percent_and_clamps() {
        let mut v = release("downloading");
        v["progress"] = json!({"received": 999, "total": 1000, "bps": 1});
        assert_eq!(snap(v.clone()).percent(), Some(99));
        v["progress"] = json!({"received": 5000, "total": 1000, "bps": 1});
        assert_eq!(snap(v).percent(), Some(100));
    }

    #[test]
    fn phases_map_to_flags() {
        assert!(snap(release("available")).has_release());
        assert!(snap(release("downloading")).downloading() && snap(release("downloading")).busy());
        assert!(snap(release("checking")).checking() && !snap(release("checking")).has_release());
        assert!(snap(release("installing")).installing());
        assert!(!snap(release("none")).has_release());
        assert!(!snap(json!({"phase": "available"})).has_release());
    }

    #[test]
    fn install_needs_ready_and_a_downloadable_asset() {
        assert!(snap(release("ready")).can_install());
        assert!(!snap(release("available")).can_install());
        let mut v = release("ready");
        v["canDownload"] = json!(false);
        assert!(!snap(v).can_install());
        let mut v = release("ready");
        v["release"]["asset"] = Value::Null;
        assert!(snap(v).page_only());
        for code in PAGE_ONLY {
            let mut v = release("error");
            v["error"] = json!(code);
            assert!(snap(v).page_only(), "{code}");
        }
        let mut v = release("error");
        v["error"] = json!("digest");
        assert!(!snap(v).page_only());
    }

    #[test]
    fn every_error_code_has_a_key_and_unknown_falls_back() {
        for code in [
            "offline",
            "feed",
            "no-asset",
            "no-digest",
            "digest",
            "signature",
            "asset-name",
            "no-key",
            "min-os",
            "channel",
            "not-newer",
            "download",
            "disk",
            "install",
            "incomplete",
            "denied",
        ] {
            assert_eq!(error_key(code), format!("upd.error.{code}"));
        }
        assert_eq!(error_key("weird"), "upd.error.unknown");
        assert_eq!(error_key("mac-readonly"), "upd.error.unknown");
    }

    #[test]
    fn show_file_only_for_install_failures() {
        for (code, on) in [("install", true), ("incomplete", true), ("digest", false)] {
            let mut v = release("error");
            v["error"] = json!(code);
            assert_eq!(snap(v).show_file(), on);
        }
    }

    #[test]
    fn checked_label_is_none_without_time_and_has_a_clock_with_it() {
        assert_eq!(snap(json!({})).checked_label(), None);
        let label = snap(json!({"checkedAt": 1_765_800_000_000u64})).checked_label().unwrap();
        assert_eq!(label.len(), 16);
        assert_eq!(&label[4..5], "-");
        assert_eq!(&label[13..14], ":");
    }

    #[test]
    fn dev_and_unsupported_builds_are_flagged() {
        assert!(snap(json!({"kind": "dev"})).dev_build() && snap(json!({"kind": "unsupported"})).dev_build());
        assert!(!snap(json!({"kind": "win"})).dev_build() && !snap(json!({})).dev_build());
    }

    #[test]
    fn megabytes_switch_precision_at_100_mib() {
        assert_eq!(megabytes(1_572_864), "1.5");
        assert_eq!(megabytes(104_857_600), "100");
        assert_eq!(megabytes(0), "0.0");
    }
}
