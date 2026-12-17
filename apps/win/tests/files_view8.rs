use gpui::{TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::files::{Ask, FilesView, ViewMode, Viewer};
use orrery_win::vm::channels::{ChannelError, ChannelHub, Channels, Reply};
use orrery_win::vm::files::{FileError, SampleFileSource};
use orrery_win::window::main_win::install_globals;
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Default)]
struct Script {
    files: Mutex<HashMap<String, Value>>,
    other: Mutex<HashMap<String, Reply>>,
    calls: Mutex<Vec<(String, Vec<Value>)>>,
}

impl Script {
    fn file(&self, path: &str, reply: Value) {
        self.files.lock().insert(path.replace('\\', "/"), reply);
    }

    fn text(&self, path: &str, text: &str) {
        self.file(path, json!({"kind": "text", "text": text}));
    }

    fn on(&self, channel: &str, reply: Reply) {
        self.other.lock().insert(channel.to_owned(), reply);
    }

    fn reads(&self) -> Vec<String> {
        self.calls.lock().iter().filter(|(c, _)| c == "ccm:read-file").filter_map(|(_, a)| a.first().and_then(Value::as_str).map(|s| s.replace('\\', "/"))).collect()
    }

    fn count(&self, channel: &str) -> usize {
        self.calls.lock().iter().filter(|(c, _)| c == channel).count()
    }
}

impl Channels for Script {
    fn call(&self, channel: &str, args: &[Value]) -> Reply {
        self.calls.lock().push((channel.to_owned(), args.to_vec()));
        if channel == "ccm:read-file" {
            let p = args.first().and_then(Value::as_str).unwrap_or_default().replace('\\', "/");
            return Ok(self.files.lock().get(&p).cloned().unwrap_or(json!({"kind": "missing"})));
        }
        self.other.lock().get(channel).cloned().unwrap_or(Err(ChannelError::NotPorted(channel.to_owned())))
    }
}

struct Wrap(Arc<Script>);

impl Channels for Wrap {
    fn call(&self, channel: &str, args: &[Value]) -> Reply {
        self.0.call(channel, args)
    }
}

fn setup<'a>(script: &Arc<Script>, cx: &'a mut TestAppContext) -> (gpui::Entity<FilesView>, &'a mut VisualTestContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    let hub = ChannelHub(Arc::new(Wrap(script.clone())));
    cx.update(|cx| cx.set_global(hub));
    let (view, vcx) = cx.add_window_view(|_, cx| FilesView::new("/r".into(), Arc::new(SampleFileSource), cx));
    vcx.run_until_parked();
    (view, vcx)
}

fn open(view: &gpui::Entity<FilesView>, path: &str, line: Option<u32>, cx: &mut VisualTestContext) {
    view.update(cx, |v, cx| v.open_file(path, line, cx));
    cx.run_until_parked();
}

#[gpui::test]
fn markdown_opens_as_preview_and_links_stay_inside_the_app_rules(cx: &mut TestAppContext) {
    let s = Arc::new(Script::default());
    s.text("/r/README.md", "# Title\n\n[doc](docs/n.md) [up](../../x.md) [web](https://a.dev) [abs](file:///c:/x)\n\n```\n[code](c.md)\n```\n");
    s.text("/r/docs/n.md", "plain");
    let (view, cx) = setup(&s, cx);
    open(&view, "/r/README.md", None, cx);
    view.read_with(cx, |v, _| {
        assert_eq!(*v.viewer(), Viewer::Text);
        assert!(v.md_on());
        assert_eq!(v.md_block_count(), 3);
    });
    let before = s.reads().len();
    view.update(cx, |v, cx| v.open_link("../../x.md", cx));
    view.update(cx, |v, cx| v.open_link("file:///c:/x", cx));
    view.update(cx, |v, cx| v.open_link("javascript:alert(1)", cx));
    view.update(cx, |v, cx| v.open_link("#top", cx));
    cx.run_until_parked();
    assert_eq!(s.reads().len(), before, "escaping or unsafe links never read a file");
    view.update(cx, |v, cx| v.open_link("docs/n.md", cx));
    cx.run_until_parked();
    assert_eq!(s.reads().last().map(String::as_str), Some("/r/docs/n.md"));
    view.read_with(cx, |v, _| assert_eq!(v.open_path().map(|p| p.replace('\\', "/")).as_deref(), Some("/r/docs/n.md")));
}

#[gpui::test]
fn markdown_toggles_to_source_and_a_line_request_forces_source(cx: &mut TestAppContext) {
    let s = Arc::new(Script::default());
    s.text("/r/README.md", "# A\n\ntext\n");
    let (view, cx) = setup(&s, cx);
    open(&view, "/r/README.md", None, cx);
    view.update(cx, |v, cx| v.set_doc_mode(ViewMode::Source, cx));
    view.read_with(cx, |v, _| assert!(!v.md_on() && v.line_count() == 4));
    view.update(cx, |v, cx| v.set_doc_mode(ViewMode::Preview, cx));
    view.read_with(cx, |v, _| assert!(v.md_on()));
    open(&view, "/r/README.md", Some(3), cx);
    view.read_with(cx, |v, _| assert!(!v.md_on() && v.target_line() == Some(2)));
    open(&view, "/r/other.txt", None, cx);
    s.text("/r/other.md", "# B");
    open(&view, "/r/other.md", None, cx);
    view.read_with(cx, |v, _| assert!(v.md_on()));
}

#[gpui::test]
fn json_tree_expands_filters_and_moves_with_the_keyboard(cx: &mut TestAppContext) {
    let s = Arc::new(Script::default());
    s.text("/r/a.json", r#"{"name": "x", "deep": {"inner": {"k": 1}}, "tags": [1, 2]}"#);
    let (view, cx) = setup(&s, cx);
    open(&view, "/r/a.json", None, cx);
    view.read_with(cx, |v, _| assert!(!v.tree_on() && v.doc_mode() == ViewMode::Source));
    view.update(cx, |v, cx| v.set_doc_mode(ViewMode::Preview, cx));
    view.read_with(cx, |v, _| {
        assert!(v.tree_on());
        assert_eq!(v.tree_paths().len(), 4);
    });
    view.update_in(cx, |v, window, cx| v.focus_tree(window, cx));
    cx.run_until_parked();
    for _ in 0..5 {
        if view.read_with(cx, |v, _| v.tree_selected()).as_deref() == Some("deep") {
            break;
        }
        cx.simulate_keystrokes("down");
    }
    assert_eq!(view.read_with(cx, |v, _| v.tree_selected()).as_deref(), Some("deep"));
    cx.simulate_keystrokes("right");
    view.read_with(cx, |v, _| assert!(v.tree_paths().contains(&"deep.inner".to_owned())));
    cx.simulate_keystrokes("left");
    view.read_with(cx, |v, _| assert!(!v.tree_paths().contains(&"deep.inner".to_owned())));
    cx.simulate_keystrokes("left");
    assert_eq!(view.read_with(cx, |v, _| v.tree_selected()).as_deref(), Some(""));
    view.update(cx, |v, cx| v.search("inner", cx));
    view.read_with(cx, |v, _| assert!(v.tree_paths().contains(&"deep.inner".to_owned()) && !v.tree_paths().contains(&"tags[0]".to_owned())));
    view.update(cx, |v, cx| v.search("", cx));
    view.update(cx, |v, cx| v.tree_toggle("tags", cx));
    view.read_with(cx, |v, _| assert!(v.tree_paths().contains(&"tags[1]".to_owned())));
}

#[gpui::test]
fn broken_json_stays_in_code_with_the_reason_and_yaml_reads(cx: &mut TestAppContext) {
    let s = Arc::new(Script::default());
    s.text("/r/bad.json", "{oops");
    s.text("/r/c.yaml", "a:\n  - 1\n  - b: 2\n");
    s.text("/r/odd.yml", "a: *missing\n");
    let (view, cx) = setup(&s, cx);
    open(&view, "/r/bad.json", None, cx);
    view.update(cx, |v, cx| v.set_doc_mode(ViewMode::Preview, cx));
    view.read_with(cx, |v, _| assert!(!v.tree_on() && v.doc_mode() == ViewMode::Source && v.tree_error().is_some()));
    open(&view, "/r/c.yaml", None, cx);
    view.update(cx, |v, cx| v.set_doc_mode(ViewMode::Preview, cx));
    view.read_with(cx, |v, _| assert!(v.tree_on() && v.tree_error().is_none() && v.tree_paths().len() == 2));
    open(&view, "/r/odd.yml", None, cx);
    view.update(cx, |v, cx| v.set_doc_mode(ViewMode::Preview, cx));
    view.read_with(cx, |v, _| assert!(!v.tree_on() && v.tree_error().is_some()));
}

#[gpui::test]
fn images_are_probed_and_the_limits_state_why(cx: &mut TestAppContext) {
    let dir = std::env::temp_dir().join(format!("orrery-v8-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let png = dir.join("p.png");
    image::RgbaImage::new(40, 30).save(&png).expect("png");
    let big = dir.join("big.svg");
    std::fs::write(&big, vec![b'x'; 3 << 20]).expect("big");
    let s = Arc::new(Script::default());
    s.file("/r/p.png", json!({"kind": "image", "path": png.to_string_lossy(), "size": 99}));
    s.file("/r/big.svg", json!({"kind": "image", "path": big.to_string_lossy(), "size": 99}));
    s.file("/r/blob.bin", json!({"kind": "binary", "size": 5000}));
    s.file("/r/huge.txt", json!({"kind": "too-large", "size": 3_000_000}));
    let (view, cx) = setup(&s, cx);
    open(&view, "/r/p.png", None, cx);
    view.read_with(cx, |v, _| assert!(matches!(v.viewer(), Viewer::Image(i) if (i.width, i.height) == (40, 30)) && v.line_count() == 0));
    open(&view, "/r/big.svg", None, cx);
    view.read_with(cx, |v, _| assert!(matches!(v.viewer(), Viewer::ImageLimit { .. })));
    open(&view, "/r/blob.bin", None, cx);
    view.read_with(cx, |v, _| assert_eq!(*v.viewer(), Viewer::Binary(5000)));
    s.on("ccm:open-path", Ok(json!("ok")));
    view.update(cx, |v, cx| v.open_external(cx));
    cx.run_until_parked();
    assert_eq!(s.count("ccm:open-path"), 1);
    view.read_with(cx, |v, _| assert_eq!(v.external_note(), None));
    s.on("ccm:open-path", Ok(json!("denied")));
    view.update(cx, |v, cx| v.open_external(cx));
    cx.run_until_parked();
    view.read_with(cx, |v, _| assert_eq!(v.external_note(), Some("files.external.denied")));
    open(&view, "/r/huge.txt", None, cx);
    view.read_with(cx, |v, _| assert_eq!(*v.viewer(), Viewer::TooLarge(3_000_000)));
    let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn a_blocked_path_asks_only_on_click_and_reloads_when_granted(cx: &mut TestAppContext) {
    let s = Arc::new(Script::default());
    s.file("/r/secret.txt", json!({"kind": "denied"}));
    let (view, cx) = setup(&s, cx);
    open(&view, "/r/secret.txt", None, cx);
    view.read_with(cx, |v, _| assert_eq!(*v.viewer(), Viewer::Failed(FileError::Denied)));
    assert_eq!(s.count("ccm:request-access"), 0, "nothing is asked until the click");
    s.on("ccm:request-access", Ok(json!(false)));
    view.update(cx, |v, cx| v.ask_access(cx));
    cx.run_until_parked();
    assert_eq!(s.count("ccm:request-access"), 1);
    view.read_with(cx, |v, _| assert_eq!((v.ask_state(), v.viewer().clone()), (Ask::Refused, Viewer::Failed(FileError::Denied))));
    let reads = s.reads().len();
    s.on("ccm:request-access", Ok(json!(true)));
    s.text("/r/secret.txt", "now readable");
    view.update(cx, |v, cx| v.ask_access(cx));
    cx.run_until_parked();
    assert_eq!(s.reads().len(), reads + 1);
    view.read_with(cx, |v, _| assert!(*v.viewer() == Viewer::Text && v.line_count() == 1 && v.ask_state() == Ask::Idle));
}

#[gpui::test]
fn missing_files_show_the_not_found_state(cx: &mut TestAppContext) {
    let s = Arc::new(Script::default());
    let (view, cx) = setup(&s, cx);
    open(&view, "/r/gone.txt", None, cx);
    view.read_with(cx, |v, _| assert_eq!(*v.viewer(), Viewer::Failed(FileError::NotFound)));
}

fn click_until(cx: &mut VisualTestContext, xs: &[f32], ys: std::ops::Range<usize>, step: usize, done: impl Fn(&mut VisualTestContext) -> bool) -> bool {
    for y in ys.step_by(step) {
        for x in xs {
            cx.simulate_click(gpui::point(gpui::px(*x), gpui::px(y as f32)), gpui::Modifiers::none());
            cx.run_until_parked();
            if done(cx) {
                return true;
            }
        }
    }
    false
}

#[gpui::test]
fn a_real_mouse_click_toggles_a_tree_arrow(cx: &mut TestAppContext) {
    let s = Arc::new(Script::default());
    s.text("/r/a.json", r#"{"a": {"b": 1}, "c": [1]}"#);
    let (view, cx) = setup(&s, cx);
    open(&view, "/r/a.json", None, cx);
    view.update(cx, |v, cx| v.set_doc_mode(ViewMode::Preview, cx));
    let open_rows = view.read_with(cx, |v, _| v.tree_paths().len());
    assert!(open_rows > 1);
    let v2 = view.clone();
    assert!(click_until(cx, &[236.0], 40..300, 5, move |cx| v2.read_with(cx, |v, _| v.tree_paths().len()) != open_rows), "no click toggled a row");
    view.read_with(cx, |v, _| assert_eq!(v.tree_paths(), [String::new()]));
    let v3 = view.clone();
    assert!(click_until(cx, &[236.0], 40..300, 5, move |cx| v3.read_with(cx, |v, _| v.tree_paths().len()) > 1), "second click did not reopen");
}

fn bmp() -> Vec<u8> {
    let mut b = vec![b'B', b'M'];
    b.extend(70u32.to_le_bytes());
    b.extend([0u8; 4]);
    b.extend(54u32.to_le_bytes());
    b.extend(40u32.to_le_bytes());
    b.extend(2i32.to_le_bytes());
    b.extend(2i32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(24u16.to_le_bytes());
    b.extend([0u8; 24]);
    b.extend([200u8; 16]);
    b
}

fn ico() -> Vec<u8> {
    let mut png = Vec::new();
    image::RgbaImage::new(4, 4).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).expect("png");
    let mut ico = vec![0u8, 0, 1, 0, 1, 0, 4, 4, 0, 0, 1, 0, 32, 0];
    ico.extend((png.len() as u32).to_le_bytes());
    ico.extend(22u32.to_le_bytes());
    ico.extend(png);
    ico
}

#[gpui::test]
fn every_image_kind_is_decoded_for_real_or_said_to_be_unviewable(cx: &mut TestAppContext) {
    let dir = std::env::temp_dir().join(format!("orrery-kinds-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let mut png = Vec::new();
    image::RgbaImage::new(5, 5).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).expect("png");
    let svg = b"<svg xmlns='http://www.w3.org/2000/svg' width='8' height='8'><rect width='8' height='8' fill='red'/></svg>".to_vec();
    let mut avif = vec![0u8, 0, 0, 0x1c];
    avif.extend(b"ftypavif");
    avif.extend([0u8; 40]);
    let cases: Vec<(&str, Option<gpui::ImageFormat>, Vec<u8>)> =
        vec![("a.png", Some(gpui::ImageFormat::Png), png), ("a.bmp", Some(gpui::ImageFormat::Bmp), bmp()), ("a.ico", Some(gpui::ImageFormat::Ico), ico()), ("a.svg", Some(gpui::ImageFormat::Svg), svg), ("a.avif", None, avif)];
    let s = Arc::new(Script::default());
    for (name, _, bytes) in &cases {
        let p = dir.join(name);
        std::fs::write(&p, bytes).expect("write");
        s.file(&format!("/r/{name}"), json!({"kind": "image", "path": p.to_string_lossy(), "size": bytes.len()}));
    }
    let (view, cx) = setup(&s, cx);
    for (name, format, bytes) in cases {
        open(&view, &format!("/r/{name}"), None, cx);
        match format {
            Some(f) => {
                let decoded = cx.update(|_, cx| gpui::Image::from_bytes(f, bytes).to_image_data(cx.svg_renderer()).is_ok());
                assert!(decoded, "gpui cannot decode {name}");
                view.read_with(cx, |v, _| assert!(matches!(v.viewer(), Viewer::Image(_)), "{name}: {:?}", v.viewer()));
            }
            None => view.read_with(cx, |v, _| assert_eq!(*v.viewer(), Viewer::ImageUnsupported(52), "{name}")),
        }
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[gpui::test]
fn a_20000_line_file_is_read_once_and_kept_whole(cx: &mut TestAppContext) {
    let body: String = (0..20_000).map(|i| format!("    let value_{i} = compute({i}, \"text\") + other_{i};\n")).collect();
    let s = Arc::new(Script::default());
    s.text("/r/big.rs", &body);
    let (view, cx) = setup(&s, cx);
    open(&view, "/r/big.rs", None, cx);
    view.read_with(cx, |v, _| assert!(*v.viewer() == Viewer::Text && v.line_count() == 20_001));
    assert_eq!(s.reads().len(), 1, "one read, one parse");
}

#[gpui::test]
fn a_hub_that_is_offline_says_not_ready_and_retry_reads_once_it_is_back(cx: &mut TestAppContext) {
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    cx.update(|cx| cx.set_global(ChannelHub(Arc::new(orrery_win::vm::channels::OfflineChannels))));
    let (view, vcx) = cx.add_window_view(|_, cx| FilesView::new("/r".into(), Arc::new(SampleFileSource), cx));
    vcx.run_until_parked();
    open(&view, "/r/a.txt", None, vcx);
    view.read_with(vcx, |v, _| assert_eq!(*v.viewer(), Viewer::NotReady));
    let s = Arc::new(Script::default());
    s.text("/r/a.txt", "back");
    vcx.update(|_, cx| cx.set_global(ChannelHub(Arc::new(Wrap(s.clone())))));
    view.update(vcx, |v, cx| v.retry(cx));
    vcx.run_until_parked();
    view.read_with(vcx, |v, _| assert!(*v.viewer() == Viewer::Text && v.line_count() == 1));
}

