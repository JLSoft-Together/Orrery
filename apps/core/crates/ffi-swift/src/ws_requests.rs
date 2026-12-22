use std::sync::Arc;

use host_core::facade::{OpenRequest, PaneKind, PaneRequest, PaneRequests};

use crate::handle::CoreHandle;

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum PaneKindDto {
    Term,
    File,
    Changes,
    Log,
    Run,
    Browser,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PaneOpenDto {
    pub key: String,
    pub kind: PaneKindDto,
    pub preset: String,
    pub cwd: Option<String>,
    pub resume: Option<String>,
    pub ticket: Option<String>,
    pub path: Option<String>,
    pub line: Option<u32>,
    pub tab: Option<String>,
    pub reveal: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum PaneRequestDto {
    Open { open: PaneOpenDto },
    Close { key: String, confirm: bool },
    Rename { key: String, name: String },
    Move { key: String, tab: String },
    Show { key: String, path: Option<String>, line: Option<u32>, focus: bool },
    Wake { key: String },
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PaneRequestsDto {
    pub seq: u64,
    pub items: Vec<PaneRequestDto>,
}

impl From<PaneKind> for PaneKindDto {
    fn from(k: PaneKind) -> Self {
        match k {
            PaneKind::Term => PaneKindDto::Term,
            PaneKind::File => PaneKindDto::File,
            PaneKind::Changes => PaneKindDto::Changes,
            PaneKind::Log => PaneKindDto::Log,
            PaneKind::Run => PaneKindDto::Run,
            PaneKind::Browser => PaneKindDto::Browser,
        }
    }
}

impl From<OpenRequest> for PaneOpenDto {
    fn from(o: OpenRequest) -> Self {
        PaneOpenDto { key: o.key, kind: o.kind.into(), preset: o.preset, cwd: o.cwd, resume: o.resume, ticket: o.ticket, path: o.path, line: o.line, tab: o.tab, reveal: o.reveal }
    }
}

impl From<PaneRequest> for PaneRequestDto {
    fn from(r: PaneRequest) -> Self {
        match r {
            PaneRequest::Open(o) => PaneRequestDto::Open { open: o.into() },
            PaneRequest::Close { key, confirm } => PaneRequestDto::Close { key, confirm },
            PaneRequest::Rename { key, name } => PaneRequestDto::Rename { key, name },
            PaneRequest::Move { key, tab } => PaneRequestDto::Move { key, tab },
            PaneRequest::Show { key, path, line, focus } => PaneRequestDto::Show { key, path, line, focus },
            PaneRequest::Wake { key } => PaneRequestDto::Wake { key },
        }
    }
}

impl From<PaneRequests> for PaneRequestsDto {
    fn from(b: PaneRequests) -> Self {
        PaneRequestsDto { seq: b.seq, items: b.items.into_iter().map(Into::into).collect() }
    }
}

#[uniffi::export]
pub fn ws_take_requests(core: Arc<CoreHandle>) -> PaneRequestsDto {
    host_core::facade::ws_take_requests(core.host()).into()
}
