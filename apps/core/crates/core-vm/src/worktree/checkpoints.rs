use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TermStatus {
    pub id: String,
    pub cwd: Option<String>,
    pub status: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CpPhase {
    Before,
    After,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CpTake {
    pub cwd: String,
    pub phase: CpPhase,
    pub terminal_id: String,
}

#[derive(Debug, Default)]
pub struct CheckpointEdges {
    last: BTreeMap<String, String>,
}

impl CheckpointEdges {
    pub fn new() -> CheckpointEdges {
        CheckpointEdges::default()
    }

    pub fn step(&mut self, list: &[TermStatus]) -> Vec<CpTake> {
        let mut out = Vec::new();
        for t in list {
            let prev = self.last.insert(t.id.clone(), t.status.clone());
            let Some(cwd) = t.cwd.as_deref().filter(|c| !c.is_empty()) else { continue };
            let Some(prev) = prev else { continue };
            if prev == t.status {
                continue;
            }
            if t.status == "working" {
                out.push(CpTake { cwd: cwd.to_string(), phase: CpPhase::Before, terminal_id: t.id.clone() });
            } else if prev == "working" && matches!(t.status.as_str(), "idle" | "waiting") {
                out.push(CpTake { cwd: cwd.to_string(), phase: CpPhase::After, terminal_id: t.id.clone() });
            }
        }
        out
    }
}
