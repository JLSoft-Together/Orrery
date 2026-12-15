use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, KeyIvInit};
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use sha1_v10::Sha1;

use crate::sync::lock;

pub const PREFIX: &str = "o1:";
pub const MASTER: &str = "safe-storage-key";
pub const LEGACY: &str = "electron-safe-storage-key";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecretsError;

pub trait Secrets: Send + Sync {
    fn get(&self, name: &str) -> Result<Option<String>, SecretsError>;
    fn set(&self, name: &str, value: &str) -> bool;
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
    Box::new(crate::secret_store::shared())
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
    electron: Mutex<Option<LegacyKey>>,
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
        Vault { secrets, legacy, master: Mutex::new(None), old: Mutex::new(None), electron: Mutex::new(None), warned: AtomicBool::new(false), read_logged: AtomicBool::new(false) }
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
                return self.electron();
            }
        };
        let key = match key {
            Some(k) => k,
            None => {
                let k = self.electron()?;
                self.secrets.set(LEGACY, &k.encode());
                k
            }
        };
        *cached = Some(key);
        Some(key)
    }

    fn electron(&self) -> Option<LegacyKey> {
        let mut slot = lock(&self.electron);
        if slot.is_none() {
            *slot = (self.legacy)();
        }
        *slot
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

impl crate::hosts::Keychain for Vault {
    fn available(&self) -> bool {
        Vault::available(self)
    }

    fn seal(&self, plain: &str) -> Option<String> {
        Vault::seal(self, plain)
    }

    fn unseal(&self, sealed: &str) -> Result<String, crate::hosts::Unseal> {
        Vault::unseal(self, sealed).map_err(|e| if e == UnsealError::Legacy { crate::hosts::Unseal::Legacy } else { crate::hosts::Unseal::Failed })
    }

    fn first_warning(&self) -> bool {
        Vault::first_warning(self)
    }
}

#[cfg(test)]
#[path = "vault_tests.rs"]
mod tests;
