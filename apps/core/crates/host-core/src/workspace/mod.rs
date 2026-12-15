use serde_json::{json, Value};
use std::time::Duration;

pub mod actions;
pub mod gate;
pub mod page;
pub mod routed;
pub mod service;

pub use gate::{Answer, Miss, WebGate};
pub use page::{PageKeep, PageWorkspace};
pub use routed::{Phase, Route, RoutedWorkspace};
pub use service::WorkspaceService;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Caller {
    Mcp { pane: String },
    Url,
    Telegram,
    Phone,
    Tray,
}

impl Caller {
    pub fn to_json(&self) -> Value {
        match self {
            Caller::Mcp { pane } => json!({ "source": "mcp", "pane": pane }),
            Caller::Url => json!({ "source": "url" }),
            Caller::Telegram => json!({ "source": "telegram" }),
            Caller::Phone => json!({ "source": "phone" }),
            Caller::Tray => json!({ "source": "tray" }),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WorkspaceAction {
    SessionOpen,
    OwnerNotify,
    WorkspaceShow,
    FileEditors,
    SessionHandBack,
    SessionList,
    SessionSendTo,
    SessionClose,
    RunApp,
    RunStatus,
    RunLog,
    SessionStatus,
    SessionSend,
    SessionSendAll,
    SessionKeys,
    SessionTail,
    SessionCompact,
    SessionCloseOwner,
    SessionFocus,
    SessionCreate,
    SessionResumeList,
    SessionResume,
    SessionAnswer,
    WsOpen,
    WsClose,
    WsCompact,
    WsKeys,
    WsMenu,
    WsMove,
    WsRename,
    WsReopen,
    WsReply,
    WsSend,
    WsSnooze,
    WsHandoff,
    WsMerge,
    RemoteLogged,
    RemoteSummaryGet,
    RemoteTyped,
    ChecklistRun,
}

impl WorkspaceAction {
    pub const ALL: &'static [WorkspaceAction] = &[
        WorkspaceAction::SessionOpen,
        WorkspaceAction::OwnerNotify,
        WorkspaceAction::WorkspaceShow,
        WorkspaceAction::FileEditors,
        WorkspaceAction::SessionHandBack,
        WorkspaceAction::SessionList,
        WorkspaceAction::SessionSendTo,
        WorkspaceAction::SessionClose,
        WorkspaceAction::RunApp,
        WorkspaceAction::RunStatus,
        WorkspaceAction::RunLog,
        WorkspaceAction::SessionStatus,
        WorkspaceAction::SessionSend,
        WorkspaceAction::SessionSendAll,
        WorkspaceAction::SessionKeys,
        WorkspaceAction::SessionTail,
        WorkspaceAction::SessionCompact,
        WorkspaceAction::SessionCloseOwner,
        WorkspaceAction::SessionFocus,
        WorkspaceAction::SessionCreate,
        WorkspaceAction::SessionResumeList,
        WorkspaceAction::SessionResume,
        WorkspaceAction::SessionAnswer,
        WorkspaceAction::WsOpen,
        WorkspaceAction::WsClose,
        WorkspaceAction::WsCompact,
        WorkspaceAction::WsKeys,
        WorkspaceAction::WsMenu,
        WorkspaceAction::WsMove,
        WorkspaceAction::WsRename,
        WorkspaceAction::WsReopen,
        WorkspaceAction::WsReply,
        WorkspaceAction::WsSend,
        WorkspaceAction::WsSnooze,
        WorkspaceAction::WsHandoff,
        WorkspaceAction::WsMerge,
        WorkspaceAction::RemoteLogged,
        WorkspaceAction::RemoteSummaryGet,
        WorkspaceAction::RemoteTyped,
        WorkspaceAction::ChecklistRun,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            WorkspaceAction::SessionOpen => "session.open",
            WorkspaceAction::OwnerNotify => "owner.notify",
            WorkspaceAction::WorkspaceShow => "workspace.show",
            WorkspaceAction::FileEditors => "file.editors",
            WorkspaceAction::SessionHandBack => "session.handBack",
            WorkspaceAction::SessionList => "session.list",
            WorkspaceAction::SessionSendTo => "session.sendTo",
            WorkspaceAction::SessionClose => "session.close",
            WorkspaceAction::RunApp => "run.app",
            WorkspaceAction::RunStatus => "run.status",
            WorkspaceAction::RunLog => "run.log",
            WorkspaceAction::SessionStatus => "session.status",
            WorkspaceAction::SessionSend => "session.send",
            WorkspaceAction::SessionSendAll => "session.sendAll",
            WorkspaceAction::SessionKeys => "session.keys",
            WorkspaceAction::SessionTail => "session.tail",
            WorkspaceAction::SessionCompact => "session.compact",
            WorkspaceAction::SessionCloseOwner => "session.closeOwner",
            WorkspaceAction::SessionFocus => "session.focus",
            WorkspaceAction::SessionCreate => "session.create",
            WorkspaceAction::SessionResumeList => "session.resumeList",
            WorkspaceAction::SessionResume => "session.resume",
            WorkspaceAction::SessionAnswer => "session.answer",
            WorkspaceAction::WsOpen => "ws.open",
            WorkspaceAction::WsClose => "ws.close",
            WorkspaceAction::WsCompact => "ws.compact",
            WorkspaceAction::WsKeys => "ws.keys",
            WorkspaceAction::WsMenu => "ws.menu",
            WorkspaceAction::WsMove => "ws.move",
            WorkspaceAction::WsRename => "ws.rename",
            WorkspaceAction::WsReopen => "ws.reopen",
            WorkspaceAction::WsReply => "ws.reply",
            WorkspaceAction::WsSend => "ws.send",
            WorkspaceAction::WsSnooze => "ws.snooze",
            WorkspaceAction::WsHandoff => "ws.handoff",
            WorkspaceAction::WsMerge => "ws.merge",
            WorkspaceAction::RemoteLogged => "remote.logged",
            WorkspaceAction::RemoteSummaryGet => "remote.summary.get",
            WorkspaceAction::RemoteTyped => "remote.typed",
            WorkspaceAction::ChecklistRun => "checklist.run",
        }
    }

    pub fn parse(s: &str) -> Option<WorkspaceAction> {
        WorkspaceAction::ALL.iter().copied().find(|a| a.as_str() == s)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Asked {
    Reply(Value),
    Offline,
}

pub trait WorkspaceHost: Send + Sync + 'static {
    fn ready(&self) -> bool;
    fn ask(&self, action: WorkspaceAction, args: Value, caller: &Caller, deadline: Duration) -> Asked;
    fn focus_terminal(&self, terminal: &str, deadline: Duration) -> bool;
    fn save_all_editors(&self, deadline: Duration) -> bool;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct NullWorkspace;

impl WorkspaceHost for NullWorkspace {
    fn ready(&self) -> bool {
        false
    }
    fn ask(&self, _action: WorkspaceAction, _args: Value, _caller: &Caller, _deadline: Duration) -> Asked {
        Asked::Offline
    }
    fn focus_terminal(&self, _terminal: &str, _deadline: Duration) -> bool {
        false
    }
    fn save_all_editors(&self, _deadline: Duration) -> bool {
        false
    }
}
