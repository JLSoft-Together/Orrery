use super::orbit::{OrbitFilter, OrbitSession, rank};
use std::collections::HashSet;

pub const MAX_AGENT_ROWS: usize = 12;

#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    pub key: String,
    pub project: String,
    pub path: String,
    pub machine_name: Option<String>,
    pub sessions: Vec<usize>,
    pub needs: usize,
    pub running: usize,
    freshest: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrbitRow {
    Lane(usize),
    Session(usize),
    Agent { session: usize, agent: usize },
    More { session: usize, hidden: usize },
}

pub fn lane_key(s: &OrbitSession) -> String {
    format!("{}|{}", s.machine, s.project_path)
}

pub fn lanes(sessions: &[OrbitSession], filter: &OrbitFilter) -> Vec<Lane> {
    let mut out: Vec<Lane> = Vec::new();
    for (i, s) in sessions.iter().enumerate().filter(|(_, s)| filter.accepts(s)) {
        let key = lane_key(s);
        let lane = match out.iter().position(|l| l.key == key) {
            Some(p) => &mut out[p],
            None => {
                out.push(Lane {
                    key,
                    project: s.project.clone(),
                    path: s.project_path.clone(),
                    machine_name: s.machine_name.clone(),
                    sessions: Vec::new(),
                    needs: 0,
                    running: 0,
                    freshest: i64::MAX,
                });
                out.last_mut().expect("pushed")
            }
        };
        lane.sessions.push(i);
        lane.needs += usize::from(s.needs_owner());
        lane.running += usize::from(s.status == super::status::Status::Working);
        lane.freshest = lane.freshest.min(s.idle_secs.unwrap_or(i64::MAX));
    }
    for l in &mut out {
        l.sessions.sort_by_key(|&i| {
            let s = &sessions[i];
            (!s.pinned, rank(s.status), s.idle_secs.unwrap_or(i64::MAX), s.id.clone())
        });
    }
    out.sort_by(|a, b| b.needs.cmp(&a.needs).then(a.freshest.cmp(&b.freshest)).then_with(|| a.project.cmp(&b.project)).then_with(|| a.key.cmp(&b.key)));
    out
}

pub fn agents_open(s: &OrbitSession, toggled: &HashSet<String>) -> bool {
    let active = s.counts.working + s.counts.waiting + s.counts.error > 0;
    active != toggled.contains(&s.id)
}

pub fn rows(sessions: &[OrbitSession], lanes: &[Lane], toggled: &HashSet<String>) -> Vec<OrbitRow> {
    let mut out = Vec::with_capacity(sessions.len() * 2 + lanes.len());
    for (li, l) in lanes.iter().enumerate() {
        out.push(OrbitRow::Lane(li));
        for &si in &l.sessions {
            out.push(OrbitRow::Session(si));
            let s = &sessions[si];
            if s.agents.is_empty() || !agents_open(s, toggled) {
                continue;
            }
            let shown = s.agents.len().min(MAX_AGENT_ROWS);
            out.extend((0..shown).map(|agent| OrbitRow::Agent { session: si, agent }));
            if s.agents.len() > shown {
                out.push(OrbitRow::More { session: si, hidden: s.agents.len() - shown });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::fixture::snapshot;
    use crate::vm::fixture_peers::peers;
    use crate::vm::machines::MachineInfo;
    use crate::vm::orbit::{StatusFilter, build_sessions, counts_by_filter, machines_of};
    use crate::vm::state::MonitorState;
    use crate::vm::status::Status;
    use crate::vm::tree::Provider;

    fn sessions(pinned: &[&str]) -> Vec<OrbitSession> {
        let now = jiff::Timestamp::now();
        let state = MonitorState::from_snapshot(snapshot(now));
        let local = MachineInfo::local();
        let peers = peers(now);
        let pinned: HashSet<String> = pinned.iter().map(|s| (*s).to_owned()).collect();
        build_sessions(&machines_of(&local, &state, &peers), &pinned, now)
    }

    #[test]
    fn lanes_put_needs_first_and_pinned_on_top() {
        let all = sessions(&["t-log"]);
        assert_eq!(all.len(), 8);
        let l = lanes(&all, &OrbitFilter::default());
        assert!(l[0].needs > 0);
        let orrery = l.iter().find(|l| l.project == "orrery" && l.machine_name.is_none()).expect("orrery lane");
        assert_eq!(all[orrery.sessions[0]].id, "t-log");
        assert_eq!(all[orrery.sessions[1]].status, Status::Waiting);
        let counts = counts_by_filter(&all);
        assert_eq!(counts[&StatusFilter::All], 8);
        assert_eq!(counts[&StatusFilter::Needs], all.iter().filter(|s| s.needs_owner()).count());
    }

    #[test]
    fn filters_by_status_provider_and_folded_query() {
        let all = sessions(&[]);
        let f = OrbitFilter { status: StatusFilter::Running, ..Default::default() };
        assert!(lanes(&all, &f).iter().flat_map(|l| &l.sessions).all(|&i| all[i].status == Status::Working));
        let f = OrbitFilter { provider: Some(Provider::Codex), ..Default::default() };
        assert!(lanes(&all, &f).iter().flat_map(|l| &l.sessions).all(|&i| all[i].provider == Provider::Codex));
        let f = OrbitFilter { query: "RÀIL".into(), ..Default::default() };
        let hit: Vec<&str> = lanes(&all, &f).iter().flat_map(|l| &l.sessions).map(|&i| all[i].id.as_str()).collect();
        assert_eq!(hit, ["t-rail"]);
        let f = OrbitFilter { query: "mac-mini crop".into(), ..Default::default() };
        assert_eq!(lanes(&all, &f).len(), 1);
    }

    #[test]
    fn rows_expand_active_agents_and_toggle() {
        let all = sessions(&[]);
        let l = lanes(&all, &OrbitFilter::default());
        let r = rows(&all, &l, &HashSet::new());
        let agents = r.iter().filter(|r| matches!(r, OrbitRow::Agent { .. })).count();
        assert!(agents >= 2);
        let mut t = HashSet::new();
        t.insert("t-rail".to_owned());
        let fewer = rows(&all, &l, &t);
        assert!(fewer.len() < r.len());
        assert_eq!(r.iter().filter(|r| matches!(r, OrbitRow::Lane(_))).count(), l.len());
    }
}
