use super::dto::{Agent, Event, Snapshot, ToolSpan, UsageBucket, UsageScan, UsageSnapshot};
use super::fixture::{Spec, ago, main_agent, term};
use super::source::{Conn, SessionSource, SourceMsg};
use async_channel::Sender;
use jiff::{SignedDuration, Timestamp, tz::TimeZone};

pub(super) struct SpanSpec<'a> {
    pub id: &'a str,
    pub terminal: &'a str,
    pub agent: &'a str,
    pub tool: &'a str,
    pub ago: i64,
    pub secs: Option<i64>,
    pub path: Option<(&'a str, &'a str)>,
}

pub(super) fn span(now: Timestamp, s: SpanSpec<'_>) -> ToolSpan {
    ToolSpan {
        id: s.id.into(),
        terminal_id: s.terminal.into(),
        agent_id: s.agent.into(),
        tool: s.tool.into(),
        start: ago(now, s.ago).unwrap_or_default(),
        end: s.secs.and_then(|d| ago(now, s.ago - d)),
        outcome: s.secs.map(|_| if s.tool == "Bash" && s.ago > 300 { "error".into() } else { "ok".into() }),
        path: s.path.map(|(p, _)| p.to_owned()),
        access: s.path.map(|(_, a)| a.to_owned()),
    }
}

type RawSpan<'a> = (&'a str, &'a str, &'a str, &'a str, i64, Option<i64>, Option<(&'a str, &'a str)>);

pub fn spans(now: Timestamp) -> Vec<ToolSpan> {
    let w = "/Users/dev/work/orrery/apps/win/src";
    let f = |n: &str| format!("{w}/{n}");
    let (fold, prefs, rows) = (f("features/rail/fold.rs"), f("vm/prefs.rs"), f("features/rail/rows.rs"));
    let raw: Vec<RawSpan<'_>> = vec![
        ("s1", "t-rail", "t-rail-main", "Read", 1400, Some(2), Some((fold.as_str(), "read"))),
        ("s2", "t-rail", "t-rail-main", "Read", 1300, Some(3), Some((prefs.as_str(), "read"))),
        ("s3", "t-rail", "t-rail-sub2", "Grep", 1100, Some(20), None),
        ("s4", "t-rail", "t-rail-sub2", "Read", 1000, Some(6), Some((rows.as_str(), "read"))),
        ("s5", "t-rail", "t-rail-main", "Edit", 700, Some(4), Some((fold.as_str(), "edit"))),
        ("s6", "t-rail", "t-rail-main", "Bash", 600, Some(90), None),
        ("s7", "t-rail", "t-rail-sub1", "Grep", 240, Some(12), None),
        ("s8", "t-rail", "t-rail-sub1", "Read", 180, Some(5), Some((prefs.as_str(), "read"))),
        ("s9", "t-rail", "t-rail-main", "Edit", 90, Some(3), Some((prefs.as_str(), "edit"))),
        ("s10", "t-rail", "t-rail-sub1", "Grep", 25, None, None),
        ("s11", "t-review", "t-review-main", "Read", 800, Some(10), None),
        ("s12", "t-review", "t-review-main", "Bash", 560, Some(20), None),
        ("s13", "t-log", "t-log-main", "Edit", 3700, Some(5), None),
        ("s14", "t-review", "t-review-main", "Edit", 400, Some(2), Some((prefs.as_str(), "edit"))),
    ];
    raw.into_iter().map(|(id, terminal, agent, tool, ago, secs, path)| span(now, SpanSpec { id, terminal, agent, tool, ago, secs, path })).collect()
}

fn day(now: Timestamp, back: i64) -> String {
    now.checked_sub(SignedDuration::from_hours(24 * back)).unwrap_or(now).to_zoned(TimeZone::system()).strftime("%Y-%m-%d").to_string()
}

pub fn usage(now: Timestamp) -> UsageSnapshot {
    let w = "/Users/dev/work";
    let mut buckets = Vec::new();
    for back in 0..14i64 {
        for (model, project, scale) in [("claude-opus-4-7", "orrery", 3u64), ("claude-sonnet-4-6", "photo-app", 2), ("gpt-5-codex", "api-server", 1)] {
            let n = (14 - back as u64) * scale + (back as u64 % 3);
            let d = day(now, back);
            buckets.push(UsageBucket {
                key: format!("{d}|{model}|{project}"),
                day: d,
                model: model.into(),
                project: format!("{w}/{project}"),
                messages: n * 7,
                input: n * 1_900,
                output: n * 4_100,
                cache_write_5m: n * 12_000,
                cache_write_1h: n * 3_000,
                cache_read: n * 95_000,
            });
        }
    }
    UsageSnapshot { buckets, scan: UsageScan { state: "done".into(), files_done: 128, files_total: 128 } }
}

pub fn load(now: Timestamp, sessions: usize, agents: usize) -> (Snapshot, Vec<ToolSpan>) {
    let statuses = ["working", "waiting", "idle", "working", "error", "idle"];
    let mut snap = Snapshot::default();
    let mut spans = Vec::new();
    for i in 0..sessions {
        let id = format!("L{i:02}");
        let status = statuses[i % statuses.len()];
        let cwd = format!("/Users/dev/load/project-{}", i % 8);
        let title = format!("Load session {i}");
        let provider = if i % 4 == 3 { "codex" } else { "claude" };
        snap.terminals.push(term(now, Spec { id: &id, title: &title, cwd: &cwd, branch: "main", status, provider, age: 5 + i as i64 * 37 }));
        let main = format!("{id}-main");
        snap.agents.push(main_agent(&id, if provider == "codex" { "gpt-5-codex" } else { "claude-opus-4-7" }, status));
        for a in 0..agents {
            let aid = format!("{id}-a{a}");
            let parent = if a > 0 && a % 3 == 0 { format!("{id}-a{}", a - 1) } else { main.clone() };
            let st = ["working", "completed", "working", "waiting", "completed", "error"][a % 6];
            snap.agents.push(Agent {
                id: aid.clone(),
                parent_id: Some(parent),
                terminal_id: id.clone(),
                role: "subagent".into(),
                kind: Some("Explore".into()),
                description: Some(format!("Task {a} of {id}")),
                status: st.into(),
                current_tool: (st == "working").then(|| "Grep".to_owned()),
                ..Default::default()
            });
            for k in 0..8i64 {
                let sid = format!("{aid}-s{k}");
                let path = format!("/Users/dev/load/project-{}/src/file_{k}.rs", i % 8);
                let access = if k % 3 == 0 { "edit" } else { "read" };
                let ago = 30 + k * 70 + a as i64 * 11;
                spans.push(span(now, SpanSpec { id: &sid, terminal: &id, agent: &aid, tool: "Read", ago, secs: (k > 0).then_some(8), path: Some((&path, access)) }));
            }
        }
    }
    snap.usage = Some(usage(now));
    (snap, spans)
}

pub const CHURN: std::time::Duration = std::time::Duration::from_millis(300);

pub struct LoadSource {
    sessions: usize,
    agents: usize,
}

impl LoadSource {
    pub fn new(sessions: usize, agents: usize) -> LoadSource {
        LoadSource { sessions, agents }
    }
}

pub fn churn(now: Timestamp, tick: u64, sessions: usize, agents: usize) -> Vec<Event> {
    let i = (tick as usize * 7) % sessions.max(1);
    let a = (tick as usize) % agents.max(1);
    let id = format!("L{i:02}");
    let mut patch = serde_json::Map::new();
    patch.insert("id".into(), format!("{id}-a{a}").into());
    patch.insert("status".into(), ["working", "completed", "waiting"][tick as usize % 3].into());
    patch.insert("currentTool".into(), ["Read", "Grep", "Edit", "Bash"][tick as usize % 4].into());
    let mut term = serde_json::Map::new();
    term.insert("id".into(), id.clone().into());
    term.insert("lastActivityAt".into(), now.to_string().into());
    let s = span(now, SpanSpec { id: &format!("churn-{tick}"), terminal: &id, agent: &format!("{id}-a{a}"), tool: "Read", ago: 1, secs: Some(1), path: None });
    vec![Event::AgentPatch(patch), Event::TerminalPatch(term), Event::ToolSpan(s)]
}

impl SessionSource for LoadSource {
    fn start(self: Box<Self>, tx: Sender<SourceMsg>) {
        let now = Timestamp::now();
        let (snap, spans) = load(now, self.sessions, self.agents);
        let first = [SourceMsg::Conn(Conn::Fixture), SourceMsg::Events(vec![Event::Snapshot(Box::new(snap)), Event::ToolSpans(spans)])];
        for m in first {
            if tx.try_send(m).is_err() {
                return;
            }
        }
        let (sessions, agents) = (self.sessions, self.agents);
        let spawned = std::thread::Builder::new().name("orrery-load".into()).spawn(move || {
            let mut tick = 0u64;
            loop {
                std::thread::sleep(CHURN);
                tick += 1;
                if tx.send_blocking(SourceMsg::Events(churn(Timestamp::now(), tick, sessions, agents))).is_err() {
                    return;
                }
            }
        });
        if let Err(e) = spawned {
            eprintln!("orrery-win: load thread: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_fixture_has_requested_shape() {
        let (snap, spans) = load(Timestamp::now(), 30, 6);
        assert_eq!(snap.terminals.len(), 30);
        assert_eq!(snap.agents.len(), 30 * 7);
        assert_eq!(spans.len(), 30 * 6 * 8);
        assert_eq!(usage(Timestamp::now()).buckets.len(), 42);
        let ev = churn(Timestamp::now(), 3, 30, 6);
        assert_eq!(ev.len(), 3);
        assert!(matches!(&ev[2], Event::ToolSpan(s) if s.terminal_id == "L21"));
    }
}
