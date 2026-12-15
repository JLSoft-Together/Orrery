use super::state::MonitorState;
use super::status::Status;
use super::tree::session_status;
use std::collections::{BTreeMap, BTreeSet};

pub const TIP_FILES: usize = 3;
pub const IGNORE_MAX: usize = 200;

pub fn ignore_key(session: &str, path: &str) -> String {
    format!("{session}\u{1f}{path}")
}

pub fn visible(clashes: Vec<Clash>, session: &str, ignored: &[String]) -> Vec<Clash> {
    clashes.into_iter().filter(|c| !ignored.contains(&ignore_key(session, &c.path))).collect()
}

pub fn add_ignore(ignored: &mut Vec<String>, session: &str, path: &str) {
    let k = ignore_key(session, path);
    ignored.retain(|x| *x != k);
    ignored.push(k);
    let over = ignored.len().saturating_sub(IGNORE_MAX);
    ignored.drain(..over);
}

pub fn prune_ignored(ignored: &mut Vec<String>, live: &dyn Fn(&str) -> bool) -> bool {
    let before = ignored.len();
    ignored.retain(|k| k.split('\u{1f}').next().is_some_and(live));
    ignored.len() != before
}

pub fn all_keys(state: &MonitorState) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for t in state.terminals.iter().filter(|t| t.ended_at.is_none()) {
        for c in clashes_for(state, &t.id) {
            out.insert(ignore_key(&t.id, &c.path));
        }
    }
    out
}

pub fn fresh(prev: &BTreeSet<String>, now: &BTreeSet<String>, ignored: &[String]) -> Vec<String> {
    now.iter().filter(|k| !prev.contains(*k) && !ignored.contains(*k)).cloned().collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clash {
    pub path: String,
    pub others: Vec<String>,
}

fn live(state: &MonitorState, id: &str) -> bool {
    state.terminal(id).is_some_and(|t| !matches!(session_status(t), Status::Done) && t.ended_at.is_none())
}

pub fn clashes_for(state: &MonitorState, session: &str) -> Vec<Clash> {
    if !live(state, session) {
        return Vec::new();
    }
    let mut editors: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for s in state.spans.iter().filter(|s| s.access.as_deref() == Some("edit")) {
        if let Some(p) = s.path.as_deref().filter(|p| !p.is_empty()) {
            editors.entry(p).or_default().insert(s.terminal_id.as_str());
        }
    }
    editors
        .into_iter()
        .filter(|(_, who)| who.contains(session))
        .filter_map(|(path, who)| {
            let others: Vec<String> = who.into_iter().filter(|w| *w != session && live(state, w)).map(str::to_owned).collect();
            (!others.is_empty()).then(|| Clash { path: path.to_owned(), others })
        })
        .collect()
}

pub fn summarize(clashes: &[Clash]) -> (Vec<&Clash>, usize) {
    let shown: Vec<&Clash> = clashes.iter().take(TIP_FILES).collect();
    let more = clashes.len().saturating_sub(shown.len());
    (shown, more)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::dto::{Terminal, ToolSpan};

    fn span(id: &str, term: &str, path: &str, access: &str) -> ToolSpan {
        ToolSpan { id: id.into(), terminal_id: term.into(), path: Some(path.into()), access: Some(access.into()), ..Default::default() }
    }

    fn state() -> MonitorState {
        let mut s = MonitorState::default();
        for (id, status) in [("a", "working"), ("b", "waiting"), ("c", "working"), ("gone", "ended")] {
            s.terminals.push(Terminal { id: id.into(), status: status.into(), ended_at: (status == "ended").then(|| "2026-12-15T10:00:00Z".into()), ..Default::default() });
        }
        for (i, (t, p, a)) in [
            ("a", "/r/x.rs", "edit"),
            ("b", "/r/x.rs", "edit"),
            ("a", "/r/y.rs", "edit"),
            ("c", "/r/y.rs", "read"),
            ("gone", "/r/y.rs", "edit"),
            ("a", "/r/z.rs", "edit"),
            ("c", "/r/z.rs", "edit"),
            ("b", "/r/z.rs", "edit"),
        ]
        .into_iter()
        .enumerate()
        {
            s.spans.push_back(span(&format!("s{i}"), t, p, a));
        }
        s
    }

    #[test]
    fn only_files_edited_by_another_live_session_clash() {
        let s = state();
        let a = clashes_for(&s, "a");
        assert_eq!(a.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(), ["/r/x.rs", "/r/z.rs"]);
        assert_eq!(a[1].others, ["b", "c"]);
        assert_eq!(clashes_for(&s, "c").len(), 1);
        assert!(clashes_for(&s, "gone").is_empty());
        assert!(clashes_for(&s, "nobody").is_empty());
    }

    #[test]
    fn ignore_hides_persists_and_prunes() {
        let s = state();
        let mut ig = Vec::new();
        add_ignore(&mut ig, "a", "/r/x.rs");
        add_ignore(&mut ig, "a", "/r/x.rs");
        assert_eq!(ig.len(), 1);
        let v = visible(clashes_for(&s, "a"), "a", &ig);
        assert_eq!(v.iter().map(|c| c.path.as_str()).collect::<Vec<_>>(), ["/r/z.rs"]);
        for i in 0..IGNORE_MAX + 5 {
            add_ignore(&mut ig, "b", &format!("/f{i}"));
        }
        assert_eq!(ig.len(), IGNORE_MAX);
        assert!(prune_ignored(&mut ig, &|s| s == "a"));
        assert!(ig.is_empty());
    }

    #[test]
    fn only_new_unignored_clashes_are_fresh() {
        let s = state();
        let now = all_keys(&s);
        assert!(now.contains(&ignore_key("a", "/r/x.rs")));
        let ig = vec![ignore_key("b", "/r/x.rs")];
        let f = fresh(&BTreeSet::new(), &now, &ig);
        assert!(!f.contains(&ig[0]) && f.contains(&ignore_key("a", "/r/x.rs")));
        assert!(fresh(&now, &now, &[]).is_empty());
    }

    #[test]
    fn summary_shows_three_then_counts_the_rest() {
        let many: Vec<Clash> = (0..5).map(|i| Clash { path: format!("/f{i}"), others: vec!["b".into()] }).collect();
        let (shown, more) = summarize(&many);
        assert_eq!((shown.len(), more), (3, 2));
        assert_eq!(summarize(&many[..2]).1, 0);
    }
}
