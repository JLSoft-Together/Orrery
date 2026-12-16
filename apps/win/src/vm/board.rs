use super::machines::{MachineInfo, SessionRef};
use super::notify::clip;
use super::orbit::{OrbitFilter, OrbitSession, ts};
use super::state::MonitorState;
use super::status::Status;
use super::tree::session_title;
use jiff::Timestamp;
use std::collections::HashSet;

pub const COMMAND_MAX: usize = 120;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BoardColumn {
    Running,
    Needs,
    Failed,
    Done,
}

impl BoardColumn {
    pub const ALL: [BoardColumn; 4] = [BoardColumn::Running, BoardColumn::Needs, BoardColumn::Failed, BoardColumn::Done];

    pub fn of(s: Status) -> BoardColumn {
        match s {
            Status::Working => BoardColumn::Running,
            Status::Waiting => BoardColumn::Needs,
            Status::Error => BoardColumn::Failed,
            _ => BoardColumn::Done,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            BoardColumn::Running => "orbit.board.running",
            BoardColumn::Needs => "orbit.board.needs",
            BoardColumn::Failed => "orbit.board.failed",
            BoardColumn::Done => "orbit.board.done",
        }
    }

    pub fn status(self) -> Status {
        match self {
            BoardColumn::Running => Status::Working,
            BoardColumn::Needs => Status::Waiting,
            BoardColumn::Failed => Status::Error,
            BoardColumn::Done => Status::Done,
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    pub columns: [Vec<usize>; 4],
}

impl Board {
    pub fn column(&self, c: BoardColumn) -> &[usize] {
        &self.columns[c.index()]
    }

    pub fn total(&self) -> usize {
        self.columns.iter().map(Vec::len).sum()
    }
}

pub fn board(sessions: &[OrbitSession], filter: &OrbitFilter, snoozed: &HashSet<SessionRef>) -> Board {
    let mut b = Board::default();
    let probe = OrbitFilter { status: Default::default(), ..filter.clone() };
    for (i, s) in sessions.iter().enumerate().filter(|(_, s)| probe.accepts(s)) {
        b.columns[BoardColumn::of(s.status).index()].push(i);
    }
    for (ci, col) in b.columns.iter_mut().enumerate() {
        let waits_first = ci != BoardColumn::Done.index();
        col.sort_by_key(|&i| {
            let s = &sessions[i];
            let idle = s.idle_secs.unwrap_or(0);
            (snoozed.contains(&SessionRef::new(&s.machine, &s.id)), !s.pinned, if waits_first { -idle } else { idle }, s.id.clone())
        });
    }
    b
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandRow {
    pub machine: String,
    pub session: String,
    pub title: String,
    pub command: String,
    pub tool: String,
    pub secs: Option<i64>,
    pub waiting: bool,
    pub local: bool,
}

pub fn running_commands(machines: &[(&MachineInfo, &MonitorState)], now: Timestamp) -> Vec<CommandRow> {
    let mut rows = Vec::new();
    for (info, state) in machines {
        for a in &state.agents {
            let Some(tool) = a.current_tool.as_deref() else { continue };
            let st = Status::of_agent(&a.status);
            if !matches!(st, Status::Working | Status::Waiting) {
                continue;
            }
            let Some(t) = state.terminal(&a.terminal_id) else { continue };
            if t.ended_at.is_some() || t.status == "stale" {
                continue;
            }
            let secs = a.current_tool_started_at.as_deref().and_then(ts).map(|at| (now.as_second() - at.as_second()).max(0));
            let raw = a.current_tool_summary.as_deref().filter(|s| !s.trim().is_empty()).unwrap_or(tool);
            rows.push(CommandRow {
                machine: info.id.clone(),
                session: t.id.clone(),
                title: session_title(t),
                command: clip(raw, COMMAND_MAX),
                tool: tool.to_owned(),
                secs,
                waiting: st == Status::Waiting || (a.role == "main" && t.status == "waiting"),
                local: info.is_local(),
            });
        }
    }
    rows.sort_by(|x, y| y.secs.unwrap_or(-1).cmp(&x.secs.unwrap_or(-1)).then_with(|| x.machine.cmp(&y.machine)).then_with(|| x.session.cmp(&y.session)));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::orbit::{build_sessions, machines_of};

    #[test]
    fn board_columns_and_commands_from_fixture() {
        let now = Timestamp::now();
        let state = MonitorState::from_snapshot(crate::vm::fixture::snapshot(now));
        let local = MachineInfo::local();
        let machines = machines_of(&local, &state, &[]);
        let sessions = build_sessions(&machines, &HashSet::new(), now);
        let b = board(&sessions, &OrbitFilter::default(), &HashSet::new());
        let ids = |c: BoardColumn| b.column(c).iter().map(|&i| sessions[i].id.as_str()).collect::<Vec<_>>();
        assert_eq!(ids(BoardColumn::Running), ["t-rail"]);
        assert_eq!(ids(BoardColumn::Needs), ["t-review"]);
        assert!(ids(BoardColumn::Failed).is_empty());
        assert_eq!(ids(BoardColumn::Done), ["t-log"]);
        let q = OrbitFilter { query: "changelog".into(), ..Default::default() };
        assert_eq!(board(&sessions, &q, &HashSet::new()).total(), 1);
        let rows = running_commands(&machines, now);
        assert_eq!(rows.len(), 3);
        assert_eq!((rows[2].tool.as_str(), rows[2].secs), ("Grep", None));
        assert_eq!(rows[0].session, "t-review");
        assert!(rows[0].waiting && !rows[1].waiting);
        assert_eq!(rows[1].command, "cargo test -p core-vm rail");
        assert!(rows[1].secs.is_some_and(|s| (29..=40).contains(&s)));
    }

    #[test]
    fn column_mapping() {
        assert_eq!(BoardColumn::of(Status::Idle), BoardColumn::Done);
        assert_eq!(BoardColumn::of(Status::Error), BoardColumn::Failed);
        assert_eq!(BoardColumn::Failed.status(), Status::Error);
    }
}
