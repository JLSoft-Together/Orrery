use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

pub const PORT: &str = "4437";
pub const DATA_FOLDER: &str = "ccm-native-win-dev";
pub const KEYRING: &str = "Orrery Win Dev";
pub const RESERVED: [&str; 3] = ["4317", "4419", "4427"];

pub const REAL_PORT: &str = "4317";
pub const REAL_DATA_FOLDER: &str = "ccm";
pub const REAL_KEYRING: &str = "Orrery";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Identity {
    Dev,
    Real,
}

pub fn identity_for(release: bool, e2e: bool) -> Identity {
    if release && !e2e { Identity::Real } else { Identity::Dev }
}

static REAL: AtomicBool = AtomicBool::new(false);

pub fn claim(id: Identity) {
    REAL.store(id == Identity::Real, Ordering::SeqCst);
}

pub fn current() -> Identity {
    if REAL.load(Ordering::SeqCst) { Identity::Real } else { Identity::Dev }
}

pub fn is_release() -> bool {
    !cfg!(debug_assertions)
}

type Get<'a> = &'a dyn Fn(&str) -> Option<String>;

fn filled(get: Get, key: &str) -> Option<String> {
    get(key).filter(|v| !v.trim().is_empty())
}

pub fn app_support() -> PathBuf {
    dirs::data_dir().unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join("Library").join("Application Support"))
}

pub fn real_data_dir(get: Get) -> PathBuf {
    let home = || {
        let keys = if cfg!(windows) { ["USERPROFILE", "HOME"] } else { ["HOME", "USERPROFILE"] };
        keys.iter().find_map(|k| filled(get, k)).map(PathBuf::from).unwrap_or_default()
    };
    let base = if cfg!(windows) {
        filled(get, "LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| home().join("AppData").join("Local"))
    } else {
        home().join("Library").join("Application Support")
    };
    base.join(REAL_DATA_FOLDER)
}

pub fn defaults(id: Identity, get: Get, dev_base: &Path) -> Vec<(&'static str, String)> {
    let real = id == Identity::Real;
    let mut out = Vec::new();
    if filled(get, "CCM_DATA_DIR").is_none() {
        let dir = if real { real_data_dir(get) } else { dev_base.join(DATA_FOLDER) };
        out.push(("CCM_DATA_DIR", dir.to_string_lossy().into_owned()));
    }
    let asked = filled(get, "CCM_PORT");
    if asked.as_deref().is_none_or(|p| !real && RESERVED.contains(&p.trim())) {
        out.push(("CCM_PORT", if real { REAL_PORT } else { PORT }.to_owned()));
    }
    if filled(get, "CCM_KEYRING_SERVICE").is_none() {
        out.push(("CCM_KEYRING_SERVICE", if real { REAL_KEYRING } else { KEYRING }.to_owned()));
    }
    out
}

pub fn resolve(id: Identity, get: Get, dev_base: &Path, key: &str) -> Option<String> {
    defaults(id, get, dev_base).into_iter().find(|(k, _)| *k == key).map(|(_, v)| v).or_else(|| get(key))
}

pub fn lookup(key: &str) -> Option<String> {
    resolve(current(), &|k| std::env::var(k).ok(), &app_support(), key)
}

pub fn data_dir() -> PathBuf {
    lookup("CCM_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| app_support().join(DATA_FOLDER))
}

pub fn must_shield(id: Identity, release: bool) -> bool {
    release && id == Identity::Dev
}

pub fn shield(id: Identity, release: bool, get: Get, dev_base: &Path, key: &str) -> Option<String> {
    if must_shield(id, release) { resolve(id, get, dev_base, key) } else { get(key) }
}

pub fn shield_keyring(id: Identity, release: bool, get: Get) -> Option<String> {
    must_shield(id, release).then(|| filled(get, "CCM_KEYRING_SERVICE").filter(|s| s.trim() != REAL_KEYRING).unwrap_or_else(|| KEYRING.to_owned()))
}

pub fn may_register(id: Identity, release: bool, get: Get) -> bool {
    !release || (id == Identity::Real && filled(get, "CCM_DATA_DIR").is_none())
}

#[cfg(test)]
mod tests;
