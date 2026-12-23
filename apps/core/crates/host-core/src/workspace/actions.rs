use super::service::route::Phase;
use super::WorkspaceAction;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    OpenPane,
    Note,
    File,
    Session,
    Run,
    Telegram,
    Phone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Mcp,
    Url,
    Telegram,
    Phone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionRow {
    pub action: WorkspaceAction,
    pub group: Group,
    pub sources: &'static [Source],
    pub svc: &'static str,
    pub native_from: Phase,
    pub needs_pane: bool,
}

const fn row(action: WorkspaceAction, group: Group, sources: &'static [Source], svc: &'static str, native_from: Phase, needs_pane: bool) -> ActionRow {
    ActionRow { action, group, sources, svc, native_from, needs_pane }
}

use Phase::{P4, P5};
use WorkspaceAction as A;

const MCP: &[Source] = &[Source::Mcp];
const MCP_URL: &[Source] = &[Source::Mcp, Source::Url];
const TG: &[Source] = &[Source::Telegram];
const PHONE: &[Source] = &[Source::Phone];

pub const ACTIONS: &[ActionRow] = &[
    row(A::SessionOpen, Group::OpenPane, MCP_URL, "D20", P5, true),
    row(A::OwnerNotify, Group::Note, MCP, "D16", P4, false),
    row(A::WorkspaceShow, Group::File, MCP, "D20", P5, true),
    row(A::FileEditors, Group::File, MCP, "D16", P4, true),
    row(A::SessionList, Group::Session, MCP, "D20", P5, true),
    row(A::SessionSendTo, Group::Session, MCP, "D20", P5, true),
    row(A::SessionClose, Group::Session, MCP, "D20", P5, true),
    row(A::RunApp, Group::Run, MCP, "D16", P4, false),
    row(A::RunStatus, Group::Run, MCP, "D16", P4, false),
    row(A::RunLog, Group::Run, MCP, "D16", P4, false),
    row(A::SessionStatus, Group::Telegram, TG, "D19", P5, true),
    row(A::SessionSend, Group::Telegram, TG, "D19", P5, true),
    row(A::SessionSendAll, Group::Telegram, TG, "D19", P5, true),
    row(A::SessionKeys, Group::Telegram, TG, "D19", P5, true),
    row(A::SessionTail, Group::Telegram, TG, "D19", P5, true),
    row(A::SessionCompact, Group::Telegram, TG, "D19", P5, true),
    row(A::SessionCloseOwner, Group::Telegram, TG, "D19", P5, true),
    row(A::SessionFocus, Group::Telegram, TG, "D19", P5, true),
    row(A::SessionCreate, Group::Telegram, TG, "D19", P5, true),
    row(A::SessionResumeList, Group::Telegram, TG, "D19", P5, true),
    row(A::SessionResume, Group::Telegram, TG, "D19", P5, true),
    row(A::SessionAnswer, Group::Telegram, TG, "D19", P5, true),
    row(A::WsOpen, Group::Phone, PHONE, "D18", P5, true),
    row(A::WsClose, Group::Phone, PHONE, "D18", P5, true),
    row(A::WsCompact, Group::Phone, PHONE, "D18", P5, true),
    row(A::WsKeys, Group::Phone, PHONE, "D18", P5, true),
    row(A::WsMenu, Group::Phone, PHONE, "D18", P5, true),
    row(A::WsMove, Group::Phone, PHONE, "D18", P5, true),
    row(A::WsRename, Group::Phone, PHONE, "D18", P5, true),
    row(A::WsReopen, Group::Phone, PHONE, "D18", P5, true),
    row(A::WsReply, Group::Phone, PHONE, "D18", P5, true),
    row(A::WsSend, Group::Phone, PHONE, "D18", P5, true),
    row(A::WsSnooze, Group::Phone, PHONE, "D18", P5, true),
    row(A::WsHandoff, Group::Phone, PHONE, "D18", P5, true),
    row(A::WsMerge, Group::Phone, PHONE, "D18", P5, true),
    row(A::RemoteLogged, Group::Phone, PHONE, "D18", P5, false),
    row(A::RemoteSummaryGet, Group::Phone, PHONE, "D17", P5, true),
    row(A::RemoteTyped, Group::Phone, PHONE, "D18", P5, false),
    row(A::ChecklistRun, Group::Phone, PHONE, "D21", P5, true),
];

pub fn row_of(action: WorkspaceAction) -> &'static ActionRow {
    ACTIONS.iter().find(|r| r.action == action).unwrap_or(&ACTIONS[0])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectGroup {
    ViewerMap,
    ViewerEvent,
    PhoneSession,
    PhoneRole,
    Board,
    Telegram,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectRow {
    pub name: &'static str,
    pub group: DirectGroup,
    pub file: &'static str,
}

const fn direct(name: &'static str, group: DirectGroup, file: &'static str) -> DirectRow {
    DirectRow { name, group, file }
}

use DirectGroup as G;

pub const DIRECT: &[DirectRow] = &[
    direct("run.configs", G::ViewerMap, "viewer_map.rs"),
    direct("run.start", G::ViewerMap, "viewer_map.rs"),
    direct("run.stop", G::ViewerMap, "viewer_map.rs"),
    direct("run.reload", G::ViewerMap, "viewer_map.rs"),
    direct("run.sessions", G::ViewerMap, "viewer_map.rs"),
    direct("run.devices", G::ViewerMap, "viewer_map.rs"),
    direct("run.watch", G::ViewerMap, "viewer_map.rs"),
    direct("run.unwatch", G::ViewerMap, "viewer_map.rs"),
    direct("checklist.get", G::ViewerMap, "viewer_map.rs"),
    direct("checklist.toggle", G::ViewerMap, "viewer_map.rs"),
    direct("session.adopt", G::ViewerMap, "viewer_map.rs"),
    direct("run.event", G::ViewerEvent, "viewer_events.rs"),
    direct("run.reinstall", G::ViewerEvent, "confirm.rs"),
    direct("remote.off", G::PhoneSession, "dashboard.rs"),
    direct("device.revoked", G::PhoneSession, "dashboard.rs"),
    direct("device.role", G::PhoneRole, "role_gate.rs"),
    direct("ws.get", G::Board, "phone_ws.rs"),
    direct("ws.wake", G::Board, "phone_ws.rs"),
    direct("ws.snapshot", G::Board, "workspace.rs"),
    direct("ws.patch", G::Board, "workspace.rs"),
    direct("telegram.locale", G::Telegram, "telegram"),
    direct("telegram.ask", G::Telegram, "telegram"),
    direct("telegram.focus", G::Telegram, "telegram"),
    direct("telegram.screenshot", G::Telegram, "telegram"),
    direct("telegram.runConfigs", G::Telegram, "telegram"),
    direct("telegram.runStart", G::Telegram, "telegram"),
    direct("telegram.runLog", G::Telegram, "telegram"),
    direct("telegram.confirmCommand", G::Telegram, "telegram"),
    direct("telegram.bigUpload", G::Telegram, "telegram"),
    direct("telegram.user", G::Telegram, "telegram"),
    direct("telegram.askWait", G::Telegram, "telegram"),
    direct("telegram.terminals", G::Telegram, "telegram"),
    direct("telegram.type", G::Telegram, "telegram"),
    direct("telegram.ptys", G::Telegram, "telegram"),
    direct("telegram.load", G::Telegram, "telegram"),
    direct("telegram.adopt", G::Telegram, "telegram"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn the_action_table_has_one_row_per_action_in_all_order() {
        assert_eq!(ACTIONS.len(), WorkspaceAction::ALL.len());
        for (r, a) in ACTIONS.iter().zip(WorkspaceAction::ALL) {
            assert_eq!(r.action, *a);
            assert_eq!(row_of(*a).action, *a);
            assert!(!r.sources.is_empty());
        }
    }

    #[test]
    fn p4_native_actions_are_the_d16_ones() {
        let p4: BTreeSet<&str> = ACTIONS.iter().filter(|r| r.native_from == Phase::P4).map(|r| r.action.as_str()).collect();
        assert_eq!(p4, BTreeSet::from(["owner.notify", "file.editors", "run.app", "run.status", "run.log"]));
        assert!(ACTIONS.iter().filter(|r| r.native_from == Phase::P4).all(|r| r.svc == "D16"));
        assert!(ACTIONS.iter().all(|r| r.native_from <= Phase::P5));
        let svcs: BTreeSet<&str> = ACTIONS.iter().map(|r| r.svc).collect();
        assert_eq!(svcs, BTreeSet::from(["D16", "D17", "D18", "D19", "D20", "D21"]));
    }

    #[test]
    fn direct_strings_are_unique_and_never_workspace_actions() {
        let names: BTreeSet<&str> = DIRECT.iter().map(|d| d.name).collect();
        assert_eq!(names.len(), DIRECT.len());
        assert!(DIRECT.iter().all(|d| WorkspaceAction::parse(d.name).is_none()));
    }
}
