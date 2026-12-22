use std::collections::HashMap;
use std::sync::Arc;

use crate::hot;
use host_core::facade::{Bookmark, CmdEntry, FinishedCommand, MarksDelta, MenuChoices, TermEvent, TermHub, TermMenuItem, TermOpen, TermPane, Toggle};

use crate::error::OrreryError;

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TermOpenDto {
    Attach { id: String, view: bool },
    Shell { cwd: Option<String> },
    Agent { preset: String, cwd: Option<String>, model: Option<String> },
    AgentResume { preset: String, cwd: Option<String>, model: Option<String>, resume: String },
    Ticket { preset: String, cwd: Option<String>, resume: Option<String>, ticket: String },
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct FinishedCommandDto {
    pub id: u64,
    pub trusted: bool,
    pub command: String,
    pub exit_code: i64,
    pub elapsed_ms: u64,
    pub ended_at: u64,
    pub line: i64,
    pub hash: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct BookmarkDto {
    pub id: u64,
    pub kind: String,
    pub line: i64,
    pub detail: String,
    pub hash: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct CmdEntryDto {
    pub cmd: String,
    pub code: i64,
    pub ms: u64,
    pub at: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct MarksDto {
    pub finished: Vec<FinishedCommandDto>,
    pub dropped: Vec<u64>,
    pub running: Option<u64>,
    pub running_changed: bool,
    pub bookmarks: Vec<BookmarkDto>,
    pub bookmarks_dropped: Vec<u64>,
    pub history: Vec<CmdEntryDto>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct MenuItemDto {
    pub index: u32,
    pub label: String,
    pub row: u32,
    pub selected: bool,
    pub is_other: bool,
    pub is_submit: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct MenuChoicesDto {
    pub owner: String,
    pub kind: String,
    pub agent: String,
    pub question: String,
    pub numbered: bool,
    pub since_ms: u64,
    pub items: Vec<MenuItemDto>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct BookmarkToggleDto {
    pub added: Option<u64>,
    pub removed: Option<u64>,
}

impl From<&FinishedCommand> for FinishedCommandDto {
    fn from(c: &FinishedCommand) -> Self {
        FinishedCommandDto { id: c.id, trusted: c.trusted, command: c.command.clone(), exit_code: c.exit_code, elapsed_ms: c.elapsed_ms, ended_at: c.ended_at, line: c.line, hash: c.hash }
    }
}

impl From<&Bookmark> for BookmarkDto {
    fn from(b: &Bookmark) -> Self {
        BookmarkDto { id: b.id, kind: b.kind.as_str().to_owned(), line: b.line, detail: b.detail.clone(), hash: b.hash }
    }
}

impl From<&CmdEntry> for CmdEntryDto {
    fn from(e: &CmdEntry) -> Self {
        CmdEntryDto { cmd: e.cmd.clone(), code: e.code, ms: e.ms, at: e.at }
    }
}

impl From<MarksDelta> for MarksDto {
    fn from(d: MarksDelta) -> Self {
        MarksDto {
            finished: d.finished.iter().map(FinishedCommandDto::from).collect(),
            dropped: d.dropped,
            running: d.running,
            running_changed: d.running_changed,
            bookmarks: d.bookmarks.iter().map(BookmarkDto::from).collect(),
            bookmarks_dropped: d.bookmarks_dropped,
            history: d.history.iter().map(CmdEntryDto::from).collect(),
        }
    }
}

impl From<&TermMenuItem> for MenuItemDto {
    fn from(i: &TermMenuItem) -> Self {
        MenuItemDto { index: i.index, label: i.label.clone(), row: i.row as u32, selected: i.selected, is_other: i.is_other, is_submit: i.is_submit }
    }
}

impl From<MenuChoices> for MenuChoicesDto {
    fn from(c: MenuChoices) -> Self {
        MenuChoicesDto {
            owner: c.owner,
            kind: c.kind.as_str().to_owned(),
            agent: c.agent,
            question: c.question,
            numbered: c.numbered,
            since_ms: c.since_ms,
            items: c.items.iter().map(MenuItemDto::from).collect(),
        }
    }
}

impl From<Toggle> for BookmarkToggleDto {
    fn from(t: Toggle) -> Self {
        match t {
            Toggle::Added(id) => BookmarkToggleDto { added: Some(id), removed: None },
            Toggle::Removed(id) => BookmarkToggleDto { added: None, removed: Some(id) },
            Toggle::None => BookmarkToggleDto { added: None, removed: None },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TermEventDto {
    Ready { id: String, pid: u32, cwd: String, replay: bool, cols: u16, rows: u16 },
    Data { bytes: Vec<u8> },
    Resized { cols: u16, rows: u16 },
    Marks { marks: MarksDto },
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
            TermOpenDto::Agent { preset, cwd, model } => TermOpen::Agent { preset, cwd, model, permission: None, effort: None, resume: None },
            TermOpenDto::AgentResume { preset, cwd, model, resume } => TermOpen::Agent { preset, cwd, model, permission: None, effort: None, resume: Some(resume) },
            TermOpenDto::Ticket { preset, cwd, resume, ticket } => TermOpen::Ticket { preset, cwd, resume, ticket },
        }
    }
}

impl From<TermEvent> for TermEventDto {
    fn from(e: TermEvent) -> Self {
        match e {
            TermEvent::Ready { id, pid, cwd, replay, cols, rows } => TermEventDto::Ready { id, pid, cwd, replay, cols, rows },
            TermEvent::Data(bytes) => TermEventDto::Data { bytes },
            TermEvent::Resized { cols, rows } => TermEventDto::Resized { cols, rows },
            TermEvent::Marks(d) => TermEventDto::Marks { marks: d.into() },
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
        Ok(Arc::new(TermPaneFfi { pane, hot: None }))
    }

    pub fn open_hot(&self, what: TermOpenDto, cols: u16, rows: u16, pane_id: u64, sink: Arc<dyn TermSinkCallback>) -> Result<Arc<TermPaneFfi>, OrreryError> {
        if !hot::register(pane_id) {
            return Err(OrreryError::Unavailable { reason: "pane id in use".into() });
        }
        let forward = move |ev: TermEvent| match ev {
            TermEvent::Data(bytes) => {
                hot::deliver(pane_id, &bytes);
            }
            other => sink.on_event(other.into()),
        };
        match self.hub.open(&what.into(), cols, rows, Arc::new(forward)) {
            Ok(pane) => Ok(Arc::new(TermPaneFfi { pane, hot: Some(pane_id) })),
            Err(reason) => {
                hot::unregister(pane_id);
                Err(OrreryError::Unavailable { reason })
            }
        }
    }

    pub fn owners(&self, pids: Vec<u32>) -> HashMap<u32, String> {
        self.hub.owners(&pids)
    }

    pub fn owner_of(&self, pid: u32) -> Option<String> {
        self.hub.owner_of(pid)
    }

    pub fn send_keys(&self, owner: String, bytes: Vec<u8>) -> Result<(), OrreryError> {
        self.hub.send_keys(&owner, &bytes).map_err(|reason| OrreryError::Unavailable { reason })
    }

    pub fn menu_choices(&self, owner: String) -> Option<MenuChoicesDto> {
        self.hub.menu_choices(&owner).map(Into::into)
    }

    pub fn answer_menu(&self, owner: String, item: u32) -> Result<(), OrreryError> {
        self.hub.answer_menu(&owner, item as usize).map_err(|reason| OrreryError::Unavailable { reason })
    }
}

#[derive(uniffi::Object)]
pub struct TermPaneFfi {
    pane: TermPane,
    hot: Option<u64>,
}

impl TermPaneFfi {
    fn release_hot(&self) {
        if let Some(id) = self.hot {
            hot::unregister(id);
        }
    }
}

impl Drop for TermPaneFfi {
    fn drop(&mut self) {
        self.release_hot();
    }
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
        self.release_hot();
        self.pane.detach();
    }

    pub fn kill(&self) {
        self.release_hot();
        self.pane.kill();
    }

    pub fn set_read_paused(&self, paused: bool) {
        if let Some(id) = self.hot {
            hot::set_paused(id, paused);
        }
    }

    pub fn bookmarks(&self) -> Vec<BookmarkDto> {
        self.pane.bookmarks().iter().map(BookmarkDto::from).collect()
    }

    pub fn toggle_bookmark(&self, line: i64) -> BookmarkToggleDto {
        self.pane.toggle_bookmark(line).into()
    }
}
