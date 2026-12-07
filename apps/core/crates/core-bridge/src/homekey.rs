use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub fn normalize(path: &str) -> String {
    let mut s = path.trim().replace('\\', "/");
    if cfg!(windows) {
        s = s.to_lowercase();
    }
    while s.len() > 1 && s.ends_with('/') {
        s.pop();
    }
    s
}

pub fn home_key(path: &Path) -> String {
    let norm = normalize(&path.to_string_lossy());
    let digest = Sha256::digest(norm.as_bytes());
    digest.iter().take(6).map(|b| format!("{b:02x}")).collect()
}

pub fn is_home_key(s: &str) -> bool {
    s.len() == 12 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub fn system_config_dir() -> PathBuf {
    crate::home_dir().join(".claude")
}

pub fn system_key() -> String {
    home_key(&system_config_dir())
}

pub fn current_key() -> String {
    match std::env::var("CLAUDE_CONFIG_DIR").ok().filter(|v| !v.trim().is_empty()) {
        Some(d) => home_key(Path::new(&d)),
        None => system_key(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_is_twelve_hex_and_ignores_trailing_slash() {
        let a = home_key(Path::new("/data/acc1"));
        assert!(is_home_key(&a));
        assert_eq!(a, home_key(Path::new("/data/acc1/")));
        assert_ne!(a, home_key(Path::new("/data/acc2")));
    }

    #[cfg(windows)]
    #[test]
    fn windows_ignores_case_and_separator() {
        assert_eq!(home_key(Path::new(r"C:\Users\Me\.claude-b")), home_key(Path::new("c:/users/me/.CLAUDE-B/")));
    }

    #[test]
    fn rejects_malformed_keys() {
        assert!(!is_home_key("ABCDEF012345"));
        assert!(!is_home_key("abc"));
        assert!(is_home_key("0123456789ab"));
    }
}
