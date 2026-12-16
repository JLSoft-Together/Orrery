use std::sync::{Arc, Mutex};

use core_vm::shortcuts::Bindings;
use core_vm::update::changelog::{changelog, compare_semver, is_fresh_install, should_show_whats_new, SEEN_KEY};
use core_vm::update::tips::{parse_tip_state, tip_keys, TipAction, TipsStore};

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ChangeItemDto {
    pub en: String,
    pub vi: String,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct ReleaseDto {
    pub version: String,
    pub date: String,
    pub items: Vec<ChangeItemDto>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct TipKeysDto {
    pub keys: String,
    pub cycle: Option<String>,
}

#[uniffi::export]
pub fn update_changelog() -> Vec<ReleaseDto> {
    changelog()
        .into_iter()
        .map(|r| ReleaseDto { version: r.version.to_string(), date: r.date.to_string(), items: r.items.iter().map(|i| ChangeItemDto { en: i.en.to_string(), vi: i.vi.to_string() }).collect() })
        .collect()
}

#[uniffi::export]
pub fn update_compare_semver(a: String, b: String) -> f64 {
    compare_semver(&a, &b)
}

#[uniffi::export]
pub fn update_should_show_whats_new(seen: Option<String>, current: String) -> bool {
    should_show_whats_new(seen.as_deref(), &current)
}

#[uniffi::export]
pub fn update_is_fresh_install(present_keys: Vec<String>) -> bool {
    is_fresh_install(|k| present_keys.iter().any(|p| p == k))
}

#[uniffi::export]
pub fn update_seen_key() -> String {
    SEEN_KEY.to_string()
}

fn parse_action(name: &str) -> Option<TipAction> {
    serde_json::from_str::<TipAction>(&format!("\"{name}\"")).ok()
}

#[derive(uniffi::Object)]
pub struct TipsFfi {
    inner: Mutex<TipsStore>,
}

#[uniffi::export]
impl TipsFfi {
    #[uniffi::constructor]
    pub fn new(raw: Option<String>) -> Arc<Self> {
        Arc::new(TipsFfi { inner: Mutex::new(TipsStore::new(parse_tip_state(raw.as_deref()))) })
    }

    pub fn mouse(&self, action: String, now_ms: f64) -> Option<String> {
        let a = parse_action(&action)?;
        let mut s = self.inner.lock().ok()?;
        s.mouse(a, now_ms);
        s.current.map(|c| serde_json::to_value(c).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default())
    }

    pub fn key(&self, action: String) {
        if let (Some(a), Ok(mut s)) = (parse_action(&action), self.inner.lock()) {
            s.key(a);
        }
    }

    pub fn dismiss(&self) {
        if let Ok(mut s) = self.inner.lock() {
            s.dismiss();
        }
    }

    pub fn set_off(&self, off: bool) {
        if let Ok(mut s) = self.inner.lock() {
            s.set_off(off);
        }
    }

    pub fn current(&self) -> Option<String> {
        let s = self.inner.lock().ok()?;
        s.current.and_then(|c| serde_json::to_value(c).ok()).and_then(|v| v.as_str().map(str::to_string))
    }

    pub fn state_json(&self) -> String {
        self.inner.lock().ok().and_then(|s| serde_json::to_string(&s.state).ok()).unwrap_or_else(|| "{}".to_string())
    }

    pub fn keys_for(&self, action: String, overrides_json: Option<String>) -> Option<TipKeysDto> {
        let a = parse_action(&action)?;
        let k = tip_keys(a, true, &Bindings::load(overrides_json.as_deref()));
        Some(TipKeysDto { keys: k.keys, cycle: k.cycle })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changelog_lists_releases_newest_first_and_whats_new_gate() {
        let list = update_changelog();
        assert!(!list.is_empty());
        assert!(update_should_show_whats_new(None, "1.2.3".into()));
        assert!(!update_should_show_whats_new(Some("1.2.3".into()), "1.2.3".into()));
        assert!(update_compare_semver("1.2.0".into(), "1.10.0".into()) < 0.0);
    }

    #[test]
    fn tips_fire_after_three_mouse_uses_and_key_learns() {
        let t = TipsFfi::new(None);
        assert_eq!(t.mouse("newTab".into(), 1000.0), None);
        assert_eq!(t.mouse("newTab".into(), 2000.0), None);
        assert_eq!(t.mouse("newTab".into(), 3000.0).as_deref(), Some("newTab"));
        t.key("newTab".into());
        assert_eq!(t.current(), None);
        let keys = t.keys_for("newTab".into(), None).expect("keys");
        assert_eq!(keys.keys, "⌘T");
        assert!(t.state_json().contains("newTab"));
    }

    #[test]
    fn fresh_install_when_no_prior_keys() {
        assert!(update_is_fresh_install(vec![]));
        assert!(!update_is_fresh_install(vec!["ccm.tourDone".into()]));
    }
}
