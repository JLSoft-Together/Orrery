use super::git_support;

use git_support::{Repo, mount, pick};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use orrery_win::features::changes::ChangesView;
use orrery_win::features::changes::pics::{ImageDiff, ImageState, model::Side};
use orrery_win::ui::kit::CompareMode;
use orrery_win::vm::channels::{ChannelError, ChannelHub, Channels, Reply};
use orrery_win::vm::devtools::base64_bytes;
use orrery_win::vm::git_process::ProcessGitSource;
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::sync::Arc;

const BLACK: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAAAAAA6fptVAAAACklEQVR4nGNgAAAAAgABSK+kcQAAAABJRU5ErkJggg==";

struct Core {
    head: Mutex<Value>,
    calls: Mutex<Vec<(String, Value)>>,
}

impl Channels for Core {
    fn call(&self, channel: &str, args: &[Value]) -> Reply {
        let a = args.first().cloned().unwrap_or(Value::Null);
        self.calls.lock().push((channel.to_owned(), a.clone()));
        match channel {
            "ccm:git-show-image" => Ok(self.head.lock().clone()),
            "ccm:read-file" => Ok(json!({"kind": "image", "path": a, "size": 1})),
            _ => Err(ChannelError::NotPorted(channel.to_owned())),
        }
    }
}

fn png() -> Vec<u8> {
    base64_bytes(BLACK).expect("png")
}

fn head_ok() -> Value {
    json!({"ok": true, "dataUrl": format!("data:image/png;base64,{BLACK}"), "size": 1})
}

fn world<'a>(tag: &str, head: Value, cx: &'a mut TestAppContext) -> (Repo, Arc<Core>, Entity<ChangesView>, &'a mut VisualTestContext) {
    let r = Repo::new(tag);
    r.write_bytes("pic.png", &png());
    r.write("note.txt", "a\n");
    r.save("base");
    let mut changed = png();
    changed.push(0);
    r.write_bytes("pic.png", &changed);
    r.write("note.txt", "b\n");
    let core = Arc::new(Core { head: Mutex::new(head), calls: Mutex::default() });
    let hub: Arc<dyn Channels> = core.clone();
    cx.update(|cx| cx.set_global(ChannelHub(hub)));
    let (view, cx) = mount(cx, &r, Arc::new(ProcessGitSource::default()));
    cx.simulate_resize(gpui::size(gpui::px(1280.0), gpui::px(800.0)));
    (r, core, view, cx)
}

fn paint(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
}

fn images(view: &Entity<ChangesView>, cx: &mut VisualTestContext) -> Option<Entity<ImageDiff>> {
    view.read_with(cx, |v, _| v.image_diff().cloned())
}

fn kinds(e: &Entity<ImageDiff>, cx: &mut VisualTestContext) -> (&'static str, &'static str) {
    e.read_with(cx, |v, _| {
        let k = |s: &Side| -> &'static str { match s {
            Side::Absent => "absent",
            Side::Shown(..) => "shown",
            Side::Failed(k) => k,
        }};
        match v.state() {
            ImageState::Loading => ("loading", "loading"),
            ImageState::Failed(k) => (*k, *k),
            ImageState::Ready(p) => (k(&p.old), k(&p.new)),
        }
    })
}

#[gpui::test]
fn an_image_shows_head_against_the_working_file_and_text_files_keep_their_diff(cx: &mut TestAppContext) {
    let (r, core, view, cx) = world("fh-img", head_ok(), cx);
    pick(&view, cx, "pic.png");
    paint(cx);
    let img = images(&view, cx).expect("image view");
    assert_eq!(kinds(&img, cx), ("shown", "shown"));
    let read = core.calls.lock().iter().find(|c| c.0 == "ccm:read-file").map(|c| c.1.clone());
    assert_eq!(read, Some(json!(format!("{}/pic.png", r.path()))));
    let at = cx.debug_bounds("img-diff").expect("mode button").center();
    cx.simulate_click(at, Modifiers::none());
    paint(cx);
    assert_eq!(img.read_with(cx, |v, _| v.model().mode), CompareMode::Diff);
    pick(&view, cx, "note.txt");
    paint(cx);
    assert!(images(&view, cx).is_none());
}

#[gpui::test]
fn a_new_image_shows_one_side(cx: &mut TestAppContext) {
    let (_r, _, view, cx) = world("fh-new", json!({"ok": false, "error": "missing"}), cx);
    pick(&view, cx, "pic.png");
    paint(cx);
    let img = images(&view, cx).expect("image view");
    assert_eq!(kinds(&img, cx), ("absent", "shown"));
    assert!(cx.debug_bounds("img-diff").is_none(), "no compare controls with one side");
}

#[gpui::test]
fn a_timed_out_image_drops_the_late_reply_and_retries(cx: &mut TestAppContext) {
    let (_r, _, view, cx) = world("fh-slow", head_ok(), cx);
    view.update(cx, |v, cx| v.select("pic.png", true, cx));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let img = images(&view, cx).expect("image view");
    img.update(cx, ImageDiff::time_out);
    cx.run_until_parked();
    assert_eq!(kinds(&img, cx).0, "filehist.timeout");
    paint(cx);
    let at = cx.debug_bounds("img-retry").expect("retry").center();
    cx.simulate_click(at, Modifiers::none());
    paint(cx);
    assert_eq!(kinds(&img, cx), ("shown", "shown"));
}

#[gpui::test]
fn a_burst_of_repo_events_runs_one_load_at_a_time_and_never_stays_loading(cx: &mut TestAppContext) {
    let (_r, core, view, cx) = world("fh-burst", head_ok(), cx);
    view.update(cx, |v, cx| v.select("pic.png", true, cx));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let img = images(&view, cx).expect("image view");
    img.update(cx, |v, cx| {
        for _ in 0..30 {
            v.load(cx);
        }
    });
    cx.run_until_parked();
    assert_eq!(kinds(&img, cx), ("shown", "shown"));
    assert_eq!(core.calls.lock().iter().filter(|c| c.0 == "ccm:git-show-image").count(), 2);
}
