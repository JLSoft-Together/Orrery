use serde_json::{json, Value};

use crate::core::HostCore;

#[derive(Clone, PartialEq, Eq)]
pub struct WebBoot {
    pub url: String,
    pub init_script: String,
}

impl std::fmt::Debug for WebBoot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<redacted>")
    }
}

pub fn embed_query(slot: &str) -> Option<&'static str> {
    Some(match slot {
        "app" => "embed=app",
        "workspace" => "embed=app&chrome=none&view=workspace",
        "root" => "embed=root",
        _ => return None,
    })
}

pub fn platform() -> &'static str {
    if cfg!(windows) {
        "win32"
    } else {
        "darwin"
    }
}

pub fn shell_globals(origin: &str, bridge: &str, prefs: Value, deepseek: bool) -> Value {
    json!({
        "platform": platform(),
        "origin": origin,
        "sync": { "ccm:core-serve": "rust", "ccm:deepseek-enabled": deepseek },
        "prefs": prefs,
        "native": {},
        "bridge": bridge,
    })
}

pub fn init_script(globals: &Value) -> String {
    format!(
        "(function(){{const __ccmShell={globals};if(location.origin!==__ccmShell.origin)return;Object.freeze(__ccmShell.native);Object.defineProperty(window,\"__ccmShell\",{{value:__ccmShell,writable:false,configurable:false}});}})();"
    )
}

impl HostCore {
    pub fn web_boot(&self, slot: &str) -> Option<WebBoot> {
        let query = embed_query(slot)?;
        let prefs = self.prefs().map_or(Value::Null, |p| p.boot_value());
        let deepseek = std::env::var("CCM_DEEPSEEK_FEATURE").is_ok_and(|v| v == "1");
        let globals = shell_globals(&self.origin, self.web_token(), prefs, deepseek);
        Some(WebBoot { url: format!("{}/?k={}&{query}", self.origin, self.key), init_script: init_script(&globals) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_three_embed_slots_boot() {
        assert_eq!(embed_query("app"), Some("embed=app"));
        assert_eq!(embed_query("workspace"), Some("embed=app&chrome=none&view=workspace"));
        assert_eq!(embed_query("root"), Some("embed=root"));
        assert_eq!(embed_query("pane-1"), None);
    }

    #[test]
    fn the_boot_url_carries_the_key_and_the_script_guards_the_origin() {
        let (core, dir) = crate::testing::temp_core("web-boot");
        let boot = core.web_boot("app").unwrap();
        assert_eq!(boot.url, "http://127.0.0.1:4555/?k=k&embed=app");
        assert!(boot.init_script.contains("if(location.origin!==__ccmShell.origin)return;"));
        assert!(boot.init_script.contains("\"origin\":\"http://127.0.0.1:4555\""));
        assert!(boot.init_script.contains(core.web_token()));
        assert_eq!(core.web_token().len(), 64);
        assert_eq!(core.web_boot("app").unwrap().init_script, boot.init_script);
        assert_eq!(format!("{boot:?}"), "<redacted>");
        assert!(core.web_boot("other").is_none());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_globals_keep_the_tauri_shape() {
        let g = shell_globals("http://127.0.0.1:1", "t", json!({ "a": 1 }), false);
        assert_eq!(g["sync"], json!({ "ccm:core-serve": "rust", "ccm:deepseek-enabled": false }));
        assert_eq!(g["prefs"], json!({ "a": 1 }));
        assert_eq!(g["native"], json!({}));
    }
}
