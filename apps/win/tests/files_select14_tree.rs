use super::files_select14_kit;

use files_select14_kit::paint;
use gpui::{TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::files::{FilesView, TreePhase};
use orrery_win::vm::channels::{ChannelError, ChannelHub, Channels, Reply, publish};
use orrery_win::vm::files::{LocalFileSource, join};
use orrery_win::window::main_win::install_globals;
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Default)]
struct Disk {
    dirs: Mutex<BTreeMap<String, Vec<(String, bool)>>>,
    listed: Mutex<Vec<String>>,
    watched: Mutex<Vec<String>>,
}

impl Disk {
    fn put(&self, dir: &str, entries: &[(&str, bool)]) {
        self.dirs.lock().insert(dir.to_owned(), entries.iter().map(|(n, d)| ((*n).to_owned(), *d)).collect());
    }

    fn listed(&self, dir: &str) -> usize {
        self.listed.lock().iter().filter(|d| d.as_str() == dir).count()
    }

    fn total(&self) -> usize {
        self.listed.lock().len()
    }
}

impl Channels for Disk {
    fn call(&self, channel: &str, args: &[Value]) -> Reply {
        match channel {
            "ccm:list-dir" => {
                let dir = args[0]["dir"].as_str().unwrap_or_default().replace('\\', "/");
                self.listed.lock().push(dir.clone());
                let rows = self.dirs.lock().get(&dir).cloned();
                Ok(rows.map_or(Value::Null, |r| Value::Array(r.into_iter().map(|(name, directory)| json!({"name": name, "directory": directory, "outOfRoot": false})).collect())))
            }
            "ccm:watch" | "ccm:unwatch" => {
                self.watched.lock().push(format!("{channel} {}", args[0].as_str().unwrap_or_default().replace('\\', "/")));
                Ok(json!(true))
            }
            "ccm:read-file" => Ok(json!({"kind": "text", "text": "x"})),
            _ => Err(ChannelError::NotPorted(channel.to_owned())),
        }
    }
}

fn setup<'a>(disk: &Arc<Disk>, cx: &'a mut TestAppContext) -> (gpui::Entity<FilesView>, &'a mut VisualTestContext) {
    let hub: Arc<dyn Channels> = disk.clone();
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    cx.update(|cx| cx.set_global(ChannelHub(hub)));
    let (view, vcx) = cx.add_window_view(|_, cx| FilesView::new("/r".into(), Arc::new(LocalFileSource), cx));
    vcx.simulate_resize(gpui::size(gpui::px(1280.0), gpui::px(800.0)));
    vcx.run_until_parked();
    (view, vcx)
}

fn changed(paths: &[&str], cx: &mut VisualTestContext) {
    cx.update(|_, cx| publish("ccm:preview-changed", json!({"root": "/r", "tokens": [], "paths": paths}), cx));
    cx.run_until_parked();
}

fn names(view: &gpui::Entity<FilesView>, cx: &VisualTestContext) -> Vec<String> {
    view.read_with(cx, |v, _| v.tree_rows().iter().map(|r| r.entry.name.clone()).collect())
}

fn world(cx: &mut TestAppContext) -> (Arc<Disk>, gpui::Entity<FilesView>, &mut VisualTestContext) {
    let disk = Arc::new(Disk::default());
    disk.put("/r", &[("a", true), ("b", true), ("x.txt", false)]);
    disk.put("/r/a", &[("f.txt", false)]);
    disk.put("/r/b", &[("h.txt", false)]);
    let (view, cx) = setup(&disk, cx);
    view.update(cx, |v, cx| v.toggle(&join("/r", "a"), cx));
    view.update(cx, |v, cx| v.toggle(&join("/r", "b"), cx));
    paint(cx);
    (disk, view, cx)
}

#[gpui::test]
fn a_new_and_a_removed_file_show_up_without_reloading_other_folders(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    assert_eq!(names(&view, cx), ["a", "f.txt", "b", "h.txt", "x.txt"]);
    assert!(disk.watched.lock().iter().any(|w| w == "ccm:watch /r"));
    let before = disk.total();
    disk.put("/r/a", &[("f.txt", false), ("new.txt", false)]);
    changed(&["/r/a/new.txt"], cx);
    assert_eq!(names(&view, cx), ["a", "f.txt", "new.txt", "b", "h.txt", "x.txt"]);
    assert_eq!((disk.total() - before, disk.listed("/r/a")), (1, 2), "one listing, of the one folder that changed");
    disk.put("/r/a", &[("new.txt", false)]);
    changed(&["\\r\\a\\f.txt"], cx);
    assert_eq!(names(&view, cx), ["a", "new.txt", "b", "h.txt", "x.txt"]);
}

#[gpui::test]
fn a_folder_that_is_not_open_is_skipped_and_listed_fresh_when_opened(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    view.update(cx, |v, cx| v.toggle(&join("/r", "b"), cx));
    cx.run_until_parked();
    let before = disk.total();
    disk.put("/r/b", &[("h.txt", false), ("late.txt", false)]);
    changed(&["/r/b/late.txt", "/r/never/seen/deep.txt"], cx);
    assert_eq!(disk.total(), before, "closed and unknown folders cost nothing");
    view.update(cx, |v, cx| v.toggle(&join("/r", "b"), cx));
    cx.run_until_parked();
    assert!(names(&view, cx).contains(&"late.txt".to_owned()));
}

#[gpui::test]
fn a_burst_of_events_is_gathered_into_few_listings(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    let before = disk.listed("/r/a");
    disk.put("/r/a", &[("f.txt", false), ("z.txt", false)]);
    cx.update(|_, cx| {
        for i in 0..30 {
            publish("ccm:preview-changed", json!({"root": "/r", "tokens": [], "paths": [format!("/r/a/z{i}.txt")]}), cx);
        }
    });
    cx.run_until_parked();
    assert!(disk.listed("/r/a") - before <= 2, "30 events, at most 2 listings");
    assert!(names(&view, cx).contains(&"z.txt".to_owned()));
    assert_eq!(disk.listed("/r/b"), 1);
}

#[gpui::test]
fn the_open_file_the_selection_and_the_scroll_survive_a_refresh(cx: &mut TestAppContext) {
    let disk = Arc::new(Disk::default());
    let many: Vec<(String, bool)> = (0..200).map(|i| (format!("f{i:03}.txt"), false)).collect();
    let rows: Vec<(&str, bool)> = many.iter().map(|(n, d)| (n.as_str(), *d)).collect();
    disk.put("/r", &rows);
    let (view, cx) = setup(&disk, cx);
    paint(cx);
    view.update(cx, |v, cx| v.open_file("/r/f150.txt", None, cx));
    paint(cx);
    view.update(cx, |v, cx| v.reveal("/r/f150.txt", None, cx));
    paint(cx);
    let top = view.read_with(cx, |v, _| v.tree_scroll_top());
    assert!(top < 0.0, "the tree was scrolled to the open file");
    let mut more = rows.clone();
    more.push(("g-new.txt", false));
    disk.put("/r", &more);
    changed(&["/r/g-new.txt"], cx);
    paint(cx);
    assert_eq!(view.read_with(cx, |v, _| (v.open_path().map(|p| p.replace('\\', "/")), v.tree_rows().len(), v.tree_scroll_top())), (Some("/r/f150.txt".to_owned()), 201, top));
}

#[gpui::test]
fn a_deleted_open_folder_leaves_no_rows_behind_and_an_empty_root_fills_up(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    disk.put("/r", &[("b", true), ("x.txt", false)]);
    changed(&["/r/a"], cx);
    assert_eq!(names(&view, cx), ["b", "h.txt", "x.txt"]);
    let empty = Arc::new(Disk::default());
    empty.put("/r", &[]);
    let (view2, cx2) = setup(&empty, cx);
    assert_eq!(view2.read_with(cx2, |v, _| v.tree_phase().clone()), TreePhase::Empty);
    empty.put("/r", &[("first.txt", false)]);
    changed(&["/r/first.txt"], cx2);
    assert_eq!(view2.read_with(cx2, |v, _| v.tree_phase().clone()), TreePhase::Ready);
    assert_eq!(names(&view2, cx2), ["first.txt"]);
}
