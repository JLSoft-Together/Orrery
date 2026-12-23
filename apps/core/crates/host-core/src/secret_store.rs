use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use zeroize::Zeroizing;

use crate::remote::keys::{self, KeyStore, OsKeyring, Read};
use crate::sync::lock;
use crate::vault::{self, FileSecrets, Secrets, SecretsError};

pub const BUNDLE: &str = "orrery-secrets";

pub const BUNDLED: [&str; 8] = [vault::MASTER, vault::LEGACY, keys::NOISE_SECRET, keys::RELAY_SECRET, keys::SIGN_SECRET, keys::VAPID_SECRET, keys::FCM_MASTER_SECRET, keys::CF_TOKEN_SECRET];

type Map = BTreeMap<String, Zeroizing<String>>;

pub type Clock = Box<dyn Fn() -> Instant + Send + Sync>;

pub const RETRY_AFTER: Duration = Duration::from_secs(60);

pub struct SecretStore {
    backend: Box<dyn KeyStore>,
    cache: Mutex<Option<Map>>,
    stale: Mutex<Vec<String>>,
    clock: Clock,
    failed_at: Mutex<Option<Instant>>,
    corrupt_logged: AtomicBool,
    keep_old: bool,
}

fn bundled(name: &str) -> bool {
    BUNDLED.contains(&name)
}

fn encode(map: &Map) -> Option<Zeroizing<String>> {
    let plain: BTreeMap<&str, &str> = map.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    serde_json::to_string(&plain).ok().map(Zeroizing::new)
}

fn decode(text: &str) -> Option<Map> {
    let raw: BTreeMap<String, String> = serde_json::from_str(text).ok()?;
    Some(raw.into_iter().map(|(k, v)| (k, Zeroizing::new(v))).collect())
}

impl SecretStore {
    pub fn new(backend: Box<dyn KeyStore>) -> SecretStore {
        SecretStore::with_clock(backend, Box::new(Instant::now))
    }

    pub fn with_clock(backend: Box<dyn KeyStore>, clock: Clock) -> SecretStore {
        SecretStore { backend, cache: Mutex::new(None), stale: Mutex::new(Vec::new()), clock, failed_at: Mutex::new(None), corrupt_logged: AtomicBool::new(false), keep_old: false }
    }

    pub fn keeping_old_items(mut self) -> SecretStore {
        self.keep_old = true;
        self
    }

    fn ensure(&self, slot: &mut Option<Map>) {
        if slot.is_some() {
            return;
        }
        let now = (self.clock)();
        let mut failed = lock(&self.failed_at);
        if failed.is_some_and(|t| now.saturating_duration_since(t) < RETRY_AFTER) {
            return;
        }
        *slot = self.load();
        *failed = if slot.is_none() { Some(now) } else { None };
    }

    fn load(&self) -> Option<Map> {
        match self.backend.read(BUNDLE) {
            Read::Found(text) => {
                let map = decode(&text);
                if map.is_none() && !self.corrupt_logged.swap(true, Ordering::SeqCst) {
                    eprintln!("[shell] keychain item {BUNDLE} is not valid, keeping it and skipping this operation");
                }
                map
            }
            Read::Failed => None,
            Read::Missing => self.migrate(),
        }
    }

    fn migrate(&self) -> Option<Map> {
        let mut map = Map::new();
        for name in BUNDLED {
            match self.backend.read(name) {
                Read::Found(v) => {
                    map.insert(name.to_owned(), v);
                }
                Read::Missing => {}
                Read::Failed => return None,
            }
        }
        if map.is_empty() {
            return Some(map);
        }
        let old: Vec<String> = map.keys().cloned().collect();
        if self.save(&map) {
            if !self.keep_old {
                self.forget(&old);
            }
        } else if !self.keep_old {
            *lock(&self.stale) = old;
        }
        Some(map)
    }

    fn save(&self, map: &Map) -> bool {
        let Some(text) = encode(map) else { return false };
        if !self.backend.write(BUNDLE, &text) {
            return false;
        }
        match self.backend.read(BUNDLE) {
            Read::Found(back) => back.as_str() == text.as_str(),
            _ => false,
        }
    }

    fn forget(&self, names: &[String]) {
        for name in names {
            let _ = self.backend.delete(name);
        }
    }

    pub fn fetch(&self, name: &str) -> Read {
        if !bundled(name) {
            return self.backend.read(name);
        }
        let mut slot = lock(&self.cache);
        self.ensure(&mut slot);
        match slot.as_ref() {
            None => Read::Failed,
            Some(map) => map.get(name).map_or(Read::Missing, |v| Read::Found(v.clone())),
        }
    }

    pub fn put(&self, name: &str, value: Option<&str>) -> bool {
        if !bundled(name) {
            return match value {
                Some(v) => self.backend.write(name, v),
                None => self.backend.delete(name),
            };
        }
        let mut slot = lock(&self.cache);
        self.ensure(&mut slot);
        let Some(map) = slot.as_mut() else { return false };
        if map.get(name).map(|v| v.as_str()) == value {
            self.drop_removed(name, value);
            return true;
        }
        let mut next = map.clone();
        match value {
            Some(v) => next.insert(name.to_owned(), Zeroizing::new(v.to_owned())),
            None => next.remove(name),
        };
        if !self.save(&next) {
            return false;
        }
        *map = next;
        let old = std::mem::take(&mut *lock(&self.stale));
        self.forget(&old);
        self.drop_removed(name, value);
        true
    }

    fn drop_removed(&self, name: &str, value: Option<&str>) {
        if self.keep_old && value.is_none() {
            let _ = self.backend.delete(name);
        }
    }
}

impl KeyStore for Arc<SecretStore> {
    fn read(&self, name: &str) -> Read {
        self.fetch(name)
    }

    fn write(&self, name: &str, value: &str) -> bool {
        self.put(name, Some(value))
    }

    fn delete(&self, name: &str) -> bool {
        self.put(name, None)
    }
}

impl Secrets for Arc<SecretStore> {
    fn get(&self, name: &str) -> Result<Option<String>, SecretsError> {
        match self.fetch(name) {
            Read::Found(v) => Ok(Some(v.as_str().to_owned())),
            Read::Missing => Ok(None),
            Read::Failed => Err(SecretsError),
        }
    }

    fn set(&self, name: &str, value: &str) -> bool {
        self.put(name, Some(value))
    }
}

#[derive(Default)]
pub struct MemStore(Mutex<Map>);

impl KeyStore for MemStore {
    fn read(&self, name: &str) -> Read {
        lock(&self.0).get(name).map_or(Read::Missing, |v| Read::Found(v.clone()))
    }

    fn write(&self, name: &str, value: &str) -> bool {
        lock(&self.0).insert(name.to_owned(), Zeroizing::new(value.to_owned()));
        true
    }

    fn delete(&self, name: &str) -> bool {
        lock(&self.0).remove(name);
        true
    }
}

static MEMORY: AtomicBool = AtomicBool::new(false);

pub fn keep_in_memory() {
    MEMORY.store(true, Ordering::SeqCst);
}

fn backend() -> Box<dyn KeyStore> {
    if MEMORY.load(Ordering::SeqCst) {
        return Box::new(MemStore::default());
    }
    match vault::e2e_file_store() {
        Some(path) => Box::new(FileSecrets::new(path)),
        None => Box::new(OsKeyring { service: crate::legacy::keyring_service() }),
    }
}

pub fn shared() -> Arc<SecretStore> {
    static SHARED: OnceLock<Arc<SecretStore>> = OnceLock::new();
    SHARED.get_or_init(|| Arc::new(SecretStore::new(backend()).keeping_old_items())).clone()
}

#[cfg(test)]
#[path = "secret_store_tests.rs"]
mod tests;
