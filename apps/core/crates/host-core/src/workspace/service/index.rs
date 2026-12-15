use core_vm::workspace::base_of;

use super::io::ServiceIo;
use super::model::ModelMirror;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CallerPane {
    pub pane_key: Option<String>,
    pub name: String,
    pub cwd: String,
    pub terminal_id: Option<String>,
}

fn live_terminal(io: &dyn ServiceIo, id: Option<&str>) -> Option<(String, super::io::TermInfo)> {
    let id = id.filter(|s| !s.is_empty())?;
    let info = io.terminal(id)?;
    (!info.stale()).then(|| (id.to_owned(), info))
}

fn name_from(term: Option<&super::io::TermInfo>, tab: Option<&str>, dir: &str) -> String {
    term.and_then(super::io::TermInfo::mcp_name)
        .or_else(|| tab.map(str::to_owned))
        .or_else(|| Some(base_of(dir).to_owned()).filter(|b| !b.is_empty()))
        .unwrap_or_else(|| "Agent".to_owned())
}

pub fn resolve(io: &dyn ServiceIo, mirror: &ModelMirror, from: &str) -> Option<CallerPane> {
    if let Some(p) = mirror.term_of_session(from) {
        let term = live_terminal(io, p.terminal_id.as_deref());
        let dir = p.work_cwd().unwrap_or_default().to_owned();
        let name = name_from(term.as_ref().map(|t| &t.1), mirror.tab_name(&p.key), &dir);
        return Some(CallerPane { pane_key: Some(p.key.clone()), name, cwd: dir, terminal_id: term.map(|t| t.0) });
    }
    if from.is_empty() {
        return None;
    }
    let place = io.pane(from)?;
    let dir = place.live_cwd.clone().unwrap_or_else(|| place.cwd.clone());
    let tid = (place.pid != 0).then(|| io.terminal_of_pid(place.pid)).flatten();
    let term = live_terminal(io, tid.as_deref());
    let name = name_from(term.as_ref().map(|t| &t.1), None, &dir);
    Some(CallerPane { pane_key: None, name, cwd: dir, terminal_id: term.map(|t| t.0) })
}
