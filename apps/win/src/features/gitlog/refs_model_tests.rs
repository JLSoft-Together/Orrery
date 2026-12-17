use super::*;
use core_vm::git_refs::{RefTreeOpts, ref_tree};
use serde_json::json;
use std::collections::BTreeSet;

fn refs() -> RefsOk {
    serde_json::from_value(json!({
        "root": "/r",
        "head": { "branch": "main", "hash": "h1" },
        "local": [{ "ref": "refs/heads/feat/a", "name": "feat/a", "hash": "h2" }, { "ref": "refs/heads/main", "name": "main", "hash": "h1" }],
        "remotes": [{ "name": "origin", "refs": [{ "ref": "refs/remotes/origin/main", "name": "origin/main", "hash": "h1" }] }],
        "tags": [{ "ref": "refs/tags/v1", "name": "v1", "hash": "h3" }],
    }))
    .expect("refs")
}

fn rows(collapsed: &[&str]) -> Vec<RefRow> {
    let set: BTreeSet<String> = collapsed.iter().map(|s| (*s).to_owned()).collect();
    ref_tree(&refs(), "", &set, &RefTreeOpts::default())
}

fn pick(id: &str) -> RefPick {
    rows(&[]).iter().find(|r| r.id() == id).and_then(RefPick::of).expect("row")
}

#[test]
fn arrows_open_close_and_jump_to_the_parent() {
    let open = rows(&[]);
    let at = |id: &str| open.iter().position(|r| r.id() == id).expect("id");
    assert_eq!(tree_key(&open, None, "down", 5, None), TreeAct::Focus(0));
    assert_eq!(tree_key(&open, Some("head"), "down", 5, None), TreeAct::Focus(1));
    assert_eq!(tree_key(&open, Some("head"), "up", 5, None), TreeAct::Focus(0));
    assert_eq!(tree_key(&open, Some("local"), "right", 5, None), TreeAct::Focus(at("local") + 1));
    assert_eq!(tree_key(&open, Some("local"), "left", 5, None), TreeAct::Toggle("local".into()));
    assert_eq!(tree_key(&open, Some("r:refs/heads/feat/a"), "left", 5, None), TreeAct::Focus(at("local/feat")));
    assert_eq!(tree_key(&open, Some("head"), "left", 5, None), TreeAct::None);
    assert_eq!(tree_key(&open, Some("head"), "end", 5, None), TreeAct::Focus(open.len() - 1));
    assert_eq!(tree_key(&open, Some("r:refs/tags/v1"), "home", 5, None), TreeAct::Focus(0));
    let shut = rows(&["local"]);
    assert_eq!(tree_key(&shut, Some("local"), "right", 5, None), TreeAct::Toggle("local".into()));
    assert_eq!(tree_key(&[], None, "down", 5, None), TreeAct::None);
}

#[test]
fn enter_filters_the_log_and_a_second_time_clears_it() {
    let r = rows(&[]);
    let main = "refs/heads/main";
    assert_eq!(tree_key(&r, Some("r:refs/heads/main"), "enter", 5, None), TreeAct::Pick(Some(main.into())));
    assert_eq!(tree_key(&r, Some("r:refs/heads/main"), "space", 5, Some(main)), TreeAct::Pick(None));
    assert_eq!(tree_key(&r, Some("head"), "enter", 5, None), TreeAct::Pick(Some("HEAD".into())));
    assert_eq!(tree_key(&r, Some("tags"), "enter", 5, None), TreeAct::Toggle("tags".into()));
}

#[test]
fn the_current_branch_is_never_deletable_and_busy_locks_every_write() {
    let (main, feat, remote, tag) = (pick("r:refs/heads/main"), pick("r:refs/heads/feat/a"), pick("r:refs/remotes/origin/main"), pick("r:refs/tags/v1"));
    assert!(!allowed(Some(&main), true, true, false).delete);
    assert!(allowed(Some(&feat), true, true, false).delete && allowed(Some(&remote), true, true, false).delete);
    let t = allowed(Some(&tag), true, true, false);
    assert!(!t.delete && !t.push && !t.update && !t.favorite && t.navigate && t.create);
    assert!(allowed(None, true, true, false).push && !allowed(None, true, false, false).push);
    assert!(!allowed(Some(&remote), true, true, false).push);
    let b = allowed(Some(&feat), true, true, true);
    assert!(!(b.fetch || b.update || b.push || b.create || b.delete) && b.compare && b.favorite);
    assert_eq!(allowed(None, false, false, false), Allowed::default());
}

#[test]
fn push_source_is_the_local_pick_or_head() {
    let r = refs();
    assert_eq!(push_ref(Some(&pick("r:refs/heads/feat/a")), &r).as_deref(), Some("refs/heads/feat/a"));
    assert_eq!(push_ref(Some(&pick("r:refs/remotes/origin/main")), &r), None);
    assert_eq!(push_ref(None, &r).as_deref(), Some("refs/heads/main"));
    assert_eq!(push_ref(None, &RefsOk::default()), None);
    assert_eq!(hash_of(&r, "refs/tags/v1").as_deref(), Some("h3"));
    assert_eq!((short_ref("refs/remotes/origin/a"), short_ref("HEAD")), ("origin/a", "HEAD"));
}
