use super::files_w5_kit;

use files_w5_kit::*;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use orrery_win::features::files::{EditNote, FilesView};
use orrery_win::vm::browsers::{Browser, BrowserHost, BrowserHub};
use parking_lot::Mutex;
use serde_json::json;
use std::sync::Arc;

const PAGE: &str = "/r/index.html";
const URL: &str = "http://127.0.0.1:9/t/index.html";

#[derive(Default)]
struct Fake {
    names: Vec<&'static str>,
    fail: Mutex<bool>,
    opened: Mutex<Vec<(String, String)>>,
}

impl BrowserHost for Fake {
    fn list(&self) -> Vec<Browser> {
        self.names.iter().map(|n| Browser { id: n.to_lowercase(), name: (*n).to_owned(), icon: None }).collect()
    }
    fn open(&self, id: &str, url: &str) -> bool {
        self.opened.lock().push((id.to_owned(), url.to_owned()));
        !*self.fail.lock()
    }
}

fn page<'a>(names: &[&'static str], cx: &'a mut TestAppContext) -> (Arc<Disk>, Arc<Fake>, Entity<FilesView>, &'a mut VisualTestContext) {
    let fake = Arc::new(Fake { names: names.to_vec(), ..Default::default() });
    let hub: Arc<dyn BrowserHost> = fake.clone();
    cx.update(|cx| cx.set_global(BrowserHub(hub)));
    let (disk, view, cx) = world(cx);
    disk.put(PAGE, "<h1>hi</h1>\n");
    *disk.preview_url.lock() = Some(json!({"url": URL, "root": "/r", "token": "t", "origin": "http://127.0.0.1:9"}));
    view.update(cx, |v, cx| v.open_file(PAGE, None, cx));
    paint(cx);
    (disk, fake, view, cx)
}

fn click(selector: &'static str, cx: &mut VisualTestContext) {
    let at = cx.debug_bounds(selector).expect(selector).center();
    cx.simulate_click(at, Modifiers::default());
    paint(cx);
}

fn note(view: &Entity<FilesView>, cx: &mut VisualTestContext) -> Option<&'static str> {
    view.read_with(cx, |v, _| v.browser_note())
}

#[gpui::test]
fn the_bar_shows_only_for_html(cx: &mut TestAppContext) {
    let (disk, _, view, cx) = page(&["Chrome", "Edge"], cx);
    assert!(cx.debug_bounds("files-browser-bar").is_some());
    assert_eq!(view.read_with(cx, |v, _| v.browser_names()), ["Chrome", "Edge"]);
    start_edit(&view, cx);
    assert!(view.read_with(cx, |v, _| v.is_editing()));
    assert!(cx.debug_bounds("files-browser-bar").is_some());
    disk.put("/r/OLD.HTM", "x\n");
    for (path, shown) in [("/r/a.rs", false), ("/r/OLD.HTM", true)] {
        view.update(cx, |v, cx| v.open_file(path, None, cx));
        paint(cx);
        assert_eq!(cx.debug_bounds("files-browser-bar").is_some(), shown, "{path}");
    }
}

#[gpui::test]
fn no_browser_means_no_bar(cx: &mut TestAppContext) {
    let (_, _, _, cx) = page(&[], cx);
    assert!(cx.debug_bounds("files-browser-bar").is_none());
}

#[gpui::test]
fn no_browser_host_means_no_bar(cx: &mut TestAppContext) {
    let (disk, view, cx) = world(cx);
    disk.put(PAGE, "x\n");
    view.update(cx, |v, cx| v.open_file(PAGE, None, cx));
    paint(cx);
    assert!(cx.debug_bounds("files-browser-bar").is_none());
}

#[gpui::test]
fn the_bar_stays_clear_of_the_minimap(cx: &mut TestAppContext) {
    let (_, _, view, cx) = page(&["Chrome", "Edge"], cx);
    let right = |cx: &mut VisualTestContext| cx.debug_bounds("files-browser-bar").expect("bar").right();
    assert!(right(cx) <= cx.debug_bounds("files-minimap").expect("map").left());
    start_edit(&view, cx);
    assert!(right(cx) <= cx.debug_bounds("files-edit-minimap").expect("map").left());
}

#[gpui::test]
fn a_clean_file_opens_at_once(cx: &mut TestAppContext) {
    let (disk, fake, view, cx) = page(&["Chrome", "Edge"], cx);
    click("files-browser-1", cx);
    assert_eq!(*fake.opened.lock(), [("edge".to_owned(), URL.to_owned())]);
    let asked: Vec<_> = disk.full.lock().iter().filter(|(c, _)| c == "ccm:preview-url").map(|(_, a)| a.clone()).collect();
    assert_eq!(asked, [vec![json!(PAGE), json!("/r")]]);
    assert_eq!(writes(&disk), 0);
    assert_eq!(note(&view, cx), None);
}

#[gpui::test]
fn a_dirty_file_is_saved_first(cx: &mut TestAppContext) {
    let (disk, fake, view, cx) = page(&["Chrome"], cx);
    start_edit(&view, cx);
    type_text(&view, "new ", cx);
    paint(cx);
    click("files-browser-0", cx);
    assert_eq!(writes(&disk), 1);
    assert_eq!(disk.text(PAGE).as_deref(), Some("new <h1>hi</h1>\n"));
    assert_eq!(fake.opened.lock().len(), 1);
    assert!(view.read_with(cx, |v, _| v.is_editing()));
    let order: Vec<String> = disk.log.lock().iter().map(|(c, _)| c.clone()).filter(|c| c == "ccm:file-write" || c == "ccm:preview-url").collect();
    assert_eq!(order, ["ccm:file-write", "ccm:preview-url"]);
}

#[gpui::test]
fn a_failed_save_does_not_open(cx: &mut TestAppContext) {
    let (disk, fake, view, cx) = page(&["Chrome"], cx);
    start_edit(&view, cx);
    type_text(&view, "x", cx);
    *disk.deny_write.lock() = true;
    paint(cx);
    click("files-browser-0", cx);
    assert!(fake.opened.lock().is_empty());
    assert!(view.read_with(cx, |v, _| v.edit_note().is_some()));
}

#[gpui::test]
fn a_conflicting_save_does_not_open(cx: &mut TestAppContext) {
    let (disk, fake, view, cx) = page(&["Chrome"], cx);
    start_edit(&view, cx);
    type_text(&view, "x", cx);
    disk.put(PAGE, "theirs\n");
    paint(cx);
    click("files-browser-0", cx);
    assert!(fake.opened.lock().is_empty());
    assert_eq!(disk.text(PAGE).as_deref(), Some("theirs\n"));
    assert!(view.read_with(cx, |v, _| matches!(v.edit_note(), Some(EditNote::Conflict(_)))));
    click("files-browser-0", cx);
    assert!(fake.opened.lock().is_empty());
}

#[gpui::test]
fn switching_files_cancels_the_open(cx: &mut TestAppContext) {
    let (_, fake, view, cx) = page(&["Chrome"], cx);
    view.update(cx, |v, cx| {
        v.open_in_browser("chrome", cx);
        v.open_file("/r/b.txt", None, cx);
    });
    paint(cx);
    assert!(fake.opened.lock().is_empty());
}

#[gpui::test]
fn a_refused_url_says_so_until_another_file_opens(cx: &mut TestAppContext) {
    let (disk, fake, view, cx) = page(&["Chrome"], cx);
    *disk.preview_url.lock() = None;
    click("files-browser-0", cx);
    assert!(fake.opened.lock().is_empty());
    assert_eq!(note(&view, cx), Some("files.browser.denied"));
    assert!(cx.debug_bounds("files-browser-note").is_some());
    disk.put("/r/two.html", "x\n");
    view.update(cx, |v, cx| v.open_file("/r/two.html", None, cx));
    paint(cx);
    assert_eq!(note(&view, cx), None);
    assert!(cx.debug_bounds("files-browser-note").is_none());
}

#[gpui::test]
fn a_browser_that_does_not_start_says_so_until_the_next_try(cx: &mut TestAppContext) {
    let (_, fake, view, cx) = page(&["Chrome"], cx);
    *fake.fail.lock() = true;
    click("files-browser-0", cx);
    assert_eq!(note(&view, cx), Some("files.browser.failed"));
    assert!(cx.debug_bounds("files-browser-note").is_some());
    *fake.fail.lock() = false;
    click("files-browser-0", cx);
    assert_eq!(note(&view, cx), None);
    assert_eq!(fake.opened.lock().len(), 2);
}
