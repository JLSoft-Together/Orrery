use super::w8_support;

use gpui::{AppContext, Entity, Modifiers, TestAppContext, px, size};
use orrery_win::features::compare::{Role, TextCompareView, TextState, WtCompareView};
use orrery_win::vm::text_compare::{MAX_BYTES, MAX_LINES, TextResult, Which, compare};
use orrery_win::vm::wt_compare::{AgentAt, Outcome, Side, agents_in};
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use w8_support::{Script, install};

const ROOT: &str = "/r/app";
const WT: &str = "/r/app-wt/feat";

#[derive(Default)]
struct World {
    branch_of_wt: String,
    patches: HashMap<String, String>,
    take: HashMap<String, Value>,
    undo: Option<Value>,
}

fn patch(line: &str) -> String {
    format!("diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -1 +1 @@\n-old\n+{line}\n")
}

fn hub() -> (Arc<Script>, Arc<Mutex<World>>) {
    let world = Arc::new(Mutex::new(World { branch_of_wt: "feat".into(), ..World::default() }));
    for p in ["a.txt", "b.txt"] {
        world.lock().patches.insert(p.into(), patch(p));
    }
    let hub = Script::new();
    let w = world.clone();
    hub.when(move |ch, a| {
        let w = w.lock();
        let path = a["path"].as_str().unwrap_or_default().to_owned();
        Some(match ch {
            "ccm:wt-sweep" => json!({ "ok": true, "repos": [{ "root": ROOT, "worktrees": [{ "path": WT, "branch": w.branch_of_wt, "clean": false }] }] }),
            "ccm:overlap-files" => json!({ "ok": true, "branch": "main", "files": [] }),
            "ccm:wt-diff" => json!({ "ok": true, "a": a["a"], "b": a["b"], "truncated": false, "files": [
                { "path": "a.txt", "status": "M", "added": 1, "removed": 1, "binary": false },
                { "path": "b.txt", "status": "M", "added": 1, "removed": 1, "binary": false },
                { "path": "gone.txt", "status": "D", "added": 0, "removed": 1, "binary": false } ] }),
            "ccm:wt-file-diff" => json!({ "ok": true, "text": w.patches.get(&path).cloned().unwrap_or_default(), "tooLarge": false }),
            "ccm:wt-take" => w.take.get(&path).cloned().unwrap_or_else(|| json!({ "ok": true })),
            "ccm:wt-take-undo" => w.undo.clone().unwrap_or_else(|| json!({ "ok": true })),
            _ => return None,
        })
    });
    (hub, world)
}

fn mount(cx: &mut TestAppContext, hub: &Arc<Script>) -> Entity<WtCompareView> {
    install(cx, hub.clone());
    let view = cx.new(|cx| WtCompareView::new(WT.into(), Vec::new(), cx));
    cx.run_until_parked();
    view
}

fn pick(cx: &mut TestAppContext, view: &Entity<WtCompareView>, from: &str, into: &str) {
    view.update(cx, |v, cx| {
        v.pick(Role::From, from, cx);
        v.pick(Role::Into, into, cx);
    });
    cx.run_until_parked();
}

fn select(cx: &mut TestAppContext, view: &Entity<WtCompareView>, path: &str) {
    view.update(cx, |v, cx| v.select(path, cx));
    cx.run_until_parked();
}

fn take(cx: &mut TestAppContext, view: &Entity<WtCompareView>, path: &str) {
    select(cx, view, path);
    view.update(cx, |v, cx| v.take(cx));
    cx.run_until_parked();
}

fn code(view: &Entity<WtCompareView>, cx: &mut TestAppContext, path: &str) -> Option<String> {
    view.read_with(cx, |v, _| match v.result(path) {
        Some(Outcome::Failed(e)) => Some(e.code.clone()),
        Some(Outcome::Taken) => Some("taken".into()),
        Some(Outcome::Undone) => Some("undone".into()),
        Some(Outcome::Kept(e)) => Some(format!("kept {}", e.code)),
        Some(Outcome::Cancelled) => Some("cancelled".into()),
        None => None,
    })
}

#[gpui::test]
fn what_is_shown_is_what_gets_sent_in_both_directions(cx: &mut TestAppContext) {
    let (hub, _) = hub();
    let view = mount(cx, &hub);
    for (from, into, from_branch, into_branch) in [(WT, ROOT, "feat", "main"), (ROOT, WT, "main", "feat")] {
        hub.clear();
        pick(cx, &view, from, into);
        let (head_from, head_into) = cx.update(|cx| (view.read(cx).head(Role::From, cx).unwrap(), view.read(cx).head(Role::Into, cx).unwrap()));
        assert!(head_from.contains(from_branch) && head_from.contains(from), "{head_from}");
        assert!(head_into.contains(into_branch) && head_into.contains(into), "{head_into}");
        assert_eq!(hub.of("ccm:wt-diff").last().unwrap(), &json!({ "dir": into, "a": into_branch, "b": from_branch }));
        take(cx, &view, "a.txt");
        assert_eq!(hub.of("ccm:wt-file-diff").last().unwrap(), &json!({ "dir": into, "a": into_branch, "b": from_branch, "path": "a.txt" }));
        assert_eq!(hub.of("ccm:wt-take"), [json!({ "dir": into, "from": from_branch, "path": "a.txt" })]);
        assert_eq!(code(&view, cx, "a.txt").as_deref(), Some("taken"));
    }
}

#[gpui::test]
fn swap_reverses_the_pair_and_drops_old_results(cx: &mut TestAppContext) {
    let (hub, _) = hub();
    let view = mount(cx, &hub);
    pick(cx, &view, WT, ROOT);
    take(cx, &view, "a.txt");
    view.update(cx, |v, cx| v.swap(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| {
        let pair = v.pair().unwrap();
        assert_eq!((pair.from.path.as_str(), pair.into.path.as_str()), (ROOT, WT));
        assert!(v.result("a.txt").is_none() && v.selected().is_none());
    });
    view.update(cx, |v, cx| v.pick(Role::From, WT, cx));
    view.read_with(cx, |v, _| assert!(v.pair().is_none()));
}

#[gpui::test]
fn a_cancelled_question_leaves_no_trace_and_is_not_repeated(cx: &mut TestAppContext) {
    let (hub, world) = hub();
    world.lock().take.insert("a.txt".into(), json!({ "ok": false, "error": "cancelled" }));
    let view = mount(cx, &hub);
    pick(cx, &view, WT, ROOT);
    take(cx, &view, "a.txt");
    assert_eq!(hub.of("ccm:wt-take").len(), 1);
    assert_eq!(code(&view, cx, "a.txt"), None);
    view.read_with(cx, |v, _| assert!(v.busy().is_none()));
}

#[gpui::test]
fn nothing_is_written_when_the_diff_or_a_branch_moved_since_it_was_shown(cx: &mut TestAppContext) {
    let (hub, world) = hub();
    let view = mount(cx, &hub);
    pick(cx, &view, WT, ROOT);
    select(cx, &view, "a.txt");
    world.lock().patches.insert("a.txt".into(), patch("newer"));
    view.update(cx, |v, cx| v.take(cx));
    cx.run_until_parked();
    assert_eq!(code(&view, cx, "a.txt").as_deref(), Some("stale"));
    assert!(hub.of("ccm:wt-take").is_empty());
    view.read_with(cx, |v, _| assert!(v.can_take(), "reloaded diff can be looked at again"));
    world.lock().branch_of_wt = "other".into();
    view.update(cx, |v, cx| v.take(cx));
    cx.run_until_parked();
    assert_eq!(code(&view, cx, "a.txt").as_deref(), Some("stale"));
    assert!(hub.of("ccm:wt-take").is_empty());
}

#[gpui::test]
fn each_file_keeps_its_own_outcome_and_the_list_reloads(cx: &mut TestAppContext) {
    let (hub, world) = hub();
    world.lock().take.insert("b.txt".into(), json!({ "ok": false, "error": "dirty" }));
    let view = mount(cx, &hub);
    pick(cx, &view, WT, ROOT);
    take(cx, &view, "a.txt");
    let lists = hub.of("ccm:wt-diff").len();
    take(cx, &view, "b.txt");
    assert!(hub.of("ccm:wt-diff").len() > lists);
    assert_eq!(code(&view, cx, "a.txt").as_deref(), Some("taken"));
    assert_eq!(code(&view, cx, "b.txt").as_deref(), Some("dirty"));
}

#[gpui::test]
fn undo_is_offered_only_after_a_take_and_sent_once(cx: &mut TestAppContext) {
    let (hub, world) = hub();
    let view = mount(cx, &hub);
    pick(cx, &view, WT, ROOT);
    let undo = |cx: &mut TestAppContext| {
        view.update(cx, |v, cx| v.undo(cx));
        cx.run_until_parked();
    };
    select(cx, &view, "a.txt");
    undo(cx);
    assert!(hub.of("ccm:wt-take-undo").is_empty());
    take(cx, &view, "a.txt");
    world.lock().undo = Some(json!({ "ok": false, "error": "cancelled" }));
    undo(cx);
    assert_eq!(code(&view, cx, "a.txt").as_deref(), Some("taken"));
    world.lock().undo = None;
    undo(cx);
    assert_eq!(hub.of("ccm:wt-take-undo").last(), Some(&json!({ "dir": ROOT, "path": "a.txt" })));
    assert_eq!(code(&view, cx, "a.txt").as_deref(), Some("undone"));
    undo(cx);
    assert_eq!(hub.of("ccm:wt-take-undo").len(), 2);
}

#[gpui::test]
fn a_refused_undo_says_so_and_only_a_passing_failure_can_be_retried(cx: &mut TestAppContext) {
    let (hub, world) = hub();
    let view = mount(cx, &hub);
    pick(cx, &view, WT, ROOT);
    for (error, retry) in [("changed", false), ("unknown", false), ("failed", true)] {
        take(cx, &view, "a.txt");
        world.lock().undo = Some(json!({ "ok": false, "error": error }));
        view.update(cx, |v, cx| v.undo(cx));
        cx.run_until_parked();
        assert_eq!(code(&view, cx, "a.txt"), Some(format!("kept {error}")));
        view.read_with(cx, |v, _| assert_eq!(v.can_undo(), retry));
    }
}

#[gpui::test]
fn a_file_only_in_the_target_cannot_be_taken(cx: &mut TestAppContext) {
    let (hub, _) = hub();
    let view = mount(cx, &hub);
    pick(cx, &view, WT, ROOT);
    take(cx, &view, "gone.txt");
    view.read_with(cx, |v, _| assert!(!v.can_take()));
    assert!(hub.of("ccm:wt-take").is_empty());
}

#[gpui::test]
fn a_late_patch_for_an_older_selection_is_dropped(cx: &mut TestAppContext) {
    let (hub, _) = hub();
    let view = mount(cx, &hub);
    pick(cx, &view, WT, ROOT);
    view.update(cx, |v, cx| {
        v.select("a.txt", cx);
        v.select("b.txt", cx);
    });
    cx.run_until_parked();
    view.update(cx, |v, cx| v.take(cx));
    cx.run_until_parked();
    assert_eq!(hub.of("ccm:wt-take"), [json!({ "dir": ROOT, "from": "feat", "path": "b.txt" })]);
    assert_eq!(code(&view, cx, "b.txt").as_deref(), Some("taken"));
}

#[gpui::test]
fn the_overwrite_button_sends_exactly_one_take(cx: &mut TestAppContext) {
    let (hub, _) = hub();
    install(cx, hub.clone());
    let (view, vcx) = cx.add_window_view(|_, cx| WtCompareView::new(ROOT.into(), Vec::new(), cx));
    vcx.simulate_resize(size(px(1400.0), px(900.0)));
    vcx.run_until_parked();
    for id in ["x5-from-1", "x5-into-0", "x5-file-0", "x5-take"] {
        let bounds = vcx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is not painted"));
        vcx.simulate_click(bounds.center(), Modifiers::default());
        vcx.run_until_parked();
    }
    assert_eq!(hub.of("ccm:wt-take"), [json!({ "dir": ROOT, "from": "feat", "path": "a.txt" })]);
    view.read_with(vcx, |v, _| assert_eq!(v.result("a.txt"), Some(&Outcome::Taken)));
    let bounds = vcx.debug_bounds("x5-undo").expect("undo is painted");
    vcx.simulate_click(bounds.center(), Modifiers::default());
    vcx.run_until_parked();
    assert_eq!(hub.of("ccm:wt-take-undo"), [json!({ "dir": ROOT, "path": "a.txt" })]);
    view.read_with(vcx, |v, _| assert_eq!(v.result("a.txt"), Some(&Outcome::Undone)));
}

#[test]
fn agents_belong_to_the_deepest_worktree_that_holds_them() {
    let side = |path: &str| Side { path: path.into(), branch: "b".into(), clean: None, main: false };
    let sides = [side("/r/app"), side("/r/app/.wt/x")];
    let agents = [AgentAt { cwd: "/r/app/src".into(), label: "main".into() }, AgentAt { cwd: "/r/app/.wt/x/src".into(), label: "x".into() }, AgentAt { cwd: "/r/application".into(), label: "no".into() }];
    assert_eq!(agents_in(&agents, &sides, &sides[0]), ["main"]);
    assert_eq!(agents_in(&agents, &sides, &sides[1]), ["x"]);
}

#[test]
fn text_limits_and_results() {
    assert_eq!(compare("a\n", "a\n"), TextResult::Identical);
    assert!(matches!(compare("a\n", "b\n"), TextResult::Differs(f) if f.added == 1 && f.removed == 1));
    let wide = "x".repeat(MAX_BYTES + 1);
    let tall = "x\n".repeat(MAX_LINES + 1);
    assert_eq!(compare(&wide, ""), TextResult::TooLarge(Which::Left));
    assert_eq!(compare("", &tall), TextResult::TooLarge(Which::Right));
    assert!(matches!(compare("", &"x\n".repeat(MAX_LINES)), TextResult::Differs(_)));
}

#[gpui::test]
fn the_text_view_diffs_in_the_background_and_drops_outdated_results(cx: &mut TestAppContext) {
    install(cx, Script::new());
    let view = cx.new(TextCompareView::new);
    view.update(cx, |v, cx| {
        v.put(Which::Left, "one\ntwo\n", cx);
        v.put(Which::Right, "one\nthree\n", cx);
    });
    cx.run_until_parked();
    view.update(cx, |v, cx| v.run(cx));
    view.read_with(cx, |v, _| assert_eq!(v.state(), TextState::Working));
    cx.run_until_parked();
    view.read_with(cx, |v, _| {
        assert_eq!(v.state(), TextState::Differs);
        assert!(v.shown().is_some_and(|s| !s.pairs.is_empty() && !s.model.items.is_empty()));
    });
    view.update(cx, |v, cx| {
        v.run(cx);
        v.put(Which::Right, "changed\n", cx);
    });
    cx.run_until_parked();
    view.read_with(cx, |v, _| {
        assert_eq!(v.state(), TextState::Idle);
        assert!(v.shown().is_none());
    });
    let big = "x".repeat(MAX_BYTES + 1);
    view.update(cx, |v, cx| v.put(Which::Left, &big, cx));
    cx.run_until_parked();
    cx.update(|cx| {
        assert_eq!(view.read(cx).state(), TextState::TooLarge(Which::Left));
        assert_eq!(view.read(cx).area(Which::Left).read(cx).text(), "one\ntwo\n");
    });
}
