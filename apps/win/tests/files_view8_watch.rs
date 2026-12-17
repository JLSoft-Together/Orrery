use gpui::{ListOffset, TestAppContext, VisualTestContext, px};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::files::{FilesView, TreePhase, ViewMode, Viewer};
use orrery_win::vm::channels::{ChannelError, ChannelHub, Channels, FakeChannels, publish};
use orrery_win::vm::file_view::ReadError;
use orrery_win::vm::files::{FileError, LocalFileSource, SampleFileSource};
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::sync::Arc;

fn text(body: &str) -> Value {
    json!({"kind": "text", "text": body})
}

fn fake() -> Arc<FakeChannels> {
    Arc::new(FakeChannels::default().with("ccm:watch", json!(true)).with("ccm:unwatch", json!(true)).with("ccm:list-dir", json!([])))
}

fn setup<'a>(f: &Arc<FakeChannels>, cx: &'a mut TestAppContext) -> (gpui::Entity<FilesView>, &'a mut VisualTestContext) {
    let hub: Arc<dyn Channels> = f.clone();
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    cx.update(|cx| cx.set_global(ChannelHub(hub)));
    let (view, vcx) = cx.add_window_view(|_, cx| FilesView::new("/r".into(), Arc::new(LocalFileSource), cx));
    vcx.run_until_parked();
    (view, vcx)
}

fn changed(path: &str, cx: &mut VisualTestContext) {
    cx.update(|_, cx| publish("ccm:preview-changed", json!({"root": "/r", "tokens": [], "paths": [path]}), cx));
}

fn watch_log(f: &FakeChannels) -> Vec<String> {
    f.calls().iter().filter(|(c, _)| c.ends_with("watch")).map(|(c, a)| format!("{c} {}", a[0].as_str().unwrap_or("").replace('\\', "/"))).collect()
}

#[gpui::test]
fn the_folder_is_watched_while_a_file_is_open(cx: &mut TestAppContext) {
    let f = fake();
    f.set("ccm:read-file", text("a"));
    let (view, cx) = setup(&f, cx);
    for path in ["/r/a.txt", "/r/b.txt", "/r/sub/c.txt"] {
        view.update(cx, |v, cx| v.open_file(path, None, cx));
        cx.run_until_parked();
    }
    let mut log = watch_log(&f);
    log.sort();
    assert_eq!(log, ["ccm:unwatch /r", "ccm:watch /r", "ccm:watch /r", "ccm:watch /r/sub"], "the folder tree and the open file each hold one watch");
    drop(view);
    cx.update(|window, _| window.remove_window());
    (**cx).update(|_| {});
    cx.run_until_parked();
    let mut log = watch_log(&f);
    log.sort();
    assert_eq!(log, ["ccm:unwatch /r", "ccm:unwatch /r", "ccm:unwatch /r/sub", "ccm:watch /r", "ccm:watch /r", "ccm:watch /r/sub"]);
}

#[gpui::test]
fn a_change_reloads_once_and_keeps_the_place(cx: &mut TestAppContext) {
    let f = fake();
    let body = "para\n\n".repeat(400);
    f.set("ccm:read-file", text(&body));
    let (view, cx) = setup(&f, cx);
    view.update(cx, |v, cx| v.open_file("/r/a.md", None, cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| v.md_scroll().scroll_to(ListOffset { item_ix: 120, offset_in_item: px(0.0) }));
    let reads = f.called("ccm:read-file");
    changed("/r/other.md", cx);
    cx.run_until_parked();
    assert_eq!(f.called("ccm:read-file"), reads, "another file in the folder");
    changed("/r/a.md", cx);
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!(v.reloads(), 0, "same content"));
    assert_eq!(f.called("ccm:read-file"), reads + 1);
    f.set("ccm:read-file", text(&format!("{body}last\n")));
    for _ in 0..20 {
        changed("/r/a.md", cx);
    }
    cx.run_until_parked();
    assert!(f.called("ccm:read-file") <= reads + 3, "twenty events, at most two reads");
    view.read_with(cx, |v, _| {
        assert_eq!((v.reloads(), v.md_block_count(), v.md_on()), (1, 401, true));
        assert_eq!(v.md_scroll().logical_scroll_top().item_ix, 120);
    });
}

#[gpui::test]
fn the_open_nodes_and_mode_survive_a_reload(cx: &mut TestAppContext) {
    let f = fake();
    f.set("ccm:read-file", text(r#"{"a": {"b": 1}, "c": 2}"#));
    let (view, cx) = setup(&f, cx);
    view.update(cx, |v, cx| v.open_file("/r/a.json", None, cx));
    cx.run_until_parked();
    view.update(cx, |v, cx| {
        v.set_doc_mode(ViewMode::Preview, cx);
        v.tree_toggle("a", cx);
    });
    f.set("ccm:read-file", text(r#"{"a": {"b": 1, "n": 3}, "c": 2}"#));
    changed("/r/a.json", cx);
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!((v.tree_on(), v.tree_paths()), (true, ["", "a", "a.b", "a.n", "c"].map(str::to_owned).to_vec())));
    f.set("ccm:read-file", json!({"kind": "missing"}));
    changed("/r/a.json", cx);
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!(*v.viewer(), Viewer::Failed(FileError::NotFound)));
}

#[gpui::test]
fn the_folder_list_goes_through_the_gate_and_says_why_it_is_empty(cx: &mut TestAppContext) {
    let f = fake();
    f.set("ccm:list-dir", Value::Null);
    f.set("ccm:project-root", Value::Null);
    let (view, cx) = setup(&f, cx);
    view.read_with(cx, |v, _| assert_eq!(*v.tree_phase(), TreePhase::Failed(FileError::Denied)));
    f.set("ccm:request-access", json!(true));
    f.set("ccm:list-dir", json!([{"name": "src", "directory": true, "outOfRoot": false}, {"name": "away", "directory": true, "outOfRoot": true}]));
    view.update(cx, |v, cx| v.allow_root(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| {
        assert_eq!(*v.tree_phase(), TreePhase::Ready);
        assert_eq!(v.tree_rows().iter().map(|r| (r.entry.name.as_str(), r.entry.is_dir)).collect::<Vec<_>>(), [("src", true), ("away", false)]);
    });
    let dir = view.read_with(cx, |v, _| v.tree_rows()[0].entry.path.clone());
    f.set("ccm:list-dir", Value::Null);
    view.update(cx, |v, cx| v.toggle(&dir, cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!((v.tree_note(), v.tree_rows()[0].expanded), (Some(ReadError::File(FileError::Denied)), false)));
}

#[gpui::test]
fn a_list_before_the_core_is_up_can_be_tried_again(cx: &mut TestAppContext) {
    let f = Arc::new(FakeChannels::default().failing("ccm:list-dir", ChannelError::Offline));
    let (view, cx) = setup(&f, cx);
    view.read_with(cx, |v, _| assert_eq!(*v.tree_phase(), TreePhase::NotReady));
    f.set("ccm:list-dir", json!([{"name": "a.rs", "directory": false}]));
    view.update(cx, |v, cx| v.retry_tree(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!((v.tree_phase().clone(), v.tree_rows().len()), (TreePhase::Ready, 1)));
}

#[gpui::test]
fn without_a_hub_the_local_source_is_used(cx: &mut TestAppContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let (view, cx) = cx.add_window_view(|_, cx| FilesView::new("/r".into(), Arc::new(SampleFileSource), cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!(*v.tree_phase(), TreePhase::Ready));
}
