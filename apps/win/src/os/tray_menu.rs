use crate::os::OsEvent;

pub const ID_OPEN: &str = "open";
pub const ID_COMPACT: &str = "compact";
pub const ID_LOGIN: &str = "login";
pub const ID_LOGS: &str = "logs";
pub const ID_QUIT: &str = "quit";
pub const ID_WAIT_HEAD: &str = "wait-head";
pub const WAIT_PREFIX: &str = "wait:";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuItemModel {
    Header { id: String, label: String },
    Entry { id: String, label: String, enabled: bool },
    Check { id: String, label: String, enabled: bool, checked: bool },
    Separator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconState {
    Idle,
    Running,
    Needs,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconTheme {
    Light,
    Dark,
    Mid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TrayIcon {
    pub state: IconState,
    pub theme: IconTheme,
    pub size: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayView {
    pub items: Vec<MenuItemModel>,
    pub icon: TrayIcon,
    pub tooltip: String,
}

pub fn event_of(item: &MenuItemModel) -> Option<OsEvent> {
    match item {
        MenuItemModel::Entry { id, enabled: true, .. } => match id.as_str() {
            ID_OPEN => Some(OsEvent::ShowMain),
            ID_COMPACT => Some(OsEvent::OpenCompact),
            ID_LOGS => Some(OsEvent::OpenLogs),
            ID_QUIT => Some(OsEvent::QuitRequest),
            other => other.strip_prefix(WAIT_PREFIX).filter(|t| !t.is_empty()).map(|t| OsEvent::OpenSession { machine: String::new(), id: t.to_owned() }),
        },
        MenuItemModel::Check { id, enabled: true, checked, .. } if id == ID_LOGIN => Some(OsEvent::SetLogin(!checked)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, enabled: bool) -> MenuItemModel {
        MenuItemModel::Entry { id: id.into(), label: id.into(), enabled }
    }

    fn check(checked: bool, enabled: bool) -> MenuItemModel {
        MenuItemModel::Check { id: ID_LOGIN.into(), label: "login".into(), enabled, checked }
    }

    #[test]
    fn fixed_entries_send_their_events_and_compact_sends_open_compact() {
        assert_eq!(event_of(&entry(ID_COMPACT, true)), Some(OsEvent::OpenCompact));
        assert_eq!(event_of(&entry(ID_OPEN, true)), Some(OsEvent::ShowMain));
        assert_eq!(event_of(&entry(ID_LOGS, true)), Some(OsEvent::OpenLogs));
        assert_eq!(event_of(&entry(ID_QUIT, true)), Some(OsEvent::QuitRequest));
        assert_eq!(event_of(&entry(ID_COMPACT, false)), None);
    }

    #[test]
    fn login_toggles_and_is_inert_when_unsupported() {
        assert_eq!(event_of(&check(false, true)), Some(OsEvent::SetLogin(true)));
        assert_eq!(event_of(&check(true, true)), Some(OsEvent::SetLogin(false)));
        assert_eq!(event_of(&check(false, false)), None);
    }

    #[test]
    fn session_rows_open_their_terminal_and_the_header_is_inert() {
        assert_eq!(event_of(&entry("wait:t1", true)), Some(OsEvent::OpenSession { machine: String::new(), id: "t1".into() }));
        assert_eq!(event_of(&entry("wait:", true)), None);
        assert_eq!(event_of(&MenuItemModel::Header { id: ID_WAIT_HEAD.into(), label: "x".into() }), None);
        assert_eq!(event_of(&MenuItemModel::Separator), None);
    }
}
