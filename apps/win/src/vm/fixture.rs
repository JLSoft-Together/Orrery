use super::dto::{Activity, ActivityData, Agent, Event, LimitWindow, PlanLimits, ResourceTotals, Resources, Snapshot, Terminal};
use super::dto_marks::{PortConflict, PortHolder};
use super::source::{Conn, SessionSource, SourceMsg};
use async_channel::Sender;
use jiff::{SignedDuration, Timestamp};

pub struct FixtureSource {
    now: Timestamp,
}

impl FixtureSource {
    pub fn new() -> FixtureSource {
        FixtureSource { now: Timestamp::now() }
    }

    pub fn at(now: Timestamp) -> FixtureSource {
        FixtureSource { now }
    }
}

impl Default for FixtureSource {
    fn default() -> Self {
        FixtureSource::new()
    }
}

pub(super) fn ago(now: Timestamp, secs: i64) -> Option<String> {
    Some(now.checked_sub(SignedDuration::from_secs(secs)).unwrap_or(now).to_string())
}

pub(super) fn ahead(now: Timestamp, secs: i64) -> Option<String> {
    Some(now.checked_add(SignedDuration::from_secs(secs)).unwrap_or(now).to_string())
}

pub(super) struct Spec<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub cwd: &'a str,
    pub branch: &'a str,
    pub status: &'a str,
    pub provider: &'a str,
    pub age: i64,
}

pub(super) fn term(now: Timestamp, s: Spec<'_>) -> Terminal {
    let Spec { id, title, cwd, branch, status, provider, age } = s;
    Terminal {
        id: id.into(),
        title: title.into(),
        cwd: Some(cwd.into()),
        git_branch: Some(branch.into()),
        status: status.into(),
        provider: Some(provider.into()),
        last_activity_at: ago(now, age),
        waiting_for: (status == "waiting").then(|| "Bash".to_owned()),
        claude_version: (provider == "claude").then(|| "2.1.289".to_owned()),
        ..Default::default()
    }
}

pub(super) fn main_agent(id: &str, model: &str, status: &str) -> Agent {
    Agent { id: format!("{id}-main"), terminal_id: id.into(), role: "main".into(), model: Some(model.into()), status: status.into(), ..Default::default() }
}

pub(super) fn tool(now: Timestamp, id: &str, t: &str, tool: &str, title: &str, age: i64) -> Activity {
    Activity {
        id: id.into(),
        at: ago(now, age).unwrap_or_default(),
        kind: "tool.started".into(),
        terminal_id: Some(t.into()),
        data: Some(ActivityData { tool: Some(tool.into()), title: Some(title.into()), ..Default::default() }),
        ..Default::default()
    }
}

pub fn snapshot(now: Timestamp) -> Snapshot {
    let w = "/Users/dev/work";
    Snapshot {
        terminals: vec![
            term(now, Spec { id: "t-rail", title: "Fix rail fold state", cwd: &format!("{w}/orrery"), branch: "feat/native-ui", status: "working", provider: "claude", age: 120 }),
            term(now, Spec { id: "t-review", title: "Review SPEC-04", cwd: &format!("{w}/orrery"), branch: "feat/native-ui", status: "waiting", provider: "codex", age: 540 }),
            Terminal {
                note: Some("Ship after the SPEC-04 review lands".into()),
                ..term(now, Spec { id: "t-log", title: "Update changelog", cwd: &format!("{w}/orrery"), branch: "master", status: "idle", provider: "claude", age: 3600 })
            },
        ],
        agents: vec![
            Agent {
                current_tool: Some("Bash".into()),
                current_tool_summary: Some("cargo test -p core-vm rail".into()),
                current_tool_started_at: ago(now, 30),
                ..main_agent("t-rail", "claude-opus-4-7", "working")
            },
            Agent {
                current_tool: Some("Bash".into()),
                current_tool_summary: Some("npm run qa".into()),
                current_tool_started_at: ago(now, 540),
                ..main_agent("t-review", "gpt-5-codex", "waiting")
            },
            main_agent("t-log", "claude-sonnet-4-6", "idle"),
            Agent {
                id: "t-rail-sub1".into(),
                parent_id: Some("t-rail-main".into()),
                terminal_id: "t-rail".into(),
                role: "subagent".into(),
                kind: Some("Explore".into()),
                description: Some("Map rail prefs".into()),
                status: "working".into(),
                current_tool: Some("Grep".into()),
                ..Default::default()
            },
            Agent {
                id: "t-rail-sub2".into(),
                parent_id: Some("t-rail-main".into()),
                terminal_id: "t-rail".into(),
                role: "subagent".into(),
                kind: Some("Plan".into()),
                description: Some("Plan fold storage".into()),
                status: "completed".into(),
                ..Default::default()
            },
        ],
        activity: vec![
            tool(now, "a1", "t-rail", "Read", "src/rail/fold.rs", 110),
            tool(now, "a2", "t-rail", "Read", "src/rail/prefs.rs", 100),
            tool(now, "a3", "t-rail", "Update", "src/rail/fold.rs", 80),
            Activity {
                id: "a4".into(),
                at: ago(now, 60).unwrap_or_default(),
                kind: "agent.started".into(),
                terminal_id: Some("t-rail".into()),
                agent_id: Some("t-rail-sub1".into()),
                data: Some(ActivityData { agent_type: Some("Explore".into()), description: Some("Map rail prefs".into()), ..Default::default() }),
            },
            tool(now, "a5", "t-rail", "Bash", "cargo test -p core-vm rail", 30),
            Activity {
                id: "a6".into(),
                at: ago(now, 20).unwrap_or_default(),
                kind: "terminal.status".into(),
                terminal_id: Some("t-rail".into()),
                data: Some(ActivityData { to: Some("waiting".into()), waiting_for: Some("Bash".into()), ..Default::default() }),
                ..Default::default()
            },
        ],
        limits: Some(PlanLimits {
            five_hour: Some(LimitWindow { used_pct: 42.0, resets_at: ahead(now, 7200) }),
            seven_day: Some(LimitWindow { used_pct: 18.0, resets_at: ahead(now, 4 * 86_400) }),
            ..Default::default()
        }),
        codex_limits: Some(PlanLimits { five_hour: Some(LimitWindow { used_pct: 78.0, resets_at: ahead(now, 2400) }), plan: Some("plus".into()), ..Default::default() }),
        resources: Some(Resources { totals: Some(ResourceTotals { ram_bytes: 1.2e9 }), conflicts: vec![port_conflict(now)] }),
        usage: Some(super::fixture_orbit::usage(now)),
        snoozes: None,
    }
}

pub fn port_conflict(now: Timestamp) -> PortConflict {
    let holder = PortHolder { pid: 48213, name: "node".into(), session_id: Some("t-log".into()) };
    PortConflict { port: 5173, session_id: "t-rail".into(), at: (now.as_millisecond() - 45_000) as f64, holder: Some(holder) }
}

pub const SCREEN_RAIL: &str = "\x1b[90mClaude Code v2.1.289   opus   ~/work/orrery\x1b[0m\r\n\r\n\x1b[34m>\x1b[0m the rail forgets its fold state after a restart, please fix\r\n\r\n\x1b[32m\u{25cf}\x1b[0m Reading the fold state first.\r\n\x1b[32m\u{25cf}\x1b[0m Read(src/rail/fold.rs) \x1b[90m48 lines\x1b[0m\r\n\x1b[32m\u{25cf}\x1b[0m Read(src/rail/prefs.rs) \x1b[90m31 lines\x1b[0m\r\n\x1b[32m\u{25cf}\x1b[0m Update(src/rail/fold.rs)\r\n  \x1b[90m\u{2514} Added 3 lines, removed 1 line\x1b[0m\r\n    \x1b[90m41\x1b[0m  \x1b[31m- let open = HashSet::new();\x1b[0m\r\n    \x1b[90m41\x1b[0m  \x1b[32m+ let open = prefs.load(\"rail.fold.v2\")\x1b[0m\r\n    \x1b[90m42\x1b[0m  \x1b[32m+     .unwrap_or_default();\x1b[0m\r\n    \x1b[90m43\x1b[0m  \x1b[32m+ prefs.bump_if_stale(&open);\x1b[0m\r\n\r\n\x1b[33m\u{25cf}\x1b[0m Bash(cargo test -p core-vm rail)\r\n\x1b[33m\u{256d}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{256e}\x1b[0m\r\n\x1b[33m\u{2502}\x1b[0m Run this command?                  \x1b[33m\u{2502}\x1b[0m\r\n\x1b[33m\u{2502}\x1b[0m \x1b[33m> 1. Yes\x1b[0m                           \x1b[33m\u{2502}\x1b[0m\r\n\x1b[33m\u{2502}\x1b[0m   2. Yes, and don't ask again      \x1b[33m\u{2502}\x1b[0m\r\n\x1b[33m\u{2502}\x1b[0m   3. No, tell Claude what to do    \x1b[33m\u{2502}\x1b[0m\r\n\x1b[33m\u{2570}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{256f}\x1b[0m\r\n";

pub const SCREEN_CROP: &str = "\x1b[90mClaude Code v2.1.289   opus   ~/work/photo-app\x1b[0m\r\n\r\n\x1b[34m>\x1b[0m app crashes when cropping a 48MP image\r\n\r\n\x1b[32m\u{25cf}\x1b[0m Grep(\"decodeRegion\") \x1b[90m6 matches\x1b[0m\r\n\x1b[32m\u{25cf}\x1b[0m Read(app/crop/Decoder.kt) \x1b[90m120 lines\x1b[0m\r\n\x1b[32m\u{25cf}\x1b[0m Large images are decoded whole on the main thread,\r\n  switching to region decoding.\r\n\r\n\x1b[33m\u{25cf}\x1b[0m Question: max long edge in px?\r\n\x1b[33m  > 1. 4096\x1b[0m\r\n    2. 6000\r\n    3. Enter another number\r\n";

pub fn screens() -> Vec<(String, String)> {
    vec![("t-rail".into(), SCREEN_RAIL.into()), ("t-crop".into(), SCREEN_CROP.into())]
}

impl SessionSource for FixtureSource {
    fn start(self: Box<Self>, tx: Sender<SourceMsg>) {
        let events = vec![Event::Snapshot(Box::new(snapshot(self.now))), Event::ToolSpans(super::fixture_orbit::spans(self.now))];
        let mut msgs = vec![SourceMsg::Conn(Conn::Fixture), SourceMsg::Events(events)];
        msgs.extend(screens().into_iter().map(|(terminal_id, ansi)| SourceMsg::Screen { terminal_id, ansi }));
        for m in msgs {
            if tx.try_send(m).is_err() {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::state::MonitorState;
    use crate::vm::tree::build;

    #[test]
    fn fixture_builds_wireframe_tree() {
        let now = Timestamp::now();
        let tree = build(&MonitorState::from_snapshot(snapshot(now)), now);
        let local = &tree.machines[0];
        let names: Vec<&str> = local.projects.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["orrery"]);
        assert_eq!(tree.waiting, 1);
        assert_eq!(local.projects[0].worktrees[0].sessions[0].agents.len(), 1);
    }

    #[test]
    fn fixture_source_sends_snapshot_and_screens() {
        let (tx, rx) = async_channel::unbounded();
        Box::new(FixtureSource::new()).start(tx);
        assert_eq!(rx.try_recv().ok(), Some(SourceMsg::Conn(Conn::Fixture)));
        assert!(matches!(rx.try_recv(), Ok(SourceMsg::Events(_))));
        assert!(matches!(rx.try_recv(), Ok(SourceMsg::Screen { .. })));
    }
}
