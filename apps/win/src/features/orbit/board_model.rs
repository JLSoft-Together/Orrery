use crate::vm::board::{Board, BoardColumn};
use crate::vm::ctx_meter::{MeterState, MeterTone, meter_state};
use crate::vm::orbit::{OrbitFilter, OrbitSession};
use crate::vm::state::MonitorState;
use core_vm::derive::board::{self as cv, DoneDiff, DoneRow, DoneSource, LaneSource};
use core_vm::derive::groups::frozen_sort;
use jiff::{SignedDuration, Timestamp};
use std::collections::HashMap;

pub const NOTICE_OK_MS: u64 = 1800;
pub const NOTICE_ERR_MS: u64 = 4000;
pub const MENU_ECHO_MS: u128 = 300;
pub const SUBAGENT_DOTS: usize = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GroupBy {
    #[default]
    Status,
    Project,
    Agent,
}

impl GroupBy {
    pub const ALL: [GroupBy; 3] = [GroupBy::Status, GroupBy::Project, GroupBy::Agent];

    pub fn key(self) -> &'static str {
        match self {
            GroupBy::Status => "board.group.status",
            GroupBy::Project => "board.group.project",
            GroupBy::Agent => "board.group.agent",
        }
    }

    pub fn lanes(self) -> bool {
        self != GroupBy::Status
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LaneView {
    pub key: String,
    pub name: String,
    pub agent: Option<String>,
    pub needs: usize,
    pub active: Vec<usize>,
    pub ended: Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneRow {
    Head(usize),
    Card(usize),
    EndedHead(usize),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoardView {
    pub by: GroupBy,
    pub lanes: Vec<LaneView>,
    pub rows: Vec<LaneRow>,
    pub done: Vec<(usize, DoneRow)>,
}

fn core_status(s: crate::vm::status::Status) -> &'static str {
    use crate::vm::status::Status;
    match s {
        Status::Working => "working",
        Status::Waiting => "waiting",
        Status::Error => "error",
        Status::Idle => "idle",
        Status::Done | Status::Stale => "stale",
        Status::Unknown => "unknown",
    }
}

fn core_provider(p: crate::vm::tree::Provider) -> &'static str {
    use crate::vm::tree::Provider;
    match p {
        Provider::Claude => "claude",
        Provider::Codex => "codex",
        Provider::Other => "deepseek",
    }
}

fn iso_ago(now: Timestamp, idle: Option<i64>) -> Option<String> {
    let at = now.checked_sub(SignedDuration::from_secs(idle?.max(0))).ok()?;
    Some(at.to_string())
}

pub fn skey(s: &OrbitSession) -> String {
    format!("{}\u{1}{}", s.machine, s.id)
}

pub fn projects(sessions: &[OrbitSession]) -> Vec<String> {
    let mut v: Vec<String> = sessions.iter().map(|s| s.project.clone()).collect();
    v.sort();
    v.dedup();
    v
}

pub fn apply_project(board: &mut Board, sessions: &[OrbitSession], project: Option<&str>) {
    let Some(p) = project else { return };
    for col in &mut board.columns {
        col.retain(|&i| sessions[i].project == p);
    }
}

pub fn apply_freeze(board: &mut Board, sessions: &[OrbitSession], order: &[String]) {
    if order.is_empty() {
        return;
    }
    for col in &mut board.columns {
        let pairs: Vec<(usize, String)> = col.iter().map(|&i| (i, skey(&sessions[i]))).collect();
        let sorted: Vec<usize> = frozen_sort(&pairs, order, |p: &(usize, String)| p.1.as_str()).into_iter().map(|p| p.0).collect();
        *col = sorted;
    }
}

pub fn frozen_ids(board: &Board, sessions: &[OrbitSession], view: &BoardView) -> Vec<String> {
    let rest = BoardColumn::ALL.iter().filter(|&&c| c != BoardColumn::Done).flat_map(|&c| board.column(c).iter().map(|&i| skey(&sessions[i])));
    rest.chain(view.done.iter().map(|(_, r)| r.id.clone())).collect()
}

pub fn done_rows(sessions: &[OrbitSession], idx: &[usize], now: Timestamp, offset_min: i32) -> Vec<(usize, DoneRow)> {
    let by_id: HashMap<String, usize> = idx.iter().map(|&i| (skey(&sessions[i]), i)).collect();
    let rows: Vec<DoneRow> = idx
        .iter()
        .filter_map(|&i| {
            let s = &sessions[i];
            let src = DoneSource {
                id: skey(s),
                ended_at: None,
                last_activity_at: iso_ago(now, s.idle_secs),
                diff: (s.diff_files > 0).then(|| DoneDiff { files: f64::from(s.diff_files) }),
            };
            cv::done_row(&src, &s.title, &s.project, offset_min)
        })
        .collect();
    cv::sort_done(&rows).into_iter().filter_map(|r| by_id.get(&r.id).map(|&i| (i, r))).collect()
}

pub fn lane_views(sessions: &[OrbitSession], filter: &OrbitFilter, by: GroupBy, now: Timestamp) -> Vec<LaneView> {
    if !by.lanes() {
        return Vec::new();
    }
    let probe = OrbitFilter { status: Default::default(), ..filter.clone() };
    let picked: Vec<usize> = (0..sessions.len()).filter(|&i| probe.accepts(&sessions[i])).collect();
    let by_id: HashMap<String, usize> = picked.iter().map(|&i| (skey(&sessions[i]), i)).collect();
    let rows: Vec<LaneSource> = picked
        .iter()
        .filter_map(|&i| {
            let s = &sessions[i];
            let cwd = (!s.project_path.is_empty()).then(|| s.project_path.clone());
            serde_json::from_value(serde_json::json!({
                "id": skey(s),
                "status": core_status(s.status),
                "cwd": cwd,
                "provider": core_provider(s.provider),
                "lastActivityAt": iso_ago(now, s.idle_secs),
            }))
            .ok()
        })
        .collect();
    let agent = by == GroupBy::Agent;
    cv::lane_sessions(&rows, agent)
        .into_iter()
        .map(|l| {
            let map = |ids: &[String]| ids.iter().filter_map(|id| by_id.get(id).copied()).collect::<Vec<_>>();
            LaneView {
                key: l.key.clone(),
                name: l.name.clone(),
                agent: l.provider.map(|p| p.as_str().to_owned()),
                needs: l.needs as usize,
                active: map(&l.active),
                ended: map(&l.ended),
            }
        })
        .collect()
}

pub fn lane_rows(lanes: &[LaneView]) -> Vec<LaneRow> {
    let mut out = Vec::new();
    for (li, l) in lanes.iter().enumerate() {
        out.push(LaneRow::Head(li));
        out.extend(l.active.iter().map(|&i| LaneRow::Card(i)));
        if !l.ended.is_empty() {
            out.push(LaneRow::EndedHead(li));
            out.extend(l.ended.iter().map(|&i| LaneRow::Card(i)));
        }
    }
    out
}

pub fn compose(sessions: &[OrbitSession], filter: &OrbitFilter, board: &Board, by: GroupBy, now: Timestamp, offset_min: i32, frozen: &[String]) -> BoardView {
    let lanes = lane_views(sessions, filter, by, now);
    let rows = lane_rows(&lanes);
    let mut done = done_rows(sessions, board.column(BoardColumn::Done), now, offset_min);
    if !frozen.is_empty() {
        done = frozen_sort(&done, frozen, |p: &(usize, DoneRow)| p.1.id.as_str()).into_iter().cloned().collect();
    }
    BoardView { by, lanes, rows, done }
}

pub fn nav_columns(board: &Board, view: &BoardView, done_expanded: bool) -> Vec<Vec<usize>> {
    let done_n = if done_expanded { view.done.len() } else { view.done.len().min(cv::DONE_VISIBLE) };
    if view.by.lanes() {
        return vec![view.rows.iter().filter_map(|r| if let LaneRow::Card(i) = r { Some(*i) } else { None }).collect()];
    }
    BoardColumn::ALL
        .iter()
        .map(|&c| if c == BoardColumn::Done { view.done.iter().take(done_n).map(|(i, _)| *i).collect() } else { board.column(c).to_vec() })
        .filter(|c: &Vec<usize>| !c.is_empty())
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Up,
    Down,
    Left,
    Right,
    First,
    Last,
}

pub fn step(cols: &[Vec<usize>], cur: Option<usize>, by: Step) -> Option<usize> {
    let pos = cur.and_then(|c| cols.iter().enumerate().find_map(|(ci, col)| col.iter().position(|&i| i == c).map(|r| (ci, r))));
    let Some((ci, r)) = pos else {
        return cols.iter().find(|c| !c.is_empty()).and_then(|c| if by == Step::Last { c.last() } else { c.first() }).copied();
    };
    let col = &cols[ci];
    let pick = |c: usize, row: usize| cols.get(c).and_then(|v| v.get(row.min(v.len().saturating_sub(1)))).copied();
    match by {
        Step::Up => Some(col[r.saturating_sub(1)]),
        Step::Down => Some(col[(r + 1).min(col.len() - 1)]),
        Step::First => Some(col[0]),
        Step::Last => col.last().copied(),
        Step::Left => pick(ci.saturating_sub(1), r),
        Step::Right => pick((ci + 1).min(cols.len() - 1), r),
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CardLive {
    pub meter: Option<MeterState>,
    pub file: Option<String>,
}

const FILE_TOOLS: [&str; 5] = ["Edit", "Write", "MultiEdit", "NotebookEdit", "Read"];

pub fn card_live(state: &MonitorState, id: &str, warn: u64) -> CardLive {
    let meter = state.main_agent(id).and_then(|a| meter_state(a.context_tokens, Some(warn)));
    let file = state
        .spans
        .iter()
        .rev()
        .find(|s| s.terminal_id == id && s.end.is_none() && FILE_TOOLS.contains(&s.tool.as_str()) && s.access.is_some())
        .and_then(|s| s.path.as_deref())
        .map(cv::base_name)
        .filter(|f| !f.is_empty());
    CardLive { meter, file }
}

pub fn tokens_label(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1000 {
        format!("{}k", n / 1000)
    } else {
        n.to_string()
    }
}

pub fn meter_text(m: &MeterState) -> Option<String> {
    (m.tone != MeterTone::Ok).then(|| format!("{} / {}", tokens_label(m.now), tokens_label(m.max)))
}

pub fn clip_status(text: &str) -> String {
    cv::clip_status(text, cv::STATUS_CLIP)
}

pub fn dots(counts: &crate::vm::orbit::AgentCounts) -> usize {
    counts.total().min(SUBAGENT_DOTS)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cols() -> Vec<Vec<usize>> {
        vec![vec![0, 1, 2], vec![3], vec![4, 5]]
    }

    #[test]
    fn step_clamps_and_crosses_columns_keeping_row() {
        let c = cols();
        assert_eq!(step(&c, None, Step::Down), Some(0));
        assert_eq!(step(&c, None, Step::Last), Some(2));
        assert_eq!(step(&c, Some(2), Step::Down), Some(2));
        assert_eq!(step(&c, Some(0), Step::Up), Some(0));
        assert_eq!(step(&c, Some(2), Step::Right), Some(3));
        assert_eq!(step(&c, Some(3), Step::Right), Some(4));
        assert_eq!(step(&c, Some(5), Step::Left), Some(3));
        assert_eq!(step(&c, Some(0), Step::Left), Some(0));
        assert_eq!(step(&c, Some(4), Step::First), Some(4));
        assert_eq!(step(&c, Some(99), Step::Down), Some(0));
        assert_eq!(step(&[], Some(1), Step::Down), None);
    }

    #[test]
    fn card_live_finds_the_open_file_span_and_no_meter_without_tokens() {
        use crate::vm::dto::Event;
        let (snap, spans) = crate::vm::fixture_orbit::load(Timestamp::now(), 2, 1);
        let mut st = MonitorState::default();
        st.apply(Event::Snapshot(Box::new(snap)));
        st.apply(Event::ToolSpans(spans));
        let live = card_live(&st, "L00", 500_000);
        assert_eq!(live.file.as_deref(), Some("file_0.rs"));
        assert_eq!(live.meter, None);
        assert_eq!(card_live(&st, "nope", 1), CardLive::default());
    }

    #[test]
    fn frozen_order_wins_over_new_sort_and_unknown_ids_go_last() {
        let state = MonitorState::from_snapshot(crate::vm::fixture::snapshot(Timestamp::now()));
        let local = crate::vm::machines::MachineInfo::local();
        let machines = crate::vm::orbit::machines_of(&local, &state, &[]);
        let sessions = crate::vm::orbit::build_sessions(&machines, &std::collections::HashSet::new(), Timestamp::now());
        let mut b = Board { columns: [vec![0, 1, 2], vec![], vec![], vec![]] };
        let order: Vec<String> = [2, 0].iter().map(|&i| sessions[i].id.clone()).collect();
        apply_freeze(&mut b, &sessions, &order);
        assert_eq!(b.columns[0], [2, 0, 1]);
        apply_freeze(&mut b, &sessions, &[]);
        assert_eq!(b.columns[0], [2, 0, 1]);
    }

    #[test]
    fn tokens_format() {
        assert_eq!(tokens_label(999), "999");
        assert_eq!(tokens_label(412_000), "412k");
        assert_eq!(tokens_label(1_500_000), "1.5M");
    }

    #[test]
    fn lane_rows_split_active_and_ended() {
        let l = vec![
            LaneView { key: "a".into(), active: vec![0, 1], ended: vec![2], ..Default::default() },
            LaneView { key: "b".into(), active: vec![3], ..Default::default() },
        ];
        assert_eq!(
            lane_rows(&l),
            [LaneRow::Head(0), LaneRow::Card(0), LaneRow::Card(1), LaneRow::EndedHead(0), LaneRow::Card(2), LaneRow::Head(1), LaneRow::Card(3)]
        );
    }
}
