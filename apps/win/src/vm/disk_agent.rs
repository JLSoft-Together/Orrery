use crate::vm::channels::{bool_of, list_of, num_of, str_of};
use serde_json::Value;

pub const AGES: [u32; 4] = [0, 7, 30, 90];
pub const STRIP_AGES: [u32; 3] = [30, 60, 90];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Move {
    pub target: String,
    pub backup: String,
    pub phase: String,
    pub original_deleted: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Place {
    pub agent: String,
    pub root: String,
    pub exists: bool,
    pub link_target: Option<String>,
    pub moved: Option<Move>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub places: Vec<Place>,
    pub claude_app: Option<String>,
    pub busy: Option<String>,
    pub recovered: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Group {
    pub id: String,
    pub kind: String,
    pub cleanable: bool,
    pub idle_only: bool,
    pub files: f64,
    pub bytes: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Root {
    pub agent: String,
    pub exists: bool,
    pub files: f64,
    pub bytes: f64,
    pub groups: Vec<Group>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Scan,
    Clean,
    Strip,
    Move,
    Undo,
    Delete,
    Discard,
}

impl Op {
    pub fn channel(self) -> &'static str {
        match self {
            Op::Scan => "ccm:agentdata-scan",
            Op::Clean => "ccm:agentdata-clean",
            Op::Strip => "ccm:agentdata-strip",
            Op::Move => "ccm:agentdata-move",
            Op::Undo => "ccm:agentdata-undo",
            Op::Delete => "ccm:agentdata-delete-original",
            Op::Discard => "ccm:agentdata-discard",
        }
    }

    pub fn progress_op(self) -> &'static str {
        match self {
            Op::Scan => "scan",
            Op::Clean => "clean",
            Op::Strip => "strip",
            Op::Move => "move",
            Op::Undo => "undo",
            Op::Delete | Op::Discard => "delete",
        }
    }

    pub fn label_key(self) -> &'static str {
        phase_key(self.progress_op())
    }

    pub fn stopped_key(self, asked_to_stop: bool) -> &'static str {
        match self {
            Op::Clean if asked_to_stop => "disk.agent.stopped.clean",
            Op::Strip if asked_to_stop => "disk.agent.stopped.strip",
            Op::Delete if asked_to_stop => "disk.agent.stopped.delete",
            Op::Discard if asked_to_stop => "disk.agent.stopped.discard",
            _ => "disk.agent.err.cancelled",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    pub op: String,
    pub bytes: f64,
    pub files: f64,
    pub total: Option<f64>,
    pub phase: Option<String>,
}

impl Progress {
    pub fn fraction(&self) -> Option<f32> {
        self.total.filter(|t| *t > 0.0).map(|t| (self.bytes / t).clamp(0.0, 1.0) as f32)
    }

    pub fn phase_key(&self) -> &'static str {
        phase_key(self.phase.as_deref().unwrap_or(&self.op))
    }
}

pub fn phase_key(phase: &str) -> &'static str {
    match phase {
        "scan" => "disk.agent.phase.scan",
        "clean" => "disk.agent.phase.clean",
        "strip" => "disk.agent.phase.strip",
        "move" => "disk.agent.phase.move",
        "undo" => "disk.agent.phase.undo",
        "delete" => "disk.agent.phase.delete",
        "copy" => "disk.agent.phase.copy",
        "verify" => "disk.agent.phase.verify",
        "switch" => "disk.agent.phase.switch",
        "check" => "disk.agent.phase.check",
        "rewrite" => "disk.agent.phase.rewrite",
        _ => "disk.agent.phase.other",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Missing,
    InPlace,
    Moved,
    LinkedByHand,
    Interrupted,
    Unfinished,
}

impl Place {
    pub fn standing(&self) -> Standing {
        match self.moved.as_ref().map(|m| m.phase.as_str()) {
            Some("linked") => Standing::Moved,
            Some("interrupted") => Standing::Interrupted,
            Some(_) => Standing::Unfinished,
            None if self.link_target.is_some() => Standing::LinkedByHand,
            None if !self.exists => Standing::Missing,
            None => Standing::InPlace,
        }
    }

    pub fn allows(&self, op: Op) -> bool {
        let standing = self.standing();
        match op {
            Op::Scan => true,
            Op::Clean => self.exists && self.link_target.is_none(),
            Op::Strip => self.agent == "claude" && self.exists,
            Op::Move => standing == Standing::InPlace,
            Op::Undo => standing == Standing::Moved && self.link_target.is_some(),
            Op::Delete => standing == Standing::Moved && self.moved.as_ref().is_some_and(|m| !m.original_deleted),
            Op::Discard => standing == Standing::Interrupted,
        }
    }
}

fn owned(v: &Value, key: &str) -> String {
    str_of(v, key).unwrap_or("").to_owned()
}

pub fn parse_state(v: &Value) -> Option<State> {
    v.get("places")?.as_array()?;
    Some(State {
        places: list_of(v, "places")
            .iter()
            .filter_map(|p| {
                Some(Place {
                    agent: str_of(p, "agent")?.to_owned(),
                    root: owned(p, "root"),
                    exists: bool_of(p, "exists"),
                    link_target: str_of(p, "linkTarget").map(str::to_owned),
                    moved: p.get("move").filter(|m| m.is_object()).map(|m| Move { target: owned(m, "target"), backup: owned(m, "backup"), phase: owned(m, "phase"), original_deleted: bool_of(m, "originalDeleted") }),
                })
            })
            .collect(),
        claude_app: str_of(v, "claudeApp").map(str::to_owned),
        busy: str_of(v, "busy").map(str::to_owned),
        recovered: list_of(v, "recovered").iter().filter_map(|a| a.as_str().map(str::to_owned)).collect(),
    })
}

pub fn parse_roots(v: &Value) -> Option<Vec<Root>> {
    Some(
        v.as_array()?
            .iter()
            .filter_map(|r| {
                Some(Root {
                    agent: str_of(r, "agent")?.to_owned(),
                    exists: bool_of(r, "exists"),
                    files: num_of(r, "files").unwrap_or(0.0),
                    bytes: num_of(r, "bytes").unwrap_or(0.0),
                    groups: list_of(r, "groups")
                        .iter()
                        .filter_map(|g| Some(Group { id: str_of(g, "id")?.to_owned(), kind: owned(g, "kind"), cleanable: bool_of(g, "cleanable"), idle_only: bool_of(g, "idleOnly"), files: num_of(g, "files").unwrap_or(0.0), bytes: num_of(g, "bytes").unwrap_or(0.0) }))
                        .collect(),
                })
            })
            .collect(),
    )
}

pub fn parse_progress(v: &Value) -> Option<Progress> {
    Some(Progress { op: str_of(v, "op")?.to_owned(), bytes: num_of(v, "bytes").unwrap_or(0.0), files: num_of(v, "files").unwrap_or(0.0), total: num_of(v, "totalBytes"), phase: str_of(v, "phase").map(str::to_owned) })
}

pub fn procs_label(v: &Value) -> String {
    list_of(v, "procs").iter().map(|p| format!("{} ({:.0})", str_of(p, "name").unwrap_or("?"), num_of(p, "pid").unwrap_or(0.0))).collect::<Vec<_>>().join(", ")
}

pub fn error_key(code: &str) -> &'static str {
    match code {
        "running" => "disk.agent.err.running",
        "cancelled" => "disk.agent.err.cancelled",
        "nothing" => "disk.agent.err.nothing",
        "not-local" => "disk.agent.err.notLocal",
        "no-space" => "disk.agent.err.noSpace",
        "target-exists" => "disk.agent.err.targetExists",
        "target-inside" => "disk.agent.err.targetInside",
        "verify-failed" => "disk.agent.err.verifyFailed",
        "locked" => "disk.agent.err.locked",
        "already-moved" => "disk.agent.err.alreadyMoved",
        "not-moved" => "disk.agent.err.notMoved",
        "not-found" => "disk.agent.err.notFound",
        "busy" => "disk.agent.err.busy",
        "invalid" => "disk.agent.err.invalid",
        _ => "disk.agent.err.failed",
    }
}

pub fn group_key(id: &str) -> String {
    format!("disk.agent.group.{id}")
}

pub fn kind_key(kind: &str) -> &'static str {
    match kind {
        "history" => "disk.agent.kind.history",
        "cache" => "disk.agent.kind.cache",
        "program" => "disk.agent.kind.program",
        "config" => "disk.agent.kind.config",
        _ => "disk.agent.kind.unknown",
    }
}

pub fn agent_key(agent: &str) -> &'static str {
    match agent {
        "claude" => "disk.agent.name.claude",
        "codex" => "disk.agent.name.codex",
        _ => "disk.agent.name.claudeApp",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const ALL: [Op; 6] = [Op::Clean, Op::Strip, Op::Move, Op::Undo, Op::Delete, Op::Discard];

    fn place(v: Value) -> Place {
        parse_state(&json!({ "places": [v] })).unwrap().places.remove(0)
    }

    fn allowed(p: &Place) -> Vec<Op> {
        ALL.into_iter().filter(|op| p.allows(*op)).collect()
    }

    #[test]
    fn each_state_allows_only_what_core_accepts() {
        let base = json!({ "agent": "claude", "root": "/h/.claude", "exists": true, "linkTarget": null, "move": null });
        let p = place(base.clone());
        assert_eq!((p.standing(), allowed(&p)), (Standing::InPlace, vec![Op::Clean, Op::Strip, Op::Move]));
        let mut v = base.clone();
        v["linkTarget"] = json!("/d/.claude");
        assert_eq!((place(v.clone()).standing(), allowed(&place(v.clone()))), (Standing::LinkedByHand, vec![Op::Strip]));
        v["move"] = json!({ "target": "/d/.claude", "backup": "/h/.claude.orrery-moved-1", "phase": "linked", "originalDeleted": false });
        assert_eq!((place(v.clone()).standing(), allowed(&place(v.clone()))), (Standing::Moved, vec![Op::Strip, Op::Undo, Op::Delete]));
        v["move"]["originalDeleted"] = json!(true);
        assert_eq!(allowed(&place(v)), vec![Op::Strip, Op::Undo]);
        let mut v = base.clone();
        v["move"] = json!({ "target": "/d/.claude", "phase": "interrupted" });
        assert_eq!(allowed(&place(v.clone())), vec![Op::Clean, Op::Strip, Op::Discard]);
        v["move"]["phase"] = json!("copying");
        assert_eq!((place(v.clone()).standing(), allowed(&place(v))), (Standing::Unfinished, vec![Op::Clean, Op::Strip]));
        let mut v = base;
        v["exists"] = json!(false);
        v["agent"] = json!("codex");
        assert_eq!((place(v.clone()).standing(), allowed(&place(v))), (Standing::Missing, vec![]));
    }

    #[test]
    fn progress_and_stop_wording() {
        let p = parse_progress(&json!({ "op": "move", "bytes": 50, "totalBytes": 200, "phase": "copy" })).unwrap();
        assert_eq!((p.fraction(), p.phase_key()), (Some(0.25), "disk.agent.phase.copy"));
        assert_eq!(parse_progress(&json!({ "op": "scan", "bytes": 1 })).unwrap().fraction(), None);
        assert_eq!(parse_progress(&json!({})), None);
        assert_eq!(Op::Clean.stopped_key(false), "disk.agent.err.cancelled");
        assert_eq!(Op::Delete.stopped_key(true), "disk.agent.stopped.delete");
        assert_eq!(Op::Move.stopped_key(true), "disk.agent.err.cancelled");
        assert_eq!(procs_label(&json!({ "procs": [{ "pid": 7, "name": "claude" }] })), "claude (7)");
        assert!(parse_roots(&Value::Null).is_none());
    }
}
