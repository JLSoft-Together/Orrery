pub use host_core::config::*;

pub const APP_VERSION: &str = env!("ORRERY_VERSION");

#[cfg(test)]
pub fn test_temp_dir() -> std::path::PathBuf {
    if cfg!(target_os = "macos") {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp")
    } else {
        std::env::temp_dir()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_version_is_the_shell_package_version() {
        let pkg: serde_json::Value = serde_json::from_str(include_str!("../package.json")).unwrap();
        assert_eq!(pkg["version"].as_str(), Some(APP_VERSION));
    }
}
