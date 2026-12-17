use std::sync::Arc;

use host_core::facade::HostCore;
use host_core::hosts::{HostBridge, Keychain};
use host_core::vault::{LegacySource, Secrets, Vault};

pub struct WinBridge {
    vault: Vault,
}

impl WinBridge {
    pub fn new(secrets: Box<dyn Secrets>, legacy: LegacySource) -> WinBridge {
        WinBridge { vault: Vault::new(secrets, legacy) }
    }
}

impl HostBridge for WinBridge {
    fn keychain(&self) -> Option<&dyn Keychain> {
        Some(&self.vault)
    }
}

pub fn install(core: &HostCore, secrets: Box<dyn Secrets>, legacy: LegacySource) {
    core.set_bridge(Arc::new(WinBridge::new(secrets, legacy)));
}

pub fn install_os(core: &HostCore) {
    install(core, host_core::vault::secrets(), host_core::legacy::source());
}
