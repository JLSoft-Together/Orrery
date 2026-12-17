use super::dto::Snapshot;
use std::path::{Path, PathBuf};

pub const FILE: &str = "snapshot-v1.json";

pub fn dir() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("ORRERY_WIN_CACHE_DIR") {
        return Some(PathBuf::from(d));
    }
    dirs::cache_dir().map(|d| dir_for(&d, super::core_env::current()))
}

pub fn dir_for(base: &Path, id: super::core_env::Identity) -> PathBuf {
    base.join(super::prefs::folder_for(id))
}

pub fn load_from(dir: &Path) -> Option<Snapshot> {
    let text = std::fs::read_to_string(dir.join(FILE)).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save_to(dir: &Path, snap: &Snapshot) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{FILE}.tmp"));
    let text = serde_json::to_string(snap).map_err(std::io::Error::other)?;
    std::fs::write(&tmp, text)?;
    std::fs::rename(tmp, dir.join(FILE))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::core_env::Identity;
    use crate::vm::fixture;

    #[test]
    fn dev_and_real_use_separate_cache_folders() {
        let base = Path::new("base");
        assert_eq!(dir_for(base, Identity::Dev), base.join("orrery-win-dev"));
        assert_eq!(dir_for(base, Identity::Real), base.join("orrery-win"));
    }

    #[test]
    fn round_trip() {
        let dir = std::env::temp_dir().join(format!("orrery-win-cache-{}", std::process::id()));
        let snap = fixture::snapshot(jiff::Timestamp::now());
        save_to(&dir, &snap).expect("save");
        let back = load_from(&dir).expect("load");
        assert_eq!(back.terminals, snap.terminals);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(load_from(&dir).is_none());
    }
}
