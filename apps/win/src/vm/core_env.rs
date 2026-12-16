use std::path::{Path, PathBuf};

pub const PORT: &str = "4437";
pub const DATA_FOLDER: &str = "ccm-native-win-dev";
pub const KEYRING: &str = "Orrery Win Dev";
pub const RESERVED: [&str; 3] = ["4317", "4419", "4427"];

pub fn app_support() -> PathBuf {
    dirs::data_dir().unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join("Library").join("Application Support"))
}

pub fn defaults(get: impl Fn(&str) -> Option<String>, base: &Path) -> Vec<(&'static str, String)> {
    let set = |k: &str| get(k).is_some_and(|v| !v.trim().is_empty());
    let mut out = Vec::new();
    if !set("CCM_DATA_DIR") {
        out.push(("CCM_DATA_DIR", base.join(DATA_FOLDER).to_string_lossy().into_owned()));
    }
    let asked = get("CCM_PORT").unwrap_or_default();
    if asked.trim().is_empty() || RESERVED.contains(&asked.trim()) {
        out.push(("CCM_PORT", PORT.to_owned()));
    }
    if !set("CCM_KEYRING_SERVICE") {
        out.push(("CCM_KEYRING_SERVICE", KEYRING.to_owned()));
    }
    out
}

pub fn lookup(key: &str) -> Option<String> {
    let defaults = defaults(|k| std::env::var(k).ok(), &app_support());
    match defaults.into_iter().find(|(k, _)| *k == key) {
        Some((_, v)) => Some(v),
        None => std::env::var(key).ok(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_data_dir_and_port_never_the_owner_app() {
        let base = Path::new("/as");
        let none = defaults(|_| None, base);
        assert_eq!(none[0], ("CCM_DATA_DIR", base.join("ccm-native-win-dev").to_string_lossy().into_owned()));
        assert_eq!(none[1], ("CCM_PORT", PORT.to_owned()));
        assert_eq!(none[2], ("CCM_KEYRING_SERVICE", KEYRING.to_owned()));
        for port in RESERVED {
            let got = defaults(|k| (k == "CCM_PORT").then(|| port.to_owned()), base);
            assert!(got.contains(&("CCM_PORT", PORT.to_owned())), "{port}");
        }
        let custom = defaults(|k| matches!(k, "CCM_PORT" | "CCM_DATA_DIR" | "CCM_KEYRING_SERVICE").then(|| "4999".to_owned()), base);
        assert!(custom.is_empty());
    }
}
