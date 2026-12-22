use super::git_support;

use git_support::{Failing, Repo, mount};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orrery_win::features::changes::ChangesView;
use orrery_win::features::changes::model::{Confirm, Note};
use orrery_win::vm::git_process::ProcessGitSource;
use std::sync::Arc;
use std::sync::atomic::Ordering;

const GH: &str = "ghp_A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6";

fn try_commit(view: &Entity<ChangesView>, cx: &mut VisualTestContext) {
    view.update(cx, |v, cx| {
        v.set_commit_message("Add it", cx);
        v.commit(cx);
    });
    cx.run_until_parked();
}

fn hit_paths(view: &Entity<ChangesView>, cx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(cx, |v, _| match &v.state().confirm {
        Some(Confirm::Secrets { hits, .. }) => hits.iter().map(|h| h.path.clone()).collect(),
        other => vec![format!("no secret dialog: {other:?} {:?}", v.state().note)],
    })
}

fn staged(tag: &str, name: &str, body: &[u8], setup: impl Fn(&Repo)) -> Repo {
    let r = Repo::new(tag);
    r.write("base", "x\n");
    r.save("base");
    setup(&r);
    r.write_bytes(name, body);
    r.git(&["add", "-A"]);
    r
}

fn expect_hit(cx: &mut TestAppContext, r: &Repo) {
    let before = r.head();
    let (view, cx) = mount(cx, r, Arc::new(ProcessGitSource::default()));
    try_commit(&view, cx);
    assert_eq!(hit_paths(&view, cx), ["a.txt"]);
    assert_eq!(r.head(), before);
}

fn body() -> String {
    format!("token {GH}\n")
}

#[gpui::test]
fn h6_an_external_diff_tool_does_not_hide_a_secret(cx: &mut TestAppContext) {
    let r = staged("h6a", "a.txt", body().as_bytes(), |r| {
        r.git(&["config", "diff.external", "true"]);
    });
    expect_hit(cx, &r);
}

#[gpui::test]
fn h6_the_no_diff_attribute_does_not_hide_a_secret(cx: &mut TestAppContext) {
    let r = staged("h6b", "a.txt", body().as_bytes(), |r| r.write(".gitattributes", "*.txt -diff\n"));
    expect_hit(cx, &r);
}

#[gpui::test]
fn h6_utf16_does_not_hide_a_secret(cx: &mut TestAppContext) {
    let wide: Vec<u8> = [0xff, 0xfe].into_iter().chain(body().encode_utf16().flat_map(u16::to_le_bytes)).collect();
    let r = staged("h6c", "a.txt", &wide, |_| ());
    expect_hit(cx, &r);
}

#[gpui::test]
fn h6_a_text_filter_does_not_hide_a_secret(cx: &mut TestAppContext) {
    let r = staged("h6d", "a.txt", body().as_bytes(), |r| {
        r.write(".gitattributes", "*.txt diff=hide\n");
        r.git(&["config", "diff.hide.textconv", "echo nothing #"]);
    });
    expect_hit(cx, &r);
}

#[gpui::test]
fn h7_names_with_spaces_and_accents_keep_their_rules_and_can_be_unstaged(cx: &mut TestAppContext) {
    for (i, name) in ["my app.yaml", "cấu hình.yaml", "my b/cấu b/app.yaml"].into_iter().enumerate() {
        let r = staged(&format!("h7-{i}"), name, b"api_key: Qw9ErT5yU3iO1pAs\n", |_| ());
        r.write("ok.txt", "fine\n");
        r.git(&["add", "-A"]);
        let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
        try_commit(&view, cx);
        assert_eq!(hit_paths(&view, cx), [name]);
        view.update(cx, |v, cx| v.unstage_secret(name, cx));
        cx.run_until_parked();
        assert_eq!(r.git(&["diff", "--cached", "--name-only"]), "ok.txt");
        view.read_with(cx, |v, _| assert!(v.state().confirm.is_none() && v.state().note.is_none()));
    }
}

#[gpui::test]
fn h7_an_env_file_in_a_folder_with_a_space_is_flagged(cx: &mut TestAppContext) {
    let r = staged("h7e", "my b/.env", b"A=1\n", |_| ());
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    try_commit(&view, cx);
    assert_eq!(hit_paths(&view, cx), ["my b/.env"]);
}

#[gpui::test]
fn m5_no_commit_goes_through_when_the_file_list_failed(cx: &mut TestAppContext) {
    let r = staged("m5", "a.txt", b"one\n", |_| ());
    r.save("second");
    r.write("a.txt", &body());
    r.git(&["add", "-A"]);
    let before = r.head();
    let git = Arc::new(Failing::default());
    let (view, cx) = mount(cx, &r, git.clone());
    view.update(cx, |v, cx| v.toggle_amend(cx));
    view.read_with(cx, |v, _| assert!(v.state().flow.amending()));
    git.status.store(true, Ordering::SeqCst);
    view.update(cx, |v, cx| v.refresh(cx));
    cx.run_until_parked();
    try_commit(&view, cx);
    assert_eq!(r.head(), before);
    view.read_with(cx, |v, cx| assert_eq!(v.commit_message(cx), "Add it"));
}

#[gpui::test]
fn m7_a_secret_far_along_a_very_long_line_is_found(cx: &mut TestAppContext) {
    for (i, pad) in [5_000usize, 16_370, 40_000].into_iter().enumerate() {
        let r = staged(&format!("m7-{i}"), "a.js", format!("{} {GH};\n", "a;".repeat(pad / 2)).as_bytes(), |_| ());
        let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
        try_commit(&view, cx);
        assert_eq!(hit_paths(&view, cx), ["a.js"], "{pad}");
    }
}

#[gpui::test]
fn a_clean_commit_passes_even_with_a_large_binary(cx: &mut TestAppContext) {
    let r = staged("clean", "big.bin", &vec![7u8; 9 << 20], |_| ());
    let before = r.head();
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    try_commit(&view, cx);
    assert_ne!(r.head(), before);
    view.read_with(cx, |v, cx| {
        assert!(matches!(v.state().note, Some(Note::Committed(_))));
        assert_eq!(v.commit_message(cx), "");
    });
}
