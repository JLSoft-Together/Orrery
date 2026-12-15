use super::dto::{Agent, GitDiffStat, Snapshot};
use super::fixture::{Spec, ago, main_agent, term, tool};
use super::machines::{AnswerChoice, MachineInfo, MachineLink, MachineReach, PeerMachine, PeerRole, PendingQuestion, QuestionKind, Questions};
use super::state::MonitorState;
use jiff::Timestamp;

fn question(id: &str, session: &str, kind: QuestionKind, prompt: &str, detail: Option<&str>, choices: &[(&str, &str)]) -> PendingQuestion {
    PendingQuestion {
        id: id.into(),
        session_id: session.into(),
        kind,
        prompt: prompt.into(),
        detail: detail.map(Into::into),
        choices: choices.iter().map(|(k, l)| AnswerChoice::new(k, l)).collect(),
    }
}

fn one(q: PendingQuestion) -> Questions {
    Questions::from([(q.session_id.clone(), q)])
}

pub fn local_questions() -> Questions {
    one(question(
        "q-review",
        "t-review",
        QuestionKind::Permission,
        "Codex wants to run a command in worktree feat/native-ui.",
        Some("cargo test --locked -j 4 -p core-vm"),
        &[("1", "Allow"), ("2", "Allow and remember"), ("3", "Deny")],
    ))
}

fn mini(now: Timestamp) -> PeerMachine {
    let w = "/Users/mini/work";
    let mut rate = term(now, Spec { id: "t-rate", title: "Add rate limit", cwd: &format!("{w}/api-server"), branch: "main", status: "idle", provider: "codex", age: 10_800 });
    rate.diff = Some(GitDiffStat { files: 4, insertions: 86, deletions: 12 });
    let snap = Snapshot {
        terminals: vec![
            term(
                now,
                Spec {
                    id: "t-crop",
                    title: "Crash on large image crop",
                    cwd: &format!("{w}/photo-app"),
                    branch: "fix/crop-crash",
                    status: "waiting",
                    provider: "claude",
                    age: 240,
                },
            ),
            term(
                now,
                Spec { id: "t-ios", title: "iOS build signing error", cwd: &format!("{w}/photo-app"), branch: "fix/crop-crash", status: "error", provider: "claude", age: 1320 },
            ),
            rate,
            term(now, Spec { id: "t-price", title: "Pricing page", cwd: &format!("{w}/landing"), branch: "main", status: "working", provider: "claude", age: 12 }),
        ],
        agents: vec![
            main_agent("t-crop", "claude-opus-4-7", "waiting"),
            main_agent("t-ios", "claude-sonnet-4-6", "error"),
            main_agent("t-rate", "gpt-5-codex", "idle"),
            main_agent("t-price", "claude-haiku-4-5", "working"),
            Agent {
                id: "t-crop-sub1".into(),
                parent_id: Some("t-crop-main".into()),
                terminal_id: "t-crop".into(),
                role: "subagent".into(),
                kind: Some("Plan".into()),
                description: Some("Decode by region".into()),
                status: "working".into(),
                current_tool: Some("Read".into()),
                ..Default::default()
            },
        ],
        activity: vec![tool(now, "b1", "t-crop", "Grep", "decodeRegion", 200), tool(now, "b2", "t-crop", "Read", "app/crop/Decoder.kt", 180)],
        ..Default::default()
    };
    let q = question("q-crop", "t-crop", QuestionKind::Question, "Max long edge in px when decoding 48MP images?", None, &[("1", "4096"), ("2", "6000"), ("3", "Other")]);
    PeerMachine {
        info: MachineInfo {
            id: "mac-mini".into(),
            name: "mac-mini".into(),
            link: MachineLink::Lan,
            reach: MachineReach::Online,
            role: Some(PeerRole::Full),
            last_seen: ago(now, 5),
        },
        state: MonitorState::from_snapshot(snap),
        questions: one(q),
    }
}

fn win_pc(now: Timestamp) -> PeerMachine {
    let snap = Snapshot {
        terminals: vec![term(now, Spec { id: "w-docs", title: "Docs sweep", cwd: "C:\\work\\docs", branch: "main", status: "stale", provider: "claude", age: 7200 })],
        agents: vec![main_agent("w-docs", "claude-sonnet-4-6", "idle")],
        ..Default::default()
    };
    PeerMachine {
        info: MachineInfo {
            id: "win-pc".into(),
            name: "win-pc".into(),
            link: MachineLink::Relay,
            reach: MachineReach::Offline,
            role: Some(PeerRole::Chat),
            last_seen: ago(now, 7200),
        },
        state: MonitorState::from_snapshot(snap),
        questions: Questions::new(),
    }
}

pub fn peers(now: Timestamp) -> Vec<PeerMachine> {
    vec![mini(now), win_pc(now)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peers_match_wireframe() {
        let p = peers(Timestamp::now());
        assert_eq!(p.len(), 2);
        assert_eq!(p[0].state.terminals.len(), 4);
        assert!(p[0].info.can_open_pane());
        assert!(!p[1].info.can_answer());
        assert_eq!(p[0].questions["t-crop"].choices.len(), 3);
        assert_eq!(local_questions()["t-review"].kind, QuestionKind::Permission);
    }
}
