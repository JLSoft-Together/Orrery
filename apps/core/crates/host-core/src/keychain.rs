use std::sync::Arc;

use crate::channel::KEYRING_SERVICE;
use crate::core::HostCore;
use crate::hosts::{HostBridge, Keychain};
use crate::vault::{LegacySource, Secrets, Vault};

pub const DEV_SERVICE: &str = "Orrery Dev";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeychainScope {
    Memory,
    Isolated,
    Real,
}

pub struct VaultBridge {
    vault: Vault,
}

impl VaultBridge {
    pub fn new(secrets: Box<dyn Secrets>, legacy: LegacySource) -> VaultBridge {
        VaultBridge { vault: Vault::new(secrets, legacy) }
    }
}

impl HostBridge for VaultBridge {
    fn keychain(&self) -> Option<&dyn Keychain> {
        Some(&self.vault)
    }
}

pub fn install(core: &HostCore, secrets: Box<dyn Secrets>, legacy: LegacySource) {
    core.set_bridge(Arc::new(VaultBridge::new(secrets, legacy)));
}

pub fn isolated_service(asked: Option<&str>) -> String {
    asked.map(str::trim).filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case(KEYRING_SERVICE)).unwrap_or(DEV_SERVICE).to_owned()
}

pub fn claim(scope: KeychainScope, service: Option<&str>) {
    if scope == KeychainScope::Real {
        return;
    }
    crate::legacy::isolate_keyring(&isolated_service(service));
    if scope == KeychainScope::Memory {
        crate::secret_store::keep_in_memory();
    }
}

pub fn install_os(core: &HostCore, scope: KeychainScope) {
    let legacy: LegacySource = match scope {
        KeychainScope::Memory => Box::new(|| None),
        KeychainScope::Isolated | KeychainScope::Real => crate::legacy::source(),
    };
    install(core, crate::vault::secrets(), legacy);
}

#[cfg(test)]
#[path = "keychain_tests.rs"]
mod tests;
