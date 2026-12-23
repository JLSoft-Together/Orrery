use std::path::PathBuf;
use std::sync::Arc;

use host_core::facade::{CtlEvent, HelloReply, Instance, InstanceOptions, InstanceStart};

use crate::error::OrreryError;
use crate::handle::CoreHandle;

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct InstanceRequestDto {
    pub data_dir: Option<String>,
    pub channel: String,
    pub version: String,
    pub args: Vec<String>,
    pub legacy_running: bool,
    pub hold_legacy_socket: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum InstanceKindDto {
    Owner,
    Done,
    Declined,
    NotResponding,
    LegacyRunning,
    InUse,
}

#[derive(uniffi::Record)]
pub struct InstanceStartDto {
    pub kind: InstanceKindDto,
    pub instance: Option<Arc<InstanceFfi>>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum CtlEventDto {
    Show,
    Link { url: String },
    Quit,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PeerHelloDto {
    pub channel: String,
    pub version: String,
    pub pid: u32,
}

#[uniffi::export(with_foreign)]
pub trait InstanceAskCallback: Send + Sync {
    fn ask_quit(&self, peer: PeerHelloDto) -> bool;
}

#[uniffi::export(with_foreign)]
pub trait InstanceEventCallback: Send + Sync {
    fn on_event(&self, event: CtlEventDto);
}

impl From<CtlEvent> for CtlEventDto {
    fn from(e: CtlEvent) -> Self {
        match e {
            CtlEvent::Show => CtlEventDto::Show,
            CtlEvent::Link(url) => CtlEventDto::Link { url },
            CtlEvent::Quit => CtlEventDto::Quit,
        }
    }
}

impl From<&HelloReply> for PeerHelloDto {
    fn from(h: &HelloReply) -> Self {
        PeerHelloDto { channel: h.channel.clone(), version: h.version.clone(), pid: h.pid }
    }
}

#[derive(uniffi::Object)]
pub struct InstanceFfi {
    inner: Instance,
}

#[uniffi::export]
pub fn instance_acquire(req: InstanceRequestDto, ask: Arc<dyn InstanceAskCallback>) -> Result<InstanceStartDto, OrreryError> {
    let mut opts = InstanceOptions::from_env(req.data_dir.map(PathBuf::from), &req.channel, &req.version, req.args, req.legacy_running)
        .map_err(|reason| OrreryError::Config { reason })?;
    if !req.hold_legacy_socket {
        opts.compat_socket = None;
    }
    let ask_quit = |h: &HelloReply| ask.ask_quit(h.into());
    let start = host_core::facade::instance_acquire(&opts, &ask_quit).map_err(|e| OrreryError::Start { reason: format!("instance: {e}") })?;
    let (kind, instance) = match start {
        InstanceStart::Owner(inner) => (InstanceKindDto::Owner, Some(Arc::new(InstanceFfi { inner: *inner }))),
        InstanceStart::Done => (InstanceKindDto::Done, None),
        InstanceStart::Declined => (InstanceKindDto::Declined, None),
        InstanceStart::NotResponding => (InstanceKindDto::NotResponding, None),
        InstanceStart::LegacyRunning => (InstanceKindDto::LegacyRunning, None),
        InstanceStart::InUse => (InstanceKindDto::InUse, None),
    };
    Ok(InstanceStartDto { kind, instance })
}

#[uniffi::export]
impl InstanceFfi {
    pub fn data_dir(&self) -> String {
        self.inner.data_dir().to_string_lossy().into_owned()
    }

    pub fn publish(&self, core: Arc<CoreHandle>, events: Arc<dyn InstanceEventCallback>) -> Result<(), OrreryError> {
        let sink = Arc::new(move |e: CtlEvent| events.on_event(e.into()));
        self.inner.publish(core.host(), sink).map_err(|e| OrreryError::Start { reason: format!("instance ctl: {e}") })
    }

    pub fn is_published(&self) -> bool {
        self.inner.is_published()
    }

    pub fn compat_held(&self) -> bool {
        self.inner.compat_held()
    }

    pub fn release(&self) {
        self.inner.release();
    }
}
