use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use host_core::facade::{HostConfig, HostCore, KeychainScope, ShellConfig};

use crate::cancel::CancelToken;
use crate::dto::{HostConfigDto, WebBootDto};
use crate::effects::{MacEffectsBridge, UiEffectsCallback};
use crate::error::OrreryError;
use crate::event_tap::{ChannelEventCallback, EventTap};
use crate::shell::BoundsDto;
use crate::monitor::{forward, MonitorObserver, MonitorTapFfi};
use crate::term::TermHubFfi;
use crate::ui::{HostUiCallback, MacUiBridge};
use crate::vm::VmHandleFfi;

#[uniffi::export(with_foreign)]
pub trait QuitAnswerCallback: Send + Sync {
    fn on_answer(&self, ok: bool);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum KeychainDto {
    Memory,
    Isolated,
    Real,
}

impl From<KeychainDto> for KeychainScope {
    fn from(k: KeychainDto) -> Self {
        match k {
            KeychainDto::Memory => KeychainScope::Memory,
            KeychainDto::Isolated => KeychainScope::Isolated,
            KeychainDto::Real => KeychainScope::Real,
        }
    }
}

#[derive(uniffi::Object)]
pub struct CoreHandle {
    core: Arc<HostCore>,
    hub: OnceLock<Arc<TermHubFfi>>,
    tap: Arc<EventTap>,
}

impl CoreHandle {
    pub(crate) fn host(&self) -> &Arc<HostCore> {
        &self.core
    }
}

pub fn host_config(cfg: &HostConfigDto) -> Result<HostConfig, OrreryError> {
    let shell = ShellConfig::from_env(&cfg.args).map_err(|reason| OrreryError::Config { reason })?;
    Ok(HostConfig { version: cfg.version.clone(), serve: shell.serve, data_dir: shell.data_dir, core_bin: shell.core_bin, port: shell.port, app_key: shell.key })
}

#[uniffi::export]
pub async fn core_prepare(cfg: HostConfigDto) -> Result<Arc<CoreHandle>, OrreryError> {
    let core = host_core::facade::prepare_secured(host_config(&cfg)?, KeychainScope::Memory, None)?;
    Ok(Arc::new(CoreHandle { core, hub: OnceLock::new(), tap: Arc::new(EventTap::default()) }))
}

#[uniffi::export]
pub async fn core_prepare_env(cfg: HostConfigDto, env: HashMap<String, String>, inherit: bool, keychain: KeychainDto) -> Result<Arc<CoreHandle>, OrreryError> {
    let get = |k: &str| env.get(k).cloned().or_else(|| if inherit { std::env::var(k).ok() } else { None });
    let hc = host_core::facade::config_from(&cfg.version, &cfg.args, &get).map_err(|reason| OrreryError::Config { reason })?;
    if inherit {
        let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(std::path::Path::to_path_buf));
        host_core::facade::apply_layout_env(&hc, exe.as_deref());
    }
    let core = host_core::facade::prepare_secured(hc, keychain.into(), get("CCM_KEYRING_SERVICE").as_deref())?;
    Ok(Arc::new(CoreHandle { core, hub: OnceLock::new(), tap: Arc::new(EventTap::default()) }))
}

impl CoreHandle {
    pub(crate) fn dispatch_checked(&self, page: &str, channel: &str, args_json: &str, cancel: Option<&CancelToken>) -> Result<String, OrreryError> {
        if cancel.is_some_and(CancelToken::flag) {
            return Err(api_error("cancelled", None));
        }
        let args: serde_json::Value = serde_json::from_str(args_json).map_err(|e| api_error("invalid", Some(format!("args: {e}"))))?;
        let list = match args {
            serde_json::Value::Array(a) => a,
            serde_json::Value::Null => Vec::new(),
            other => vec![other],
        };
        let out = host_core::facade::ipc_dispatch(&self.core, page, channel, &list).map_err(|reason| match host_core::facade::api_failure(&reason) {
            Some(f) => OrreryError::Api { code: f.code, detail: f.detail },
            None => OrreryError::Unavailable { reason },
        })?;
        Ok(out.to_string())
    }
}

fn api_error(code: &str, detail: Option<String>) -> OrreryError {
    OrreryError::Api { code: code.to_owned(), detail }
}

#[uniffi::export]
impl CoreHandle {
    pub fn attach(&self, ui: Arc<dyn HostUiCallback>, fx: Arc<dyn UiEffectsCallback>) {
        host_core::facade::attach(&self.core, Arc::new(MacUiBridge::with_tap(ui, self.tap.clone())), Arc::new(MacEffectsBridge::new(fx)));
        host_core::facade::install_preview_ipc(&self.core);
    }

    pub fn channel_events_listen(&self, names: Vec<String>, cb: Arc<dyn ChannelEventCallback>) {
        self.tap.set(names, cb);
    }

    pub fn channel_events_clear(&self) {
        self.tap.clear();
    }

    pub fn boot(&self) -> Result<(), OrreryError> {
        host_core::facade::boot(&self.core).map_err(Into::into)
    }

    pub fn boot_with(&self, desk: bool, mcp: bool) -> Result<(), OrreryError> {
        host_core::facade::boot_with(&self.core, host_core::facade::BootOptions { desk, mcp }).map_err(Into::into)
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

    pub fn confirm_quit(&self, cb: Arc<dyn QuitAnswerCallback>) -> bool {
        self.core.confirm_quit(move |ok| cb.on_answer(ok))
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

    pub fn ipc_dispatch(&self, page: String, channel: String, args_json: String) -> Result<String, OrreryError> {
        self.dispatch_checked(&page, &channel, &args_json, None)
    }

    pub fn ipc_dispatch_cancel(&self, page: String, channel: String, args_json: String, cancel: Option<Arc<CancelToken>>) -> Result<String, OrreryError> {
        self.dispatch_checked(&page, &channel, &args_json, cancel.as_deref())
    }

    pub fn set_look_bounds(&self, bounds: BoundsDto) {
        host_core::facade::set_look_bounds(&self.core, bounds.into());
    }

    pub fn look_bounds(&self) -> Option<BoundsDto> {
        host_core::facade::look_bounds(&self.core).as_ref().map(BoundsDto::from)
    }

    pub fn notice_reply(&self, pane_key: String, item_id: String, stamp: String, text: String) -> Result<(), OrreryError> {
        let ev = host_core::facade::NoticeReplyEvent { pane_key, item_id, stamp, text };
        host_core::facade::notice_reply(&self.core, &ev).map_err(|reason| OrreryError::Unavailable { reason })
    }

    pub fn toast_dismiss(&self, id: String) {
        host_core::facade::toast_dismiss(&self.core, &id);
    }

    pub fn toast_hold(&self, id: String, on: bool) {
        host_core::facade::toast_hold(&self.core, &id, on);
    }

    pub fn toast_act(&self, id: String, action: String) {
        host_core::facade::toast_act(&self.core, &id, &action);
    }

    pub fn notice_action(&self, action_id: String) -> bool {
        host_core::facade::notice_action(&self.core, &action_id)
    }

    pub fn data_dir(&self) -> String {
        self.core.data_dir.to_string_lossy().into_owned()
    }
}
