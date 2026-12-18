use std::collections::{HashMap, HashSet};

use super::log_state::LogCommit;
use super::refs::{LocalRef, LogRef, RefsOk};

fn current(refs: &RefsOk) -> Option<&LocalRef> {
    let branch = refs.head.branch.as_deref()?;
    refs.local.iter().find(|l| l.name == branch && l.ahead > 0 && !l.gone)
}

fn upstream_hash<'a>(refs: &'a RefsOk, upstream: &str) -> Option<&'a str> {
    let full = format!("refs/remotes/{upstream}");
    let all = refs.remotes.iter().flat_map(|g| g.refs.iter());
    all.filter(|r: &&LogRef| r.reference == full || r.name == upstream).map(|r| r.hash.as_str()).find(|h| !h.is_empty())
}

fn ancestors<'a>(by_hash: &HashMap<&'a str, &'a LogCommit>, start: &str) -> HashSet<&'a str> {
    let mut seen = HashSet::new();
    let mut stack: Vec<&str> = by_hash.get_key_value(start).map(|(k, _)| *k).into_iter().collect();
    while let Some(h) = stack.pop() {
        if !seen.insert(h) {
            continue;
        }
        if let Some(c) = by_hash.get(h) {
            stack.extend(c.parents.iter().filter_map(|p| by_hash.get_key_value(p.as_str()).map(|(k, _)| *k)));
        }
    }
    seen
}

fn first_parent_chain(by_hash: &HashMap<&str, &LogCommit>, head: &str, ahead: usize) -> HashSet<String> {
    let mut out = HashSet::new();
    let mut at = head.to_owned();
    while out.len() < ahead {
        let Some(c) = by_hash.get(at.as_str()) else { break };
        out.insert(c.hash.clone());
        match c.parents.first() {
            Some(p) => at = p.clone(),
            None => break,
        }
    }
    out
}

pub fn outgoing_hashes(refs: &RefsOk, commits: &[LogCommit]) -> HashSet<String> {
    let (Some(local), Some(head)) = (current(refs), refs.head.hash.as_deref()) else { return HashSet::new() };
    let ahead = usize::try_from(local.ahead).unwrap_or(0);
    let by_hash: HashMap<&str, &LogCommit> = commits.iter().map(|c| (c.hash.as_str(), c)).collect();
    let Some(up) = local.upstream.as_deref().and_then(|u| upstream_hash(refs, u)) else { return first_parent_chain(&by_hash, head, ahead) };
    let known = ancestors(&by_hash, up);
    let mut out = HashSet::new();
    let mut stack = vec![head];
    while let Some(h) = stack.pop() {
        let Some(c) = by_hash.get(h) else { continue };
        if known.contains(h) || !out.insert(c.hash.clone()) {
            continue;
        }
        stack.extend(c.parents.iter().map(String::as_str));
    }
    if out.len() > ahead { first_parent_chain(&by_hash, head, ahead) } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git_refs::refs::{RefsHead, RemoteGroup};

    fn commit(hash: &str, parents: &[&str]) -> LogCommit {
        LogCommit { hash: hash.into(), parents: parents.iter().map(|p| (*p).into()).collect(), author: String::new(), email: String::new(), time: 0, refs: String::new(), subject: String::new() }
    }

    fn refs(ahead: i64, upstream_at: Option<&str>) -> RefsOk {
        let local = LocalRef { reference: "refs/heads/main".into(), name: "main".into(), hash: "c".into(), upstream: Some("origin/main".into()), ahead, behind: 0, gone: false };
        let remotes = upstream_at
            .map(|h| vec![RemoteGroup { name: "origin".into(), refs: vec![LogRef { reference: "refs/remotes/origin/main".into(), name: "origin/main".into(), hash: h.into() }] }])
            .unwrap_or_default();
        RefsOk { head: RefsHead { branch: Some("main".into()), hash: Some("c".into()) }, local: vec![local], remotes, ..RefsOk::default() }
    }

    fn chain() -> Vec<LogCommit> {
        vec![commit("c", &["b"]), commit("b", &["a"]), commit("a", &["z"]), commit("z", &[])]
    }

    fn sorted(set: HashSet<String>) -> Vec<String> {
        let mut v: Vec<String> = set.into_iter().collect();
        v.sort();
        v
    }

    #[test]
    fn commits_between_head_and_the_upstream_are_outgoing() {
        assert_eq!(sorted(outgoing_hashes(&refs(2, Some("a")), &chain())), ["b", "c"]);
    }

    #[test]
    fn a_branch_that_is_not_ahead_has_no_outgoing_commit() {
        assert!(outgoing_hashes(&refs(0, Some("c")), &chain()).is_empty());
        let mut gone = refs(2, Some("a"));
        gone.local[0].gone = true;
        assert!(outgoing_hashes(&gone, &chain()).is_empty());
    }

    #[test]
    fn without_an_upstream_ref_the_first_parent_chain_stands_in() {
        assert_eq!(sorted(outgoing_hashes(&refs(2, None), &chain())), ["b", "c"]);
    }

    #[test]
    fn a_merged_side_branch_counts_as_outgoing_too() {
        let commits = vec![commit("m", &["a2", "s"]), commit("a2", &["a"]), commit("s", &["a"]), commit("a", &[])];
        let mut r = refs(3, Some("a"));
        r.head.hash = Some("m".into());
        assert_eq!(sorted(outgoing_hashes(&r, &commits)), ["a2", "m", "s"]);
    }

    #[test]
    fn an_upstream_older_than_the_loaded_page_falls_back_to_the_ahead_count() {
        assert_eq!(sorted(outgoing_hashes(&refs(1, Some("unknown")), &chain())), ["c"]);
    }
}
