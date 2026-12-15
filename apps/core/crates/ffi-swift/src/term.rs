use std::collections::HashMap;
use std::sync::Arc;

use host_core::facade::{TermEvent, TermHub, TermOpen, TermPane};

use crate::error::OrreryError;

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TermOpenDto {
    Attach { id: String, view: bool },
    Shell { cwd: Option<String> },
    Agent { preset: String, cwd: Option<String>, model: Option<String> },
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TermEventDto {
    Ready { id: String, pid: u32, cwd: String, replay: bool },
    Data { bytes: Vec<u8> },
    Exit { code: i64 },
    Gone,
    Error { message: String },
    Closed,
}

impl From<TermOpenDto> for TermOpen {
    fn from(d: TermOpenDto) -> Self {
        match d {
            TermOpenDto::Attach { id, view } => TermOpen::Attach { id, view },
            TermOpenDto::Shell { cwd } => TermOpen::Shell { cwd },
            TermOpenDto::Agent { preset, cwd, model } => TermOpen::Agent { preset, cwd, model },
        }
    }
}

impl From<TermEvent> for TermEventDto {
    fn from(e: TermEvent) -> Self {
        match e {
            TermEvent::Ready { id, pid, cwd, replay } => TermEventDto::Ready { id, pid, cwd, replay },
            TermEvent::Data(bytes) => TermEventDto::Data { bytes },
            TermEvent::Exit { code } => TermEventDto::Exit { code },
            TermEvent::Gone => TermEventDto::Gone,
            TermEvent::Error(message) => TermEventDto::Error { message },
            TermEvent::Closed => TermEventDto::Closed,
        }
    }
}

#[uniffi::export(with_foreign)]
pub trait TermSinkCallback: Send + Sync {
    fn on_event(&self, event: TermEventDto);
}

#[derive(uniffi::Object)]
pub struct TermHubFfi {
    hub: Arc<TermHub>,
}

impl TermHubFfi {
    pub fn new(hub: Arc<TermHub>) -> TermHubFfi {
        TermHubFfi { hub }
    }
}

#[uniffi::export]
impl TermHubFfi {
    pub fn open(&self, what: TermOpenDto, cols: u16, rows: u16, sink: Arc<dyn TermSinkCallback>) -> Result<Arc<TermPaneFfi>, OrreryError> {
        let pane = self.hub.open(&what.into(), cols, rows, Arc::new(move |ev| sink.on_event(ev.into()))).map_err(|reason| OrreryError::Unavailable { reason })?;
        Ok(Arc::new(TermPaneFfi { pane }))
    }

    pub fn owners(&self, pids: Vec<u32>) -> HashMap<u32, String> {
        self.hub.owners(&pids)
    }
}

#[derive(uniffi::Object)]
pub struct TermPaneFfi {
    pane: TermPane,
}

#[uniffi::export]
impl TermPaneFfi {
    pub fn input(&self, bytes: Vec<u8>) -> bool {
        self.pane.input(&bytes)
    }

    pub fn resize(&self, cols: u16, rows: u16) {
        self.pane.resize(cols, rows);
    }

    pub fn detach(&self) {
        self.pane.detach();
    }

    pub fn kill(&self) {
        self.pane.kill();
    }
}
