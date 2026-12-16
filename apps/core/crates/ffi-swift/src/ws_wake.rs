use std::sync::Arc;

use host_core::facade::HostCore;

use crate::handle::CoreHandle;

fn wake_keys(core: &HostCore, keys: &[String]) -> Vec<String> {
    host_core::facade::ws_wake(core, keys)
}

#[uniffi::export]
pub fn ws_wake(core: Arc<CoreHandle>, keys: Vec<String>) -> Vec<String> {
    wake_keys(core.host(), &keys)
}

#[uniffi::export]
pub fn ws_save_panes(core: Arc<CoreHandle>, json: String) -> bool {
    host_core::facade::ws_save_panes(core.host(), &json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_parked_pane_is_woken_through_the_facade() {
        let dir = std::env::temp_dir().join(format!("ws-save-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let data = dir.to_string_lossy().into_owned();
        let get = move |k: &str| match k {
            "CCM_DATA_DIR" => Some(data.clone()),
            "CCM_PORT" => Some("0".to_owned()),
            _ => None,
        };
        let cfg = host_core::facade::config_from("9.9.9", &[], &get).unwrap();
        let core = host_core::facade::prepare(cfg).unwrap();
        let ws = r#"{"panes":[{"key":"a","preset":"shell","cwd":"/w","parked":true}],"tabs":[{"key":"g1","root":{"pane":"a"},"focus":"a"}],"active":"a"}"#;
        assert!(host_core::facade::ws_save_panes(&core, ws));
        assert_eq!(wake_keys(&core, &["a".to_owned(), "zz".to_owned()]), vec!["a".to_owned()]);
        assert!(wake_keys(&core, &["a".to_owned()]).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn wake_without_parked_panes_returns_nothing() {
        let dir = std::env::temp_dir().join(format!("ws-wake-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let data = dir.to_string_lossy().into_owned();
        let get = move |k: &str| match k {
            "CCM_DATA_DIR" => Some(data.clone()),
            "CCM_PORT" => Some("0".to_owned()),
            _ => None,
        };
        let cfg = host_core::facade::config_from("9.9.9", &[], &get).unwrap();
        let core = host_core::facade::prepare(cfg).unwrap();
        assert!(wake_keys(&core, &["a".to_owned()]).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
