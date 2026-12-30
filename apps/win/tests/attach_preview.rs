use gpui::{AppContext, ClipboardEntry, ClipboardItem, Entity, ExternalPaths, FileDropEvent, Image, ImageFormat, TestAppContext, VisualTestContext};
use orrery_win::app::root::{Page, Root};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::agent::AttachSheet;
use orrery_win::features::workspace::AgentTool;
use orrery_win::features::workspace::layout::LocalLaunch;
use orrery_win::term::{PaneHost, PaneHosts, PaneOpen, Paste, RemotePty, TermFeed};
use orrery_win::ui::kit::SheetView;
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::vm::dto::{Event, Terminal};
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::fixture_channels::sample;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use orrery_win::vm::source::SourceMsg;
use orrery_win::window::main_win::install_globals;
use std::path::PathBuf;
use std::sync::Arc;

type Sheet = Entity<SheetView<AttachSheet>>;

fn start(cx: &mut TestAppContext, fake: FakeChannels) -> (Entity<Root>, Arc<DevPaneInput>, &mut VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(Arc::new(fake)));
    });
    let vm = cx.new(|cx| VmModel::start(Box::new(FixtureSource::new()), false, cx));
    cx.run_until_parked();
    let input = Arc::new(DevPaneInput::default());
    let services = Services::with_input(input.clone());
    let (root, cx) = cx.add_window_view(|window, cx| Root::new(vm, services, window, cx));
    cx.run_until_parked();
    (root, input, cx)
}

fn attach(root: &Entity<Root>, sid: &str, cx: &mut VisualTestContext) -> Sheet {
    root.update_in(cx, |r, window, cx| r.agent_tool(AgentTool::Attach, sid.into(), window, cx));
    cx.run_until_parked();
    root.read_with(cx, |r, _| r.dialog().cloned()).expect("dialog").downcast::<SheetView<AttachSheet>>().unwrap_or_else(|_| panic!("attach sheet"))
}

fn open(cx: &mut TestAppContext, fake: FakeChannels) -> (Sheet, Arc<DevPaneInput>, &mut VisualTestContext) {
    let (root, input, cx) = start(cx, fake);
    let sheet = attach(&root, "t-rail", cx);
    (sheet, input, cx)
}

fn paste_in_pane(root: &Entity<Root>, item: ClipboardItem, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.activate_window();
        root.update(cx, |r, cx| {
            r.show_page(Page::Workspace, window, cx);
            r.workspace().clone().update(cx, |w, cx| w.open_session("t-rail", window, cx));
        })
    });
    cx.run_until_parked();
    cx.write_to_clipboard(item);
    cx.dispatch_action(Paste);
    cx.run_until_parked();
}

struct Pty;

impl RemotePty for Pty {
    fn input(&self, _: &[u8]) -> bool {
        true
    }
    fn resize(&self, _: u16, _: u16) {}
    fn close(&self) {}
}

struct Host;

impl PaneHost for Host {
    fn owner(&self, _: &[u32]) -> Option<String> {
        None
    }
    fn open(&self, _: &PaneOpen, _: u16, _: u16, feed: TermFeed) -> Result<Box<dyn RemotePty>, String> {
        feed.marks().lock().pid = Some(4242);
        Ok(Box::new(Pty))
    }
}

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let dir = std::env::temp_dir().join(format!("orrery-attach-preview-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        Dir(dir)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn png(dir: &Dir, name: &str) -> PathBuf {
    let path = dir.0.join(name);
    image::RgbaImage::from_pixel(800, 400, image::Rgba([200, 20, 20, 255])).save(&path).expect("png");
    path
}

fn thumb_width(sheet: &Sheet, path: &str, cx: &mut VisualTestContext) -> Option<i32> {
    sheet.read_with(cx, |v, _| v.thumb(path).map(|i| i.size(0).width.0))
}

fn items(sheet: &Sheet, cx: &mut VisualTestContext) -> Vec<String> {
    sheet.read_with(cx, |v, _| v.model().items.clone())
}

#[gpui::test]
fn image_dropped_on_the_dialog_is_added(cx: &mut TestAppContext) {
    let dir = Dir::new("drop");
    let path = png(&dir, "drop.png");
    let (sheet, input, cx) = open(cx, sample());
    let position = cx.update(|w, _| w.viewport_size().center());
    let paths = ExternalPaths([path.clone()].into_iter().collect());
    cx.simulate_event(FileDropEvent::Entered { position, paths });
    cx.simulate_event(FileDropEvent::Submit { position });
    cx.run_until_parked();
    assert_eq!(items(&sheet, cx), vec![path.to_string_lossy().into_owned()]);
    assert_eq!(thumb_width(&sheet, &path.to_string_lossy(), cx), Some(256));
    assert!(input.sent().is_empty());
}

#[gpui::test]
fn ctrl_v_adds_the_clipboard_image(cx: &mut TestAppContext) {
    let dir = Dir::new("clip");
    let bytes = std::fs::read(png(&dir, "clip.png")).expect("bytes");
    let (sheet, _, cx) = open(cx, sample());
    cx.write_to_clipboard(ClipboardItem::new_image(&Image::from_bytes(ImageFormat::Png, bytes)));
    cx.simulate_keystrokes("ctrl-v");
    cx.run_until_parked();
    let got = items(&sheet, cx);
    assert_eq!(got.len(), 1);
    assert_eq!(thumb_width(&sheet, &got[0], cx), Some(256));
    let _ = std::fs::remove_file(&got[0]);
}

#[gpui::test]
fn paste_takes_files_copied_in_explorer(cx: &mut TestAppContext) {
    let dir = Dir::new("copied");
    let path = png(&dir, "copied.png");
    let (sheet, _, cx) = open(cx, sample());
    let paths = ExternalPaths([path.clone()].into_iter().collect());
    cx.write_to_clipboard(ClipboardItem { entries: vec![ClipboardEntry::ExternalPaths(paths)] });
    sheet.update(cx, |v, cx| v.trigger("paste", None, None, cx));
    assert_eq!(items(&sheet, cx), vec![path.to_string_lossy().into_owned()]);
}

#[gpui::test]
fn picked_images_get_a_preview_and_other_files_do_not(cx: &mut TestAppContext) {
    let dir = Dir::new("picked");
    let image = png(&dir, "a.png").to_string_lossy().into_owned();
    let broken = dir.0.join("broken.png").to_string_lossy().into_owned();
    std::fs::write(&broken, b"nope").expect("broken");
    let text = dir.0.join("b.txt").to_string_lossy().into_owned();
    std::fs::write(&text, b"hi").expect("text");
    let (sheet, _, cx) = open(cx, sample().with("ccm:pick-files", serde_json::json!([broken, image, text])));
    sheet.update(cx, |v, cx| v.trigger("pick", None, None, cx));
    cx.run_until_parked();
    assert_eq!(items(&sheet, cx).len(), 3);
    assert_eq!(thumb_width(&sheet, &image, cx), Some(256));
    assert_eq!(thumb_width(&sheet, &text, cx), None);
    assert_eq!(thumb_width(&sheet, &broken, cx), None);
    sheet.update(cx, |v, cx| v.trigger("remove", Some(&image), None, cx));
    assert_eq!(thumb_width(&sheet, &image, cx), None);
}

#[gpui::test]
fn an_image_pasted_in_the_pane_is_shown_as_sent(cx: &mut TestAppContext) {
    let dir = Dir::new("pane");
    let bytes = std::fs::read(png(&dir, "pane.png")).expect("bytes");
    let (root, input, cx) = start(cx, sample());
    paste_in_pane(&root, ClipboardItem::new_image(&Image::from_bytes(ImageFormat::Png, bytes)), cx);
    let sheet = attach(&root, "t-rail", cx);
    let got = items(&sheet, cx);
    assert_eq!(got.len(), 1);
    assert_eq!(thumb_width(&sheet, &got[0], cx), Some(256));
    assert!(sheet.read_with(cx, |v, _| v.model().sent.contains(&got[0])));
    sheet.update(cx, |v, cx| v.trigger("insert", None, None, cx));
    cx.run_until_parked();
    assert!(input.sent().is_empty());
    assert!(items(&attach(&root, "t-log", cx), cx).is_empty());
    let sheet = attach(&root, "t-rail", cx);
    sheet.update(cx, |v, cx| v.trigger("clearSent", None, None, cx));
    assert!(items(&attach(&root, "t-rail", cx), cx).is_empty());
    let _ = std::fs::remove_file(&got[0]);
}

#[gpui::test]
fn image_files_pasted_in_the_pane_are_shown_and_other_files_are_not(cx: &mut TestAppContext) {
    let dir = Dir::new("pane-files");
    let image = png(&dir, "shot.png");
    let text = dir.0.join("notes.txt");
    std::fs::write(&text, b"hi").expect("text");
    let (root, _, cx) = start(cx, sample());
    let paths = ExternalPaths([image.clone(), text].into_iter().collect());
    paste_in_pane(&root, ClipboardItem { entries: vec![ClipboardEntry::ExternalPaths(paths)] }, cx);
    let sheet = attach(&root, "t-rail", cx);
    assert_eq!(items(&sheet, cx), vec![image.to_string_lossy().into_owned()]);
}

#[gpui::test]
fn an_image_pasted_in_a_pane_opened_here_is_shown(cx: &mut TestAppContext) {
    let dir = Dir::new("own");
    let bytes = std::fs::read(png(&dir, "own.png")).expect("bytes");
    let (root, _, cx) = start(cx, sample());
    cx.update(|window, cx| {
        window.activate_window();
        cx.set_global(PaneHosts(Arc::new(Host)));
        root.update(cx, |r, cx| {
            r.show_page(Page::Workspace, window, cx);
            r.workspace().clone().update(cx, |w, cx| w.launch_local(LocalLaunch::shell_in(None), window, cx));
        })
    });
    cx.run_until_parked();
    let claude = Terminal { id: "t-own".into(), status: "idle".into(), process_id: Some(4300), parent_process_id: Some(4242), ..Default::default() };
    root.read_with(cx, |r, _| r.vm().clone()).update(cx, |m, cx| m.apply_batch(vec![SourceMsg::Events(vec![Event::TerminalUpsert(claude)])], cx));
    cx.run_until_parked();
    cx.write_to_clipboard(ClipboardItem::new_image(&Image::from_bytes(ImageFormat::Png, bytes)));
    cx.dispatch_action(Paste);
    cx.run_until_parked();
    let sheet = attach(&root, "t-own", cx);
    let got = items(&sheet, cx);
    assert_eq!(got.len(), 1);
    assert_eq!(thumb_width(&sheet, &got[0], cx), Some(256));
    let _ = std::fs::remove_file(&got[0]);
}
