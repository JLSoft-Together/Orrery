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

pub fn newest(candidates: &[(PathBuf, Option<std::time::SystemTime>)]) -> Option<PathBuf> {
    candidates.iter().filter_map(|(p, t)| t.map(|t| (p, t))).max_by_key(|(_, t)| *t).map(|(p, _)| p.clone())
}

pub fn dev_core_bin(repo_target: &Path) -> Option<PathBuf> {
    let name = if cfg!(windows) { "orrery-core.exe" } else { "orrery-core" };
    let found: Vec<(PathBuf, Option<std::time::SystemTime>)> = ["debug", "release"]
        .iter()
        .map(|d| {
            let p = repo_target.join(d).join(name);
            let t = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
            (p, t)
        })
        .collect();
    newest(&found)
}

pub fn apply_defaults() -> Vec<(&'static str, String)> {
    let mut vars = defaults(|k| std::env::var(k).ok(), &app_support());
    let next_to_exe =
        std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join(if cfg!(windows) { "orrery-core.exe" } else { "orrery-core" }))).is_some_and(|p| p.is_file());
    if cfg!(debug_assertions) && !next_to_exe && std::env::var("CCM_CORE_BIN").map_or(true, |v| v.trim().is_empty()) {
        let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../core/target");
        if let Some(bin) = dev_core_bin(&target) {
            vars.push(("CCM_CORE_BIN", bin.to_string_lossy().into_owned()));
        }
    }
    for (k, v) in &vars {
        unsafe { std::env::set_var(k, v) };
    }
    vars
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_data_dir_and_port_never_the_owner_app() {
        let base = Path::new("/as");
        let none = defaults(|_| None, base);
        assert_eq!(none[0], ("CCM_DATA_DIR", "/as/ccm-native-win-dev".to_owned()));
        assert_eq!(none[1], ("CCM_PORT", PORT.to_owned()));
        assert_eq!(none[2], ("CCM_KEYRING_SERVICE", KEYRING.to_owned()));
        for port in RESERVED {
            let got = defaults(|k| (k == "CCM_PORT").then(|| port.to_owned()), base);
            assert!(got.contains(&("CCM_PORT", PORT.to_owned())), "{port}");
        }
        let custom = defaults(|k| matches!(k, "CCM_PORT" | "CCM_DATA_DIR" | "CCM_KEYRING_SERVICE").then(|| "4999".to_owned()), base);
        assert!(custom.is_empty());
    }

    #[test]
    fn dev_core_bin_takes_the_newest_build() {
        let t0 = std::time::SystemTime::UNIX_EPOCH;
        let later = t0 + std::time::Duration::from_secs(60);
        let c = vec![(PathBuf::from("/d"), Some(later)), (PathBuf::from("/r"), Some(t0))];
        assert_eq!(newest(&c), Some(PathBuf::from("/d")));
        let c = vec![(PathBuf::from("/d"), None), (PathBuf::from("/r"), Some(t0))];
        assert_eq!(newest(&c), Some(PathBuf::from("/r")));
        assert_eq!(newest(&[(PathBuf::from("/d"), None)]), None);
        assert!(dev_core_bin(Path::new("/nonexistent-orrery")).is_none());
    }
}
