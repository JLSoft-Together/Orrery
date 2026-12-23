use core_store::model::TerminalSession;

use super::plan::{in_pane, terminal_preset};

#[derive(Default)]
pub struct ExtCache {
    key: Vec<(String, u32)>,
    panes: Vec<u32>,
    ids: Vec<String>,
    sent: Option<Vec<String>>,
}

pub fn candidates<'a>(terms: impl Iterator<Item = &'a TerminalSession>) -> Vec<(String, u32)> {
    let mut out: Vec<(String, u32)> = terms
        .filter(|t| terminal_preset(t).is_some())
        .filter(|t| t.ended_at.as_deref().is_none_or(str::is_empty) && t.status.as_str() != "stale")
        .filter_map(|t| Some((t.id.clone(), t.process_id.and_then(|p| u32::try_from(p).ok()).filter(|p| *p > 0)?)))
        .collect();
    out.sort();
    out
}

pub fn external_ids(cands: &[(String, u32)], parents: &[(u32, u32)], panes: &[u32]) -> Vec<String> {
    let alive = |pid: u32| parents.is_empty() || parents.iter().any(|(p, _)| *p == pid);
    cands.iter().filter(|(_, pid)| alive(*pid) && !in_pane(*pid, parents, panes)).map(|(id, _)| id.clone()).collect()
}

impl ExtCache {
    pub fn update(&mut self, cands: Vec<(String, u32)>, mut panes: Vec<u32>, parents: impl FnOnce() -> Vec<(u32, u32)>) -> Option<Vec<String>> {
        panes.sort_unstable();
        if cands != self.key || panes != self.panes || self.sent.is_none() {
            self.ids = if cands.is_empty() { Vec::new() } else { external_ids(&cands, &parents(), &panes) };
            self.key = cands;
            self.panes = panes;
        }
        if self.sent.as_ref() == Some(&self.ids) {
            return None;
        }
        self.sent = Some(self.ids.clone());
        Some(self.ids.clone())
    }

    pub fn ids(&self) -> Vec<String> {
        self.ids.clone()
    }

    pub fn has(&self, id: &str) -> bool {
        self.ids.iter().any(|i| i == id)
    }
}
