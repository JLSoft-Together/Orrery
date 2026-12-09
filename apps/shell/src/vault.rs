use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, KeyIvInit};
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use sha1::Sha1;

use crate::state::lock;

pub const PREFIX: &str = "o1:";
pub const MASTER: &str = "safe-storage-key";
pub const LEGACY: &str = "electron-safe-storage-key";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecretsError;

pub trait Secrets: Send + Sync {
    fn get(&self, name: &str) -> Result<Option<String>, SecretsError>;
    fn set(&self, name: &str, value: &str) -> bool;
}

pub struct Keyring {
    pub service: String,
}

impl Secrets for Keyring {
    fn get(&self, name: &str) -> Result<Option<String>, SecretsError> {
        let entry = keyring::Entry::new(&self.service, name).map_err(|_| SecretsError)?;
        match entry.get_password() {
            Ok(v) => Ok(Some(v)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(_) => Err(SecretsError),
        }
    }

    fn set(&self, name: &str, value: &str) -> bool {
        keyring::Entry::new(&self.service, name).and_then(|e| e.set_password(value)).is_ok()
    }
}

pub struct FileSecrets {
    pub path: std::path::PathBuf,
    gate: Mutex<()>,
}

impl FileSecrets {
    pub fn new(path: std::path::PathBuf) -> FileSecrets {
        FileSecrets { path, gate: Mutex::new(()) }
    }

    fn load(&self) -> std::collections::BTreeMap<String, String> {
        std::fs::read(&self.path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn read(&self, name: &str) -> Option<String> {
        let _g = lock(&self.gate);
        self.load().remove(name)
    }

    pub fn write(&self, name: &str, value: Option<&str>) -> bool {
        let _g = lock(&self.gate);
        let mut all = self.load();
        match value {
            Some(v) => all.insert(name.to_owned(), v.to_owned()),
            None => all.remove(name),
        };
        serde_json::to_vec(&all).is_ok_and(|b| std::fs::write(&self.path, b).is_ok())
    }
}

impl Secrets for FileSecrets {
    fn get(&self, name: &str) -> Result<Option<String>, SecretsError> {
        Ok(self.read(name))
    }

    fn set(&self, name: &str, value: &str) -> bool {
        self.write(name, Some(value))
    }
}

pub fn e2e_file_store() -> Option<std::path::PathBuf> {
    let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    if !cfg!(target_os = "macos") || var("CCM_E2E_CDP_PORT").is_none() || !crate::config::devtools_allowed() {
        return None;
    }
    Some(std::path::PathBuf::from(var("CCM_DATA_DIR")?).join("e2e-keyring.json"))
}

pub fn secrets() -> Box<dyn Secrets> {
    match e2e_file_store() {
        Some(path) => Box::new(FileSecrets::new(path)),
        None => Box::new(Keyring { service: crate::legacy::keyring_service() }),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LegacyKey {
    Gcm([u8; 32]),
    Cbc([u8; 16]),
}

impl LegacyKey {
    pub fn encode(&self) -> String {
        match self {
            LegacyKey::Gcm(k) => format!("gcm:{}", B64.encode(k)),
            LegacyKey::Cbc(k) => format!("cbc:{}", B64.encode(k)),
        }
    }

    pub fn decode(s: &str) -> Option<LegacyKey> {
        let (kind, raw) = s.split_once(':')?;
        let bytes = B64.decode(raw).ok()?;
        match kind {
            "gcm" => Some(LegacyKey::Gcm(bytes.try_into().ok()?)),
            "cbc" => Some(LegacyKey::Cbc(bytes.try_into().ok()?)),
            _ => None,
        }
    }
}

pub fn mac_key(password: &str) -> [u8; 16] {
    let mut key = [0u8; 16];
    pbkdf2::pbkdf2_hmac::<Sha1>(password.as_bytes(), b"saltysalt", 1003, &mut key);
    key
}

pub fn legacy_decrypt(key: LegacyKey, data: &[u8]) -> Option<String> {
    let body = data.strip_prefix(b"v10")?;
    let plain = match key {
        LegacyKey::Gcm(k) => {
            if body.len() < 12 + 16 {
                return None;
            }
            let (nonce, ct) = body.split_at(12);
            Aes256Gcm::new(&k.into()).decrypt(Nonce::from_slice(nonce), ct).ok()?
        }
        LegacyKey::Cbc(k) => cbc::Decryptor::<aes::Aes128>::new(&k.into(), &[b' '; 16].into()).decrypt_padded_vec_mut::<Pkcs7>(body).ok()?,
    };
    String::from_utf8(plain).ok()
}

#[derive(Debug, PartialEq, Eq)]
pub enum UnsealError {
    Broken,
    Legacy,
}

pub type LegacySource = Box<dyn Fn() -> Option<LegacyKey> + Send + Sync>;

pub struct Vault {
    secrets: Box<dyn Secrets>,
    legacy: LegacySource,
    master: Mutex<Option<[u8; 32]>>,
    old: Mutex<Option<LegacyKey>>,
    warned: AtomicBool,
    read_logged: AtomicBool,
}

fn random<const N: usize>() -> Option<[u8; N]> {
    let mut buf = [0u8; N];
    getrandom::fill(&mut buf).ok()?;
    Some(buf)
}

fn key32(s: &str) -> Option<[u8; 32]> {
    B64.decode(s.trim()).ok()?.try_into().ok()
}

impl Vault {
    pub fn new(secrets: Box<dyn Secrets>, legacy: LegacySource) -> Vault {
        Vault { secrets, legacy, master: Mutex::new(None), old: Mutex::new(None), warned: AtomicBool::new(false), read_logged: AtomicBool::new(false) }
    }

    fn master(&self, create: bool) -> Option<[u8; 32]> {
        let mut cached = lock(&self.master);
        if let Some(k) = *cached {
            return Some(k);
        }
        let found = match self.secrets.get(MASTER) {
            Ok(v) => v.and_then(|s| key32(&s)),
            Err(_) => {
                self.log_read_failure(MASTER);
                return None;
            }
        };
        let key = match found {
            Some(k) => k,
            None if create => {
                let fresh = random::<32>()?;
                if !self.secrets.set(MASTER, &B64.encode(fresh)) {
                    return None;
                }
                self.secrets.get(MASTER).ok().flatten().and_then(|s| key32(&s)).filter(|k| *k == fresh)?
            }
            None => return None,
        };
        *cached = Some(key);
        Some(key)
    }

    fn legacy_key(&self) -> Option<LegacyKey> {
        let mut cached = lock(&self.old);
        if let Some(k) = *cached {
            return Some(k);
        }
        let key = match self.secrets.get(LEGACY) {
            Ok(v) => v.and_then(|s| LegacyKey::decode(&s)),
            Err(_) => {
                self.log_read_failure(LEGACY);
                return (self.legacy)();
            }
        };
        let key = match key {
            Some(k) => k,
            None => {
                let k = (self.legacy)()?;
                self.secrets.set(LEGACY, &k.encode());
                k
            }
        };
        *cached = Some(key);
        Some(key)
    }

    pub fn available(&self) -> bool {
        self.master(true).is_some()
    }

    pub fn seal(&self, plain: &str) -> Option<String> {
        let key = self.master(true)?;
        let nonce = random::<12>()?;
        let ct = Aes256Gcm::new(&key.into()).encrypt(Nonce::from_slice(&nonce), plain.as_bytes()).ok()?;
        let mut out = nonce.to_vec();
        out.extend_from_slice(&ct);
        Some(format!("{PREFIX}{}", B64.encode(out)))
    }

    pub fn unseal(&self, sealed: &str) -> Result<String, UnsealError> {
        if let Some(rest) = sealed.strip_prefix(PREFIX) {
            let key = self.master(false).ok_or(UnsealError::Broken)?;
            let raw = B64.decode(rest).map_err(|_| UnsealError::Broken)?;
            if raw.len() < 12 + 16 {
                return Err(UnsealError::Broken);
            }
            let (nonce, ct) = raw.split_at(12);
            let plain = Aes256Gcm::new(&key.into()).decrypt(Nonce::from_slice(nonce), ct).map_err(|_| UnsealError::Broken)?;
            return String::from_utf8(plain).map_err(|_| UnsealError::Broken);
        }
        let raw = B64.decode(sealed.trim()).map_err(|_| UnsealError::Broken)?;
        let key = self.legacy_key().ok_or(UnsealError::Legacy)?;
        legacy_decrypt(key, &raw).ok_or(UnsealError::Legacy)
    }

    fn log_read_failure(&self, name: &str) {
        if !self.read_logged.swap(true, Ordering::SeqCst) {
            eprintln!("[shell] keychain read failed for {name}, keeping the stored key and skipping this operation");
        }
    }

    pub fn first_warning(&self) -> bool {
        !self.warned.swap(true, Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aes::cipher::BlockEncryptMut;
    use std::collections::HashMap;
    use std::sync::Arc;

    #[derive(Default, Clone)]
    struct Mem(Arc<Mutex<HashMap<String, String>>>, Arc<AtomicBool>, Arc<AtomicBool>, Arc<std::sync::atomic::AtomicUsize>);

    impl Secrets for Mem {
        fn get(&self, name: &str) -> Result<Option<String>, SecretsError> {
            if self.2.load(Ordering::SeqCst) {
                return Err(SecretsError);
            }
            Ok(lock(&self.0).get(name).cloned())
        }
        fn set(&self, name: &str, value: &str) -> bool {
            self.3.fetch_add(1, Ordering::SeqCst);
            if self.1.load(Ordering::SeqCst) {
                return false;
            }
            lock(&self.0).insert(name.into(), value.into());
            true
        }
    }

    fn vault(mem: &Mem, legacy: Option<LegacyKey>) -> Vault {
        Vault::new(Box::new(mem.clone()), Box::new(move || legacy))
    }

    fn electron_win(key: [u8; 32], plain: &str) -> String {
        let nonce = [7u8; 12];
        let ct = Aes256Gcm::new(&key.into()).encrypt(Nonce::from_slice(&nonce), plain.as_bytes()).unwrap();
        let mut out = b"v10".to_vec();
        out.extend_from_slice(&nonce);
        out.extend_from_slice(&ct);
        B64.encode(out)
    }

    fn electron_mac(password: &str, plain: &str) -> String {
        let key = mac_key(password);
        let ct = cbc::Encryptor::<aes::Aes128>::new(&key.into(), &[b' '; 16].into()).encrypt_padded_vec_mut::<Pkcs7>(plain.as_bytes());
        let mut out = b"v10".to_vec();
        out.extend_from_slice(&ct);
        B64.encode(out)
    }

    #[test]
    fn seal_and_unseal_round_trip_through_one_master_key() {
        let mem = Mem::default();
        let v = vault(&mem, None);
        assert!(v.available());
        let a = v.seal("ghp_secret").unwrap();
        let b = v.seal("ghp_secret").unwrap();
        assert!(a.starts_with(PREFIX));
        assert_ne!(a, b);
        assert!(!a.contains("ghp_secret"));
        assert_eq!(v.unseal(&a).unwrap(), "ghp_secret");
        let again = vault(&mem, None);
        assert_eq!(again.unseal(&b).unwrap(), "ghp_secret");
        assert_eq!(lock(&mem.0).len(), 1);
    }

    #[test]
    fn a_broken_or_foreign_value_is_an_error_not_a_panic() {
        let mem = Mem::default();
        let v = vault(&mem, None);
        let sealed = v.seal("x").unwrap();
        let mut cut = sealed.clone();
        cut.truncate(sealed.len() - 4);
        assert_eq!(v.unseal(&cut), Err(UnsealError::Broken));
        assert_eq!(v.unseal("o1:!!"), Err(UnsealError::Broken));
        assert_eq!(v.unseal("o1:"), Err(UnsealError::Broken));
        assert_eq!(vault(&Mem::default(), None).unseal(&sealed), Err(UnsealError::Broken));
        assert_eq!(v.unseal("not base64 ***"), Err(UnsealError::Broken));
        assert_eq!(v.unseal(&electron_win([1; 32], "t")), Err(UnsealError::Legacy));
    }

    #[test]
    fn electron_windows_ciphertext_is_read_and_its_key_kept_in_the_keyring() {
        let key = [9u8; 32];
        let mem = Mem::default();
        let v = vault(&mem, Some(LegacyKey::Gcm(key)));
        assert_eq!(v.unseal(&electron_win(key, "ghp_old")).unwrap(), "ghp_old");
        assert_eq!(lock(&mem.0).get(LEGACY).cloned(), Some(LegacyKey::Gcm(key).encode()));
        let later = vault(&mem, None);
        assert_eq!(later.unseal(&electron_win(key, "tg")).unwrap(), "tg");
        assert_eq!(later.unseal(&electron_win([2; 32], "tg")), Err(UnsealError::Legacy));
    }

    #[test]
    fn electron_mac_ciphertext_uses_the_keychain_password() {
        let key = mac_key("pa55word==");
        let v = vault(&Mem::default(), Some(LegacyKey::Cbc(key)));
        assert_eq!(v.unseal(&electron_mac("pa55word==", "ghp_mac")).unwrap(), "ghp_mac");
        assert_eq!(v.unseal(&electron_mac("other", "ghp_mac")), Err(UnsealError::Legacy));
    }

    #[test]
    fn a_keyring_that_refuses_writes_means_no_sealing() {
        let mem = Mem::default();
        mem.1.store(true, Ordering::SeqCst);
        let v = vault(&mem, None);
        assert!(!v.available());
        assert!(v.seal("x").is_none());
    }

    #[test]
    fn legacy_keys_encode_both_ways_and_reject_junk() {
        for k in [LegacyKey::Gcm([3; 32]), LegacyKey::Cbc([4; 16])] {
            assert_eq!(LegacyKey::decode(&k.encode()), Some(k));
        }
        assert_eq!(LegacyKey::decode("gcm:AAAA"), None);
        assert_eq!(LegacyKey::decode("xyz:AAAA"), None);
        assert_eq!(LegacyKey::decode("nothing"), None);
        assert!(legacy_decrypt(LegacyKey::Gcm([0; 32]), b"v10short").is_none());
        assert!(legacy_decrypt(LegacyKey::Cbc([0; 16]), b"v11whatever0000000").is_none());
    }

    #[test]
    fn a_failing_keychain_read_never_replaces_the_master_key() {
        let mem = Mem::default();
        let sealed = vault(&mem, None).seal("ghp_keep").unwrap();
        let stored = lock(&mem.0).get(MASTER).cloned();
        let sets = mem.3.load(Ordering::SeqCst);
        mem.2.store(true, Ordering::SeqCst);
        let v = vault(&mem, None);
        assert!(!v.available());
        assert!(v.seal("x").is_none());
        assert_eq!(v.unseal(&sealed), Err(UnsealError::Broken));
        assert_eq!(mem.3.load(Ordering::SeqCst), sets);
        assert_eq!(lock(&mem.0).get(MASTER).cloned(), stored);
        mem.2.store(false, Ordering::SeqCst);
        assert!(v.available());
        assert_eq!(v.unseal(&sealed).unwrap(), "ghp_keep");
        assert_eq!(mem.3.load(Ordering::SeqCst), sets);
        assert_eq!(lock(&mem.0).get(MASTER).cloned(), stored);
    }

    #[test]
    fn a_missing_entry_still_creates_the_master_key() {
        let mem = Mem::default();
        let v = vault(&mem, None);
        assert!(v.available());
        assert_eq!(mem.3.load(Ordering::SeqCst), 1);
        assert!(lock(&mem.0).get(MASTER).and_then(|s| key32(s)).is_some());
    }

    #[test]
    fn a_failing_legacy_read_does_not_overwrite_the_stored_legacy_key() {
        let key = [9u8; 32];
        let mem = Mem::default();
        lock(&mem.0).insert(LEGACY.into(), LegacyKey::Gcm(key).encode());
        mem.2.store(true, Ordering::SeqCst);
        let v = vault(&mem, Some(LegacyKey::Gcm([5; 32])));
        assert_eq!(v.unseal(&electron_win(key, "tg")), Err(UnsealError::Legacy));
        assert_eq!(mem.3.load(Ordering::SeqCst), 0);
        assert_eq!(lock(&mem.0).get(LEGACY).cloned(), Some(LegacyKey::Gcm(key).encode()));
        mem.2.store(false, Ordering::SeqCst);
        assert_eq!(v.unseal(&electron_win(key, "tg")).unwrap(), "tg");
        assert_eq!(mem.3.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn warnings_fire_once() {
        let v = vault(&Mem::default(), None);
        assert!(v.first_warning());
        assert!(!v.first_warning());
    }
}
