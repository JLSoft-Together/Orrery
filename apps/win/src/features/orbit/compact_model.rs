use crate::vm::state::MonitorState;
use core_vm::derive::compact::{CompactInput, CompactTerminal, CompactView, compact_view};

pub const DETAIL_MAX: usize = 22;

pub fn clip_detail(s: &str) -> String {
    if s.chars().count() <= DETAIL_MAX {
        return s.to_owned();
    }
    let head: String = s.chars().take(DETAIL_MAX - 1).collect();
    format!("{head}\u{2026}")
}

pub fn terminals_of(state: &MonitorState) -> Vec<CompactTerminal> {
    state
        .terminals
        .iter()
        .map(|t| CompactTerminal {
            id: t.id.clone(),
            title: t.title.clone(),
            alias: t.alias.clone(),
            status: t.status.clone(),
            status_since: t.status_since.clone(),
            waiting_for: t.waiting_for.clone(),
            git_branch: t.git_branch.clone(),
            process_id: t.process_id.map(f64::from),
            ..Default::default()
        })
        .collect()
}

pub fn build(state: &MonitorState, snoozed_until: &dyn Fn(&str) -> Option<i64>, now_ms: i64) -> CompactView {
    let terminals = terminals_of(state);
    let tool_of = |id: &str| state.main_agent(id).and_then(|a| a.current_tool.clone());
    let until = |id: &str| snoozed_until(id).map(|v| v as f64);
    compact_view(&CompactInput { now_ms: now_ms as f64, terminals: &terminals, jobs: &[], tool_of: &tool_of, snoozed_until: &until })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::dto::Terminal;

    fn state(items: &[(&str, &str, &str)]) -> MonitorState {
        let mut s = MonitorState::default();
        for (id, status, since) in items {
            s.terminals.push(Terminal { id: (*id).into(), title: (*id).into(), status: (*status).into(), status_since: Some((*since).into()), ..Default::default() });
        }
        s
    }

    #[test]
    fn groups_split_by_status_and_snoozed_waits_sink() {
        let s = state(&[("w1", "waiting", "2026-01-01T00:00:00Z"), ("w2", "waiting", "2026-01-01T00:01:00Z"), ("r", "working", "2026-01-01T00:00:00Z"), ("i", "idle", "2026-01-01T00:00:00Z")]);
        let now = jiff::Timestamp::now().as_millisecond();
        let v = build(&s, &|id| (id == "w1").then_some(now + 60_000), now);
        assert_eq!(v.waiting.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["w2", "w1"]);
        assert_eq!(v.working.len(), 1);
        assert_eq!(v.others.len(), 1);
        assert_eq!(v.active_waiting as usize, 1);
    }

    #[test]
    fn long_wait_flags_after_five_minutes_and_empty_is_empty() {
        let now = jiff::Timestamp::now();
        let old = now.checked_sub(jiff::SignedDuration::from_secs(6 * 60)).unwrap().to_string();
        let fresh = now.to_string();
        let v = build(&state(&[("a", "waiting", &old), ("b", "waiting", &fresh)]), &|_| None, now.as_millisecond());
        assert!(v.waiting.iter().find(|r| r.id == "a").unwrap().long);
        assert!(!v.waiting.iter().find(|r| r.id == "b").unwrap().long);
        let e = build(&MonitorState::default(), &|_| None, now.as_millisecond());
        assert!(e.waiting.is_empty() && e.working.is_empty() && e.others.is_empty());
    }

    #[test]
    fn detail_is_clipped_to_22_chars() {
        assert_eq!(clip_detail("short"), "short");
        assert_eq!(clip_detail(&"x".repeat(40)).chars().count(), DETAIL_MAX);
    }

    #[test]
    fn many_sessions_stay_grouped() {
        let items: Vec<(String, &str)> = (0..50).map(|i| (format!("s{i}"), ["waiting", "working", "idle"][i % 3])).collect();
        let refs: Vec<(&str, &str, &str)> = items.iter().map(|(id, st)| (id.as_str(), *st, "2026-01-01T00:00:00Z")).collect();
        let v = build(&state(&refs), &|_| None, jiff::Timestamp::now().as_millisecond());
        assert_eq!(v.waiting.len() + v.working.len() + v.others.len(), 50);
    }
}
