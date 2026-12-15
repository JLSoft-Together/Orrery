use std::sync::Arc;

use host_core::facade::{HostConfig, HostCore, ShellConfig};

use crate::dto::{HostConfigDto, WebBootDto};
use crate::effects::{MacEffectsBridge, UiEffectsCallback};
use crate::error::OrreryError;
use crate::ui::{HostUiCallback, MacUiBridge};
use crate::vm::VmHandleFfi;

#[derive(uniffi::Object)]
pub struct CoreHandle {
    core: Arc<HostCore>,
}

pub fn host_config(cfg: &HostConfigDto) -> Result<HostConfig, OrreryError> {
    let shell = ShellConfig::from_env(&cfg.args).map_err(|reason| OrreryError::Config { reason })?;
    Ok(HostConfig { version: cfg.version.clone(), serve: shell.serve, data_dir: shell.data_dir, core_bin: shell.core_bin, port: shell.port, app_key: shell.key })
}

#[uniffi::export]
pub async fn core_prepare(cfg: HostConfigDto) -> Result<Arc<CoreHandle>, OrreryError> {
    let core = host_core::facade::prepare(host_config(&cfg)?)?;
    Ok(Arc::new(CoreHandle { core }))
}

#[uniffi::export]
impl CoreHandle {
    pub fn attach(&self, ui: Arc<dyn HostUiCallback>, fx: Arc<dyn UiEffectsCallback>) {
        host_core::facade::attach(&self.core, Arc::new(MacUiBridge::new(ui)), Arc::new(MacEffectsBridge::new(fx)));
    }

    pub fn shutdown(&self) {
        host_core::facade::shutdown(&self.core);
    }

    pub fn web_boot(&self, slot: String) -> Option<WebBootDto> {
        host_core::facade::web_boot(&self.core, &slot).map(Into::into)
    }

    pub fn vm(&self) -> Arc<VmHandleFfi> {
        Arc::new(VmHandleFfi::new(host_core::facade::vm(&self.core)))
    }

    pub fn data_dir(&self) -> String {
        self.core.data_dir.to_string_lossy().into_owned()
    }
}
