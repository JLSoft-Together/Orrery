use std::sync::{Arc, OnceLock};

use host_core::facade::{HostConfig, HostCore, ShellConfig};

use crate::dto::{HostConfigDto, WebBootDto};
use crate::effects::{MacEffectsBridge, UiEffectsCallback};
use crate::error::OrreryError;
use crate::monitor::{forward, MonitorObserver, MonitorTapFfi};
use crate::term::TermHubFfi;
use crate::ui::{HostUiCallback, MacUiBridge};
use crate::vm::VmHandleFfi;

#[derive(uniffi::Object)]
pub struct CoreHandle {
    core: Arc<HostCore>,
    hub: OnceLock<Arc<TermHubFfi>>,
}

pub fn host_config(cfg: &HostConfigDto) -> Result<HostConfig, OrreryError> {
    let shell = ShellConfig::from_env(&cfg.args).map_err(|reason| OrreryError::Config { reason })?;
    Ok(HostConfig { version: cfg.version.clone(), serve: shell.serve, data_dir: shell.data_dir, core_bin: shell.core_bin, port: shell.port, app_key: shell.key })
}

#[uniffi::export]
pub async fn core_prepare(cfg: HostConfigDto) -> Result<Arc<CoreHandle>, OrreryError> {
    let core = host_core::facade::prepare(host_config(&cfg)?)?;
    Ok(Arc::new(CoreHandle { core, hub: OnceLock::new() }))
}

#[uniffi::export]
impl CoreHandle {
    pub fn attach(&self, ui: Arc<dyn HostUiCallback>, fx: Arc<dyn UiEffectsCallback>) {
        host_core::facade::attach(&self.core, Arc::new(MacUiBridge::new(ui)), Arc::new(MacEffectsBridge::new(fx)));
    }

    pub fn boot(&self) -> Result<(), OrreryError> {
        host_core::facade::boot(&self.core).map_err(Into::into)
    }

    pub fn monitor_attach(&self, observer: Arc<dyn MonitorObserver>) -> Option<Arc<MonitorTapFfi>> {
        host_core::facade::monitor_attach(&self.core, forward(observer)).map(|(snapshot, guard)| Arc::new(MonitorTapFfi::new(snapshot, guard)))
    }

    pub fn monitor_send(&self, json: String, observer: Arc<dyn MonitorObserver>) -> Result<Option<String>, OrreryError> {
        host_core::facade::monitor_send(&self.core, &json, forward(observer)).map_err(|reason| OrreryError::Unavailable { reason })
    }

    pub fn term_hub(&self) -> Arc<TermHubFfi> {
        self.hub.get_or_init(|| Arc::new(TermHubFfi::new(host_core::facade::term_hub(&self.core)))).clone()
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
