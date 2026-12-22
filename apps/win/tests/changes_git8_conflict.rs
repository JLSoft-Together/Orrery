use super::git_support;

use core_vm::merge::Pick;
use git_support::{Repo, mount, pick};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orrery_win::features::changes::ChangesView;
use orrery_win::features::changes::model::Note;
use orrery_win::vm::git_flow::{MARKERS, MOVED, NO_BACKUP};
use orrery_win::vm::git_process::ProcessGitSource;
use std::sync::Arc;

fn open<'a>(cx: &'a mut TestAppContext, r: &Repo) -> (Entity<ChangesView>, &'a mut VisualTestContext) {
    let (view, cx) = mount(cx, r, Arc::new(ProcessGitSource::with_data_dir(r.dir.join(".git/orrery"))));
    pick(&view, cx, "a.txt");
    (view, cx)
}

fn rev(view: &Entity<ChangesView>, cx: &mut VisualTestContext) -> u64 {
    view.read_with(cx, |v, _| v.state().flow.conflict.as_ref().map(|c| c.rev).expect("conflict"))
}

fn take(view: &Entity<ChangesView>, cx: &mut VisualTestContext, side: Pick) {
    let at = rev(view, cx);
    view.update(cx, |v, cx| v.take(0, side, at, cx));
    cx.run_until_parked();
}

fn resolve(view: &Entity<ChangesView>, cx: &mut VisualTestContext) {
    let at = rev(view, cx);
    view.update(cx, |v, cx| v.mark_resolved(at, cx));
    cx.run_until_parked();
}

fn note(view: &Entity<ChangesView>, cx: &mut VisualTestContext) -> Option<Note> {
    view.read_with(cx, |v, _| v.state().note.clone())
}

#[gpui::test]
fn each_side_can_be_taken_and_line_endings_stay(cx: &mut TestAppContext) {
    for (i, (side, mid)) in [(Pick::Ours, "mine"), (Pick::Theirs, "theirs"), (Pick::Both, "mine|theirs")].into_iter().enumerate() {
        for (j, eol) in ["\n", "\r\n"].into_iter().enumerate() {
            let r = Repo::conflict(&format!("take-{i}{j}"), eol);
            let (view, cx) = open(cx, &r);
            take(&view, cx, side);
            let want = ["top", &mid.replace('|', eol), "end", ""].join(eol);
            assert_eq!(r.read("a.txt"), want);
            assert!(!r.git(&["ls-files", "-u"]).is_empty());
            assert_eq!(note(&view, cx), None);
            resolve(&view, cx);
            assert_eq!(r.git(&["ls-files", "-u"]), "");
            view.read_with(cx, |v, _| assert!(!v.state().has_conflicts()));
        }
    }
}

#[gpui::test]
fn a_file_changed_on_disk_is_not_overwritten_or_marked(cx: &mut TestAppContext) {
    let r = Repo::conflict("disk", "\n");
    let (view, cx) = open(cx, &r);
    let text = format!("typed elsewhere\n{}", r.read("a.txt"));
    r.write("a.txt", &text);
    take(&view, cx, Pick::Ours);
    assert_eq!(r.read("a.txt"), text);
    assert_eq!(note(&view, cx), Some(Note::Key(MOVED)));
    take(&view, cx, Pick::Ours);
    assert_eq!(r.read("a.txt"), "typed elsewhere\ntop\nmine\nend\n");
    r.write("a.txt", "again\n");
    resolve(&view, cx);
    assert!(!r.git(&["ls-files", "-u"]).is_empty());
    assert_eq!(note(&view, cx), Some(Note::Key(MOVED)));
}

#[gpui::test]
fn mark_resolved_is_refused_while_markers_are_left(cx: &mut TestAppContext) {
    let r = Repo::conflict("left", "\n");
    let (view, cx) = open(cx, &r);
    resolve(&view, cx);
    assert!(!r.git(&["ls-files", "-u"]).is_empty());
    assert_eq!(note(&view, cx), Some(Note::Key(MARKERS)));
}

#[gpui::test]
fn m8_the_text_before_a_take_is_kept_in_local_history(cx: &mut TestAppContext) {
    let r = Repo::conflict("m8", "\n");
    let before = r.read("a.txt");
    let (view, cx) = open(cx, &r);
    take(&view, cx, Pick::Ours);
    assert_ne!(r.read("a.txt"), before);
    let kept: Vec<String> = std::fs::read_dir(r.dir.join(".git/orrery/history"))
        .expect("history")
        .flatten()
        .flat_map(|d| std::fs::read_dir(d.path()).expect("file").flatten().map(|f| std::fs::read_to_string(f.path()).expect("text")))
        .collect();
    assert_eq!(kept, [before]);
}

#[gpui::test]
fn m8_nothing_is_written_when_the_old_text_cannot_be_kept(cx: &mut TestAppContext) {
    let r = Repo::conflict("m8n", "\n");
    let before = r.read("a.txt");
    r.write(".git/orrery", "a file where the folder should be\n");
    let (view, cx) = open(cx, &r);
    take(&view, cx, Pick::Ours);
    assert_eq!(r.read("a.txt"), before);
    assert_eq!(note(&view, cx), Some(Note::Key(NO_BACKUP)));
}

#[gpui::test]
fn m3_a_separator_line_inside_the_content_is_never_cut(cx: &mut TestAppContext) {
    let r = Repo::conflict_of("m3", "Title\nbase\n", "Title\n=======\nmine\n", "Title\ntheirs\n");
    let before = r.read("a.txt");
    assert_eq!(before.matches("=======\n").count(), 2, "{before}");
    let (view, cx) = open(cx, &r);
    for side in [Pick::Ours, Pick::Theirs, Pick::Both] {
        take(&view, cx, side);
        assert_eq!(r.read("a.txt"), before);
    }
    assert!(note(&view, cx).is_some());
    resolve(&view, cx);
    assert!(!r.git(&["ls-files", "-u"]).is_empty());
}

#[gpui::test]
fn m4_markers_of_another_size_still_count_as_a_conflict(cx: &mut TestAppContext) {
    for size in [9, 5] {
        let r = Repo::conflict(&format!("m4-{size}"), "\n");
        r.git(&["merge", "--abort"]);
        r.write(".git/info/attributes", &format!("a.txt conflict-marker-size={size}\n"));
        assert!(!r.run(&["merge", "side"]).0);
        assert!(r.read("a.txt").contains(&format!("{} HEAD", "<".repeat(size))));
        let (view, cx) = open(cx, &r);
        resolve(&view, cx);
        assert!(!r.git(&["ls-files", "-u"]).is_empty(), "{size}");
        assert_eq!(note(&view, cx), Some(Note::Key(MARKERS)));
    }
}
