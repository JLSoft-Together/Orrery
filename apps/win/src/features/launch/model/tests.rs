use super::*;
use crate::vm::fixture::snapshot;
use crate::vm::fixture_peers::peers;
use crate::vm::git::GitWorktree;
use crate::vm::state::MonitorState;
use crate::vm::tree::build_all;

fn model() -> NewSession {
    let now = jiff::Timestamp::now();
    let tree = build_all(&MonitorState::from_snapshot(snapshot(now)), &peers(now), now);
    let mut table = WorktreeTable::default();
    let wt = |p: &str, b: &str| GitWorktree { path: p.into(), branch: Some(b.into()), ..Default::default() };
    table.merge(WorktreeTable::entries_from(&[wt("/Users/dev/work/orrery", "master"), wt("/Users/dev/work/orrery-wt/fix", "fix/x")]));
    let mut saved = BTreeMap::new();
    saved.insert("codex".to_owned(), "gpt-5".to_owned());
    NewSession::new(machines_from(&tree, &table), None, LaunchAgent::Claude, saved)
}

#[test]
fn worktree_and_model_choices() {
    let mut m = model();
    assert_eq!(m.mode, WorktreeMode::Root);
    assert_eq!(m.model.as_deref(), Some(crate::vm::launch::DEFAULT_MODEL));
    m.cycle_model();
    assert_eq!(m.model.as_deref(), Some("opus"));
    m.set_agent(LaunchAgent::Codex);
    assert_eq!(m.model.as_deref(), Some("gpt-5"));
    m.set_mode(WorktreeMode::New);
    assert_eq!(m.block(), None);
    assert_eq!(m.request(), None);
    m.set_agent(LaunchAgent::Claude);
    assert_eq!(m.model.as_deref(), Some("opus"));
    m.set_branch("bad..name");
    assert_eq!(m.block(), Some(LaunchBlock::Branch));
    m.set_branch(" feat/y ");
    assert_eq!(m.new_worktree_path().as_deref(), Some("/Users/dev/work/orrery-wt/feat-y"));
    let r = m.request().expect("new worktree");
    assert_eq!(r.worktree, WorktreeChoice::New("feat/y".into()));
    assert_eq!(r.command().as_deref(), Some("claude --model opus"));
    m.set_mode(WorktreeMode::Existing);
    assert_eq!(m.existing.as_deref(), Some("/Users/dev/work/orrery-wt/fix"));
    let r = m.request().expect("existing");
    assert_eq!(r.cwd().as_deref(), Some("/Users/dev/work/orrery-wt/fix"));
    assert!(m.select_machine("mac-mini"));
    assert!(m.worktrees().is_empty());
}

#[test]
fn local_first_and_creates() {
    let m = model();
    assert_eq!(m.machine_id, "local");
    assert_eq!(m.project.as_deref(), Some("/Users/dev/work/orrery"));
    let r = m.request().expect("local can create");
    assert_eq!(r.agent, LaunchAgent::Claude);
}

#[test]
fn remote_and_offline_rules() {
    let mut m = model();
    assert!(!m.select_machine("win-pc"));
    assert_eq!(NewSession::block_for(&m.machines[2]), Some(LaunchBlock::Offline));
    assert!(m.select_machine("mac-mini"));
    assert_eq!(m.projects().len(), 3);
    assert_eq!(m.block(), Some(LaunchBlock::Remote));
    assert_eq!(m.request(), None);
    m.select_project("/Users/mini/work/landing");
    assert_eq!(m.project.as_deref(), Some("/Users/mini/work/landing"));
    m.select_project("/nope");
    assert_eq!(m.project.as_deref(), Some("/Users/mini/work/landing"));
}

#[test]
fn a_picked_folder_is_selected_once_or_added() {
    let m = model().with_folder("/work/brand-new");
    assert_eq!(m.project.as_deref(), Some("/work/brand-new"));
    assert_eq!(m.projects()[0].name, "brand-new");
    assert_eq!(m.request().expect("ready").cwd().as_deref(), Some("/work/brand-new"));
    let count = model().projects().len();
    let known = model().with_folder("/Users/dev/work/orrery/");
    assert_eq!((known.projects().len(), known.project.as_deref()), (count, Some("/Users/dev/work/orrery")));
    let tree = model().with_folder("/Users/dev/work/orrery-wt/fix");
    assert_eq!((tree.projects().len(), tree.mode, tree.project.as_deref()), (count, WorktreeMode::Existing, Some("/Users/dev/work/orrery")));
    assert_eq!(tree.request().expect("ready").cwd().as_deref(), Some("/Users/dev/work/orrery-wt/fix"));
}
