use std::io::{self, Read, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};

pub const TOKEN_BYTES: usize = 32;
const INFO_MAX: u64 = 16 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InstanceInfo {
    pub pid: u32,
    pub channel: String,
    pub version: String,
    pub ctl_token: String,
    pub started_at: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppInfo {
    pub channel: String,
    pub version: String,
}

impl AppInfo {
    pub fn new(channel: &str, version: &str) -> AppInfo {
        AppInfo { channel: channel.to_owned(), version: version.to_owned() }
    }
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub fn ct_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[cfg(unix)]
fn fill_random(buf: &mut [u8]) -> io::Result<()> {
    std::fs::File::open("/dev/urandom")?.read_exact(buf)
}

#[cfg(windows)]
fn fill_random(buf: &mut [u8]) -> io::Result<()> {
    use windows_sys::Win32::Security::Cryptography::{BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG};
    let rc = unsafe { BCryptGenRandom(std::ptr::null_mut(), buf.as_mut_ptr(), buf.len() as u32, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    if rc == 0 {
        Ok(())
    } else {
        Err(io::Error::other(format!("BCryptGenRandom {rc}")))
    }
}

pub fn new_token() -> io::Result<String> {
    let mut buf = [0u8; TOKEN_BYTES];
    fill_random(&mut buf)?;
    Ok(crate::sha::hex(&buf))
}

pub fn info_json(info: &InstanceInfo) -> String {
    serde_json::to_string(info).unwrap_or_default()
}

pub fn write_info(path: &Path, info: &InstanceInfo) -> io::Result<()> {
    let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
    let _ = std::fs::remove_file(&tmp);
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    let result = (|| {
        let mut f = opts.open(&tmp)?;
        f.write_all(info_json(info).as_bytes())?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

pub fn read_info(path: &Path) -> Option<InstanceInfo> {
    let f = std::fs::File::open(path).ok()?;
    let mut text = String::new();
    f.take(INFO_MAX).read_to_string(&mut text).ok()?;
    serde_json::from_str(&text).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> InstanceInfo {
        InstanceInfo { pid: 42, channel: "preview".into(), version: "5.0.0-preview.3".into(), ctl_token: "ab".repeat(32), started_at: 1 }
    }

    #[test]
    fn instance_json_has_no_pty_field() {
        let v: serde_json::Value = serde_json::from_str(&info_json(&sample())).unwrap();
        let keys: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys.len(), 5, "{keys:?}");
        for k in ["pid", "channel", "version", "ctlToken", "startedAt"] {
            assert!(keys.contains(&k), "{k}");
        }
        assert!(keys.iter().all(|k| !k.to_ascii_lowercase().contains("pty")));
        let with_pty = r#"{"pid":1,"channel":"c","version":"v","ctlToken":"t","startedAt":1,"pty":{}}"#;
        assert!(serde_json::from_str::<InstanceInfo>(with_pty).is_err());
    }

    #[test]
    fn ct_eq_matches_only_equal() {
        assert!(ct_eq("abc", "abc"));
        assert!(ct_eq("", ""));
        assert!(!ct_eq("abc", "abd"));
        assert!(!ct_eq("abc", "ab"));
        assert!(!ct_eq("", "a"));
        assert!(!ct_eq("ab\u{ff}", "ab"));
    }

    #[test]
    fn token_is_random_hex() {
        let (a, b) = (new_token().unwrap(), new_token().unwrap());
        assert_eq!(a.len(), TOKEN_BYTES * 2);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }

    #[test]
    fn write_is_atomic_private_and_overwrites_stale() {
        let dir = crate::testdir::TempDir::new("info");
        let path = dir.path().join("instance.json");
        std::fs::write(&path, "{\"pid\":1,\"stale\":true}").unwrap();
        assert_eq!(read_info(&path), None);
        write_info(&path, &sample()).unwrap();
        assert_eq!(read_info(&path), Some(sample()));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        }
        let leftovers: Vec<_> = std::fs::read_dir(dir.path()).unwrap().filter_map(Result::ok).filter(|e| e.file_name().to_string_lossy().ends_with(".tmp")).collect();
        assert!(leftovers.is_empty());
    }
}
