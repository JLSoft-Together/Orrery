use gpui::{TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::files::{Ask, FilesView, ViewMode, Viewer};
use orrery_win::vm::channels::{ChannelError, ChannelHub, Channels, Reply};
use orrery_win::vm::files::SampleFileSource;
use orrery_win::window::main_win::install_globals;
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Default)]
struct Script {
    replies: Mutex<HashMap<String, Reply>>,
    calls: Mutex<Vec<(String, String)>>,
}

impl Script {
    fn on(&self, channel: &str, path: &str, reply: Reply) {
        self.replies.lock().insert(format!("{channel} {path}"), reply);
    }

    fn text(&self, path: &str, text: &str) {
        self.on("ccm:read-file", path, Ok(json!({"kind": "text", "text": text})));
    }

    fn reads(&self, path: &str) -> usize {
        self.calls.lock().iter().filter(|(c, p)| c == "ccm:read-file" && p == path).count()
    }
}

impl Channels for Script {
    fn call(&self, channel: &str, args: &[Value]) -> Reply {
        let path = args.first().and_then(Value::as_str).unwrap_or_default().replace('\\', "/");
        self.calls.lock().push((channel.to_owned(), path.clone()));
        let hit = self.replies.lock().get(&format!("{channel} {path}")).cloned();
        hit.unwrap_or(Err(ChannelError::NotPorted(channel.to_owned())))
    }
}

fn setup<'a>(s: &Arc<Script>, cx: &'a mut TestAppContext) -> (gpui::Entity<FilesView>, &'a mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let hub: Arc<dyn Channels> = s.clone();
    cx.update(|cx| cx.set_global(ChannelHub(hub)));
    let (view, vcx) = cx.add_window_view(|_, cx| FilesView::new("/r".into(), Arc::new(SampleFileSource), cx));
    vcx.run_until_parked();
    (view, vcx)
}

fn open(view: &gpui::Entity<FilesView>, path: &str, cx: &mut VisualTestContext) {
    view.update(cx, |v, cx| v.open_file(path, None, cx));
    cx.run_until_parked();
}

#[gpui::test]
fn access_granted_for_an_older_file_does_not_touch_the_newer_one(cx: &mut TestAppContext) {
    for granted in [true, false] {
        let s = Arc::new(Script::default());
        s.on("ccm:read-file", "/r/old.txt", Ok(json!({"kind": "denied"})));
        s.on("ccm:request-access", "/r/old.txt", Ok(json!(granted)));
        s.text("/r/new.txt", "new");
        let (view, cx) = setup(&s, cx);
        open(&view, "/r/old.txt", cx);
        view.update(cx, |v, cx| {
            v.ask_access(cx);
            v.open_file("/r/new.txt", None, cx);
        });
        cx.run_until_parked();
        view.read_with(cx, |v, _| assert_eq!((v.viewer().clone(), v.ask_state()), (Viewer::Text, Ask::Idle), "granted {granted}"));
        assert_eq!(s.reads("/r/new.txt"), 1, "granted {granted}");
    }
}

#[gpui::test]
fn a_gate_that_is_not_ready_offers_a_retry(cx: &mut TestAppContext) {
    let s = Arc::new(Script::default());
    s.on("ccm:read-file", "/r/a.txt", Err(ChannelError::Failed("preview gate not ready".into())));
    let (view, cx) = setup(&s, cx);
    open(&view, "/r/a.txt", cx);
    view.read_with(cx, |v, _| assert_eq!(*v.viewer(), Viewer::NotReady));
    s.text("/r/a.txt", "ok");
    view.update(cx, |v, cx| v.retry(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!(*v.viewer(), Viewer::Text));
}

#[gpui::test]
fn a_hostile_yaml_file_falls_back_to_code(cx: &mut TestAppContext) {
    let s = Arc::new(Script::default());
    s.text("/r/deep.yaml", &"[".repeat(1 << 20));
    let (view, cx) = setup(&s, cx);
    open(&view, "/r/deep.yaml", cx);
    view.update(cx, |v, cx| v.set_doc_mode(ViewMode::Preview, cx));
    view.read_with(cx, |v, _| assert_eq!((v.tree_on(), v.tree_error().is_some()), (false, true)));
}

fn gif(side: u16, frames: usize) -> Vec<u8> {
    let mut b = b"GIF89a".to_vec();
    b.extend(side.to_le_bytes());
    b.extend(side.to_le_bytes());
    b.extend([0x80, 0, 0, 0, 0, 0, 255, 255, 255]);
    for _ in 0..frames {
        b.extend([0x2c, 0, 0, 0, 0, 1, 0, 1, 0, 0, 2, 2, 0x44, 1, 0]);
    }
    b.push(0x3b);
    b
}

#[gpui::test]
fn a_gif_with_too_many_pixels_shows_one_frame(cx: &mut TestAppContext) {
    let dir = std::env::temp_dir().join(format!("orrery-gif-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let s = Arc::new(Script::default());
    for (name, side, frames) in [("small.gif", 20, 3), ("bomb.gif", 4000, 200)] {
        let p = dir.join(name);
        std::fs::write(&p, gif(side, frames)).expect("gif");
        s.on("ccm:read-file", &format!("/r/{name}"), Ok(json!({"kind": "image", "path": p.to_string_lossy(), "size": 1})));
    }
    let (view, cx) = setup(&s, cx);
    open(&view, "/r/small.gif", cx);
    view.read_with(cx, |v, _| assert_eq!(v.picture_frames(), Some(3)));
    open(&view, "/r/bomb.gif", cx);
    view.read_with(cx, |v, _| assert_eq!(v.picture_frames(), Some(1)));
    let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn a_two_megabyte_markdown_file_only_draws_what_is_on_screen(cx: &mut TestAppContext) {
    let one = "## Part\n\nSome **bold** text with `code` and a [link](docs/n.md) in it.\n\n- item one\n- item two\n\n```rust\nfn a() {}\nfn b() {}\n```\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n";
    let s = Arc::new(Script::default());
    s.text("/r/big.md", &one.repeat((2 << 20) / one.len()));
    s.text("/r/code.md", &format!("```\n{}```\n", "let x = 1;\n".repeat((2 << 20) / 11)));
    s.text("/r/line.md", &"word ".repeat((2 << 20) / 5));
    let (view, cx) = setup(&s, cx);
    for path in ["/r/big.md", "/r/code.md", "/r/line.md"] {
        let t = std::time::Instant::now();
        open(&view, path, cx);
        let opened = t.elapsed();
        let before = view.read_with(cx, |v, _| v.md_rows_drawn());
        let t = std::time::Instant::now();
        view.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let drawn = view.read_with(cx, |v, _| v.md_rows_drawn()) - before;
        println!("{path}: open {opened:?}, frame {:?}, rows {drawn}", t.elapsed());
        assert!((1..400).contains(&drawn), "{path}: {drawn}");
    }
}
