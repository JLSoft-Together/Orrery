use std::path::{Path, PathBuf};

use crate::sha::{hex, sha256};

pub const LOCK_FILE: &str = "instance.lock";
pub const INFO_FILE: &str = "instance.json";
pub const SOCKET_FILE: &str = "ctl.sock";
pub const SUN_PATH_MAX: usize = 104;

pub fn hash8_of(path: &str, windows: bool) -> String {
    let key = if windows { path.to_lowercase() } else { path.to_owned() };
    hex(&sha256(key.as_bytes()))[..8].to_owned()
}

pub fn canonical(dir: &Path) -> PathBuf {
    std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf())
}

pub fn hash8(dir: &Path) -> String {
    hash8_of(&canonical(dir).to_string_lossy(), cfg!(windows))
}

pub fn mutex_name(hash: &str) -> String {
    format!("Local\\orrery-instance-{hash}")
}

pub fn pipe_name(hash: &str) -> String {
    format!("\\\\.\\pipe\\orrery-ctl-{hash}")
}

pub fn socket_path(dir: &Path, hash: &str, tmp: &Path, uid: u32) -> PathBuf {
    let own = dir.join(SOCKET_FILE);
    if own.as_os_str().len() < SUN_PATH_MAX {
        return own;
    }
    tmp.join(format!("orrery-{uid}-{hash}.sock"))
}

#[derive(Clone, Debug)]
pub struct Layout {
    pub dir: PathBuf,
    pub hash: String,
}

impl Layout {
    pub fn new(dir: &Path) -> Layout {
        let dir = canonical(dir);
        let hash = hash8_of(&dir.to_string_lossy(), cfg!(windows));
        Layout { dir, hash }
    }

    pub fn lock(&self) -> PathBuf {
        self.dir.join(LOCK_FILE)
    }

    pub fn info(&self) -> PathBuf {
        self.dir.join(INFO_FILE)
    }

    #[cfg(unix)]
    pub fn socket(&self) -> PathBuf {
        let uid = unsafe { libc::getuid() };
        socket_path(&self.dir, &self.hash, &std::env::temp_dir(), uid)
    }

    pub fn mutex(&self) -> String {
        mutex_name(&self.hash)
    }

    pub fn pipe(&self) -> String {
        pipe_name(&self.hash)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash8_is_lower_hex_and_case_folds_on_windows() {
        let h = hash8_of("C:\\Users\\A\\AppData\\Roaming\\ccm", true);
        assert_eq!(h.len(), 8);
        assert!(h.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
        assert_eq!(h, hash8_of("c:\\users\\a\\appdata\\roaming\\ccm", true));
        assert_ne!(hash8_of("/A/ccm", false), hash8_of("/a/ccm", false));
        assert_eq!(hash8_of("", false), "e3b0c442");
    }

    #[test]
    fn names_follow_spec() {
        assert_eq!(mutex_name("0a1b2c3d"), "Local\\orrery-instance-0a1b2c3d");
        assert_eq!(pipe_name("0a1b2c3d"), "\\\\.\\pipe\\orrery-ctl-0a1b2c3d");
    }

    #[test]
    fn socket_falls_back_to_tmp_when_path_too_long() {
        let tmp = Path::new("/tmp");
        assert_eq!(socket_path(Path::new("/d"), "h", tmp, 501), PathBuf::from("/d/ctl.sock"));
        let long = PathBuf::from(format!("/{}", "x".repeat(120)));
        assert_eq!(socket_path(&long, "abcd1234", tmp, 501), PathBuf::from("/tmp/orrery-501-abcd1234.sock"));
    }
}
