use super::git_support;

use git_support::Repo;
use gpui::{Entity, Focusable, IntoElement, Modifiers, TestAppContext, VisualTestContext, point, px, size};
use orrery_win::features::gitlog::{LogDeps, LogView, RangeKind};
use orrery_win::vm::git_log_host::HostGitLogSource;
use orrery_win::vm::git_log_sample::{SampleGitLogSource, sample_hash};
use orrery_win::vm::prefs::Prefs;
use orrery_win::vm::prefs_store::PrefsStore;
use orrery_win::vm::watch::ManualWatcher;
use orrery_win::window::main_win::install_globals;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> gpui::Bounds<gpui::Pixels> {
    cx.debug_bounds(selector).unwrap_or_else(|| panic!("{selector} not drawn"))
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = bounds(cx, selector).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

fn draw(view: &Entity<LogView>, cx: &mut VisualTestContext) {
    let v = view.clone();
    cx.draw(point(px(0.0), px(0.0)), size(px(1100.0), px(760.0)), move |_, _| v.into_any_element());
}

fn settle(view: &Entity<LogView>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_millis(400));
        cx.run_until_parked();
        draw(view, cx);
    }
    cx.run_until_parked();
}

fn mount_with(cx: &mut TestAppContext, repo: String, deps: LogDeps) -> (Entity<LogView>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_globals(&orrery_win::boot::args::StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(PrefsStore::memory(Prefs::default()));
    });
    let (view, vcx) = cx.add_window_view(move |_, cx| LogView::new(repo, deps, cx));
    settle(&view, vcx);
    view.update_in(vcx, |v, window, cx| {
        let h = v.focus_handle(cx);
        window.focus(&h, cx);
    });
    settle(&view, vcx);
    (view, vcx)
}

fn sample(cx: &mut TestAppContext, ahead: usize, behind: usize) -> (Entity<LogView>, &mut VisualTestContext) {
    let deps = LogDeps { src: Arc::new(SampleGitLogSource::with_ahead_behind(60, ahead, behind)), watcher: Arc::new(ManualWatcher::default()) };
    mount_with(cx, "/r/app".into(), deps)
}

fn real<'a>(cx: &'a mut TestAppContext, r: &Repo) -> (Entity<LogView>, &'a mut VisualTestContext) {
    let deps = LogDeps { src: Arc::new(HostGitLogSource), watcher: Arc::new(ManualWatcher::default()) };
    mount_with(cx, r.path(), deps)
}

fn sh(dir: &PathBuf, args: &[&str]) -> String {
    let o = Command::new("git").arg("-C").arg(dir).args(args).env("GIT_EDITOR", "true").output().expect("git");
    assert!(o.status.success(), "{args:?} {}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).trim_end().to_owned()
}

struct Remote {
    repo: Repo,
    bare: PathBuf,
    other: PathBuf,
}

impl Drop for Remote {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.bare);
        let _ = std::fs::remove_dir_all(&self.other);
    }
}

fn remote(tag: &str, ahead: usize, behind: usize) -> Remote {
    let repo = Repo::new(tag);
    let bare = std::env::temp_dir().join(format!("orrery-win-w2-{tag}-bare-{}", std::process::id()));
    let other = std::env::temp_dir().join(format!("orrery-win-w2-{tag}-other-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&bare);
    let _ = std::fs::remove_dir_all(&other);
    std::fs::create_dir_all(&bare).expect("bare");
    sh(&bare, &["init", "-q", "--bare", "-b", "main"]);
    repo.write("a.txt", "1\n2\n3\n");
    repo.save("base");
    repo.git(&["remote", "add", "origin", &bare.to_string_lossy()]);
    repo.git(&["push", "-q", "-u", "origin", "main"]);
    for i in 0..ahead {
        repo.write("a.txt", &format!("1\n2\n3\nlocal {i}\n"));
        repo.write(&format!("l{i}.txt"), "local\n");
        repo.git(&["add", "."]);
        repo.save(&format!("local {i}"));
    }
    if behind > 0 {
        let parent = std::env::temp_dir();
        sh(&parent, &["clone", "-q", &bare.to_string_lossy(), &other.to_string_lossy()]);
        for (k, v) in [("user.email", "t@example.com"), ("user.name", "t"), ("commit.gpgsign", "false")] {
            sh(&other, &["config", k, v]);
        }
        for i in 0..behind {
            std::fs::write(other.join(format!("up{i}.txt")), "remote\n").expect("write");
            sh(&other, &["add", "."]);
            sh(&other, &["commit", "-q", "-m", &format!("remote {i}")]);
        }
        sh(&other, &["push", "-q", "origin", "main"]);
        repo.git(&["fetch", "-q", "origin"]);
    }
    Remote { repo, bare, other }
}

fn files(view: &Entity<LogView>, cx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(cx, |v, _| v.commit_info().map(|i| i.files.iter().map(|f| f.path.clone()).collect()).unwrap_or_default())
}

#[gpui::test]
fn the_outgoing_row_is_selectable_and_opens_the_combined_diff_of_the_outgoing_commits(cx: &mut TestAppContext) {
    let rm = remote("out", 2, 0);
    let (view, cx) = real(cx, &rm.repo);
    assert!(view.read_with(cx, |v, _| v.boundary_row_index()).is_some());
    click(cx, "log-row-outgoing");
    settle(&view, cx);
    let sel = view.read_with(cx, |v, _| v.range().cloned()).expect("range selected");
    assert_eq!(sel.kind, RangeKind::Outgoing);
    assert_eq!(sel.base.as_deref(), Some(rm.repo.git(&["merge-base", "HEAD", "origin/main"]).as_str()));
    assert_eq!(sel.tip, rm.repo.head());
    let mut got = files(&view, cx);
    got.sort();
    assert_eq!(got, ["a.txt", "l0.txt", "l1.txt"]);
    let d = view.read_with(cx, |v, _| v.file_diff().clone());
    assert_eq!(d.path.as_deref(), Some("a.txt"));
    assert!(d.rows.iter().any(|r| r.text.contains("local 1")), "the diff spans both commits");
    assert!(!d.rows.iter().any(|r| r.text.contains("local 0")), "an intermediate state is not shown");
}

#[gpui::test]
fn clicking_a_commit_after_the_outgoing_row_leaves_the_range(cx: &mut TestAppContext) {
    let rm = remote("leave", 2, 0);
    let (view, cx) = real(cx, &rm.repo);
    click(cx, "log-row-outgoing");
    settle(&view, cx);
    assert!(view.read_with(cx, |v, _| v.range().is_some()));
    click(cx, "log-row-1");
    settle(&view, cx);
    assert!(view.read_with(cx, |v, _| v.range().is_none()));
    let info = view.read_with(cx, |v, _| v.commit_info().map(|i| i.subject().to_owned()));
    assert_eq!(info.as_deref(), Some("local 0"));
    click(cx, "log-row-outgoing");
    settle(&view, cx);
    assert!(view.read_with(cx, |v, _| v.range().is_some()));
    cx.simulate_keystrokes("down");
    settle(&view, cx);
    assert!(view.read_with(cx, |v, _| v.range().is_none()), "the arrow keys move on to commits");
}

#[gpui::test]
fn the_incoming_row_sits_on_top_and_diffs_the_merge_base_against_the_upstream(cx: &mut TestAppContext) {
    let rm = remote("inc", 1, 2);
    let (view, cx) = real(cx, &rm.repo);
    assert!(view.read_with(cx, |v, _| v.incoming_row_shown()));
    let (incoming, outgoing) = (bounds(cx, "log-row-incoming"), bounds(cx, "log-row-outgoing"));
    assert!(incoming.top() < outgoing.top(), "Incoming Changes is the first row");
    click(cx, "log-row-incoming");
    settle(&view, cx);
    let sel = view.read_with(cx, |v, _| v.range().cloned()).expect("range selected");
    assert_eq!(sel.kind, RangeKind::Incoming);
    assert_eq!(sel.base.as_deref(), Some(rm.repo.git(&["merge-base", "HEAD", "origin/main"]).as_str()));
    assert_eq!(sel.tip, rm.repo.git(&["rev-parse", "origin/main"]));
    let mut got = files(&view, cx);
    got.sort();
    assert_eq!(got, ["up0.txt", "up1.txt"], "only what the upstream added, not the local commit");
    let text = view.read_with(cx, |v, _| v.commit_info().map(|i| i.message.clone())).unwrap_or_default();
    assert!(text.contains("Incoming Changes"), "{text}");
}

#[gpui::test]
fn a_branch_level_with_its_upstream_has_neither_row(cx: &mut TestAppContext) {
    let rm = remote("level", 0, 0);
    let (view, cx) = real(cx, &rm.repo);
    assert!(!view.read_with(cx, |v, _| v.incoming_row_shown()));
    assert!(cx.debug_bounds("log-row-incoming").is_none());
    assert!(cx.debug_bounds("log-row-outgoing").is_none());
}

#[gpui::test]
fn the_incoming_row_shifts_the_commit_rows_by_one_and_picking_still_hits_the_right_commit(cx: &mut TestAppContext) {
    let (view, cx) = sample(cx, 3, 2);
    assert!(view.read_with(cx, |v, _| v.incoming_row_shown()));
    let (incoming, outgoing, head) = (bounds(cx, "log-row-incoming"), bounds(cx, "log-row-outgoing"), bounds(cx, "log-row-0"));
    assert_eq!(incoming.bottom(), outgoing.top(), "Incoming Changes, then Outgoing Changes, then HEAD, with no gap");
    assert_eq!(outgoing.bottom(), head.top());
    click(cx, "log-row-2");
    settle(&view, cx);
    assert_eq!(view.read_with(cx, |v, _| v.state().selected.clone()), Some(sample_hash(2)));
    click(cx, "log-row-incoming");
    settle(&view, cx);
    assert_eq!(view.read_with(cx, |v, _| v.range().map(|r| r.kind)), Some(RangeKind::Incoming));
    assert_eq!(files(&view, cx).len(), 3);
    assert_eq!(view.read_with(cx, |v, _| v.state().selected.clone()), Some(sample_hash(2)), "the commit selection is kept under the range");
}

#[gpui::test]
fn filtering_removes_both_rows_and_drops_the_range(cx: &mut TestAppContext) {
    let (view, cx) = sample(cx, 3, 2);
    click(cx, "log-row-incoming");
    settle(&view, cx);
    assert!(view.read_with(cx, |v, _| v.range().is_some()));
    view.update(cx, |v, cx| v.filter_text("Commit number 1", cx));
    settle(&view, cx);
    assert!(!view.read_with(cx, |v, _| v.incoming_row_shown()));
    assert!(view.read_with(cx, |v, _| v.range().is_none()));
    assert!(cx.debug_bounds("log-row-incoming").is_none() && cx.debug_bounds("log-row-outgoing").is_none());
}
