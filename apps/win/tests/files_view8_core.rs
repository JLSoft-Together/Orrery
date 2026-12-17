#![cfg(feature = "host")]

use gpui::TestAppContext;
use host_core::facade::BootOptions;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::files::{FilesView, Gate, gate_of};
use orrery_win::host::bridge::{UiCall, bridge};
use orrery_win::vm::channels::{ChannelHub, Channels, publish};
use orrery_win::vm::commands::ChannelCommands;
use orrery_win::vm::core_source::{CoreChannels, CoreSlot, CoreSource, Lookup};
use orrery_win::vm::file_list::list_view;
use orrery_win::vm::file_view::{Loaded, ReadError, read_view};
use orrery_win::vm::files::{FileError, LocalFileSource, READ_LIMIT};
use orrery_win::vm::notify::RecordingNotifier;
use orrery_win::window::main_win::install_globals;
use orrery_win::vm::source::{Conn, SessionSource, SourceMsg};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn isolate(dir: &Path, port: u16) -> Lookup {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir.join("claude").join("projects")).unwrap_or_default();
    let home = dir.to_string_lossy().into_owned();
    let vars: HashMap<&'static str, String> = HashMap::from([
        ("CCM_DATA_DIR", home.clone()),
        ("CCM_PORT", port.to_string()),
        ("HOME", home.clone()),
        ("USERPROFILE", home),
        ("CLAUDE_CONFIG_DIR", dir.join("claude").to_string_lossy().into_owned()),
        ("CCM_KEYRING_SERVICE", "Orrery Win Test".to_owned()),
        ("CCM_CODEX", "0".to_owned()),
        ("CCM_DEEPSEEK", "0".to_owned()),
        ("CCM_VERIFY_PROCESSES", "0".to_owned()),
        ("CCM_UPDATE_FEED", "http://127.0.0.1:9/none".to_owned()),
    ]);
    Arc::new(move |k| vars.get(k).cloned())
}

fn kind(hub: &CoreChannels, path: &Path) -> Value {
    hub.call("ccm:read-file", &[json!(path.to_string_lossy())]).expect("read-file is served by the desk")
}

struct Live {
    slot: Arc<CoreSlot>,
    calls: async_channel::Receiver<UiCall>,
    _kept: Box<dyn std::any::Any>,
}

fn boot(dir: &Path) -> Live {
    let port = std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).map(|a| a.port()).unwrap_or(4498);
    let lookup = isolate(dir, port);
    let slot = CoreSlot::new();
    let (ui, fx, calls, _flags) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
    let (commands, cmd_rx) = ChannelCommands::pair();
    let (tx, rx) = async_channel::unbounded();
    let options = BootOptions { desk: true, mcp: false };
    Box::new(CoreSource::new(slot.clone(), ui, fx).with_lookup(lookup).with_options(options).with_commands(cmd_rx)).start(tx);
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut live = false;
    while Instant::now() < deadline && !live {
        match rx.try_recv() {
            Ok(SourceMsg::Conn(Conn::Live)) => live = true,
            Ok(_) => {}
            Err(_) => std::thread::sleep(Duration::from_millis(40)),
        }
    }
    assert!(live, "core never live");
    Live { slot, calls, _kept: Box::new((rx, commands)) }
}

fn real(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn grant(live: &Live, dir: &Path) {
    let core = live.slot.core().expect("core");
    assert!(core.preview().expect("preview gate installed").gate.grant_folder(&real(dir)));
}

#[test]
fn the_files_view_reads_through_the_real_desk_gate() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("files8-{}", std::process::id()));
    let live = boot(&dir);
    let slot = live.slot.clone();
    let (granted, other) = (dir.join("granted"), dir.join("other"));
    std::fs::create_dir_all(granted.join("src")).expect("granted");
    std::fs::create_dir_all(&other).expect("other");
    std::fs::write(granted.join("a.txt"), "hello").expect("text");
    std::fs::write(granted.join("blob.dat"), [1u8, 0, 2, 0]).expect("binary");
    std::fs::write(granted.join("big.txt"), vec![b'x'; (2 << 20) + 1]).expect("big");
    image::RgbaImage::new(3, 3).save(granted.join("p.png")).expect("png");
    std::fs::write(other.join("secret.txt"), "nope").expect("secret");
    grant(&live, &granted);
    let hub = CoreChannels::new(slot.clone());
    assert_eq!(hub.call("ccm:full-access", &[json!(false)]), Ok(json!(false)));

    let text = kind(&hub, &granted.join("a.txt"));
    assert_eq!((text["kind"].as_str(), text["text"].as_str()), (Some("text"), Some("hello")));
    assert_eq!(kind(&hub, &granted.join("none.txt"))["kind"], "missing");
    assert_eq!(kind(&hub, &granted.join("blob.dat"))["kind"], "binary");
    assert_eq!(kind(&hub, &granted.join("big.txt"))["kind"], "too-large");
    let image = kind(&hub, &granted.join("p.png"));
    assert_eq!(image["kind"], "image");
    assert!(image["path"].as_str().is_some_and(|p| p.ends_with("p.png")));
    assert_eq!(kind(&hub, &other.join("secret.txt"))["kind"], "denied");

    let via: Arc<dyn Channels> = Arc::new(CoreChannels::new(slot.clone()));
    let read = |p: PathBuf| read_view(Some(via.clone()), &LocalFileSource, &p.to_string_lossy(), READ_LIMIT);
    assert_eq!(read(granted.join("a.txt")), Ok(Loaded::Text("hello".into())));
    assert_eq!(read(granted.join("blob.dat")), Ok(Loaded::Binary(4)));
    assert!(matches!(read(granted.join("big.txt")), Ok(Loaded::TooLarge(n)) if n == (2 << 20) + 1));
    assert!(matches!(read(granted.join("p.png")), Ok(Loaded::Image(..))));
    assert_eq!(read(granted.join("none.txt")), Err(ReadError::File(FileError::NotFound)));
    assert_eq!(read(other.join("secret.txt")), Err(ReadError::File(FileError::Denied)), "denied is not rescued by reading the disk");

    let list = |root: &Path, dir: &Path| list_view(Some(&via), &LocalFileSource, &real(root), &real(dir)).map(|l| l.into_iter().map(|e| (e.name, e.is_dir)).collect::<Vec<_>>());
    let names = |v: &[(&str, bool)]| Ok(v.iter().map(|(n, d)| ((*n).to_owned(), *d)).collect::<Vec<_>>());
    assert_eq!(list(&granted, &granted), names(&[("src", true), ("a.txt", false), ("big.txt", false), ("blob.dat", false), ("p.png", false)]));
    assert_eq!(list(&granted, &granted.join("src")), names(&[]));
    assert_eq!(list(&other, &other), Err(ReadError::File(FileError::Denied)), "full access is off and the folder was never allowed");
    assert_eq!(list(&granted, &other), Err(ReadError::File(FileError::NotFound)), "a folder outside the root is not listed");
    let link = granted.join("away");
    if junction(&link, &other) {
        assert!(list(&granted, &granted).is_ok_and(|l| l.contains(&("away".to_owned(), false))));
        assert_eq!(list(&granted, &link), Err(ReadError::File(FileError::NotFound)), "a link that leaves the root does not open");
        let _ = std::fs::remove_dir(&link);
    }

    assert_eq!(gate_of(&hub.call("ccm:project-root", &[json!(granted.to_string_lossy())])), Gate::Ready);
    slot.shutdown();
}

fn junction(link: &Path, target: &Path) -> bool {
    let (link, target) = (real(link).replace('/', "\\"), real(target).replace('/', "\\"));
    cfg!(windows) && std::process::Command::new("cmd").args(["/c", "mklink", "/J", &link, &target]).output().is_ok_and(|o| o.status.success())
}

fn pump(live: &Live, view: &gpui::Entity<FilesView>, cx: &mut gpui::VisualTestContext, done: impl Fn(&FilesView) -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        while let Ok(call) = live.calls.try_recv() {
            if let UiCall::Event(name, payload) = call {
                cx.update(|_, cx| publish(&name, payload, cx));
            }
        }
        cx.run_until_parked();
        if view.read_with(cx, |v, _| done(v)) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    false
}

#[gpui::test]
fn a_file_changed_on_disk_shows_up_in_the_view(cx: &mut TestAppContext) {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("files8w-{}", std::process::id()));
    let live = boot(&dir);
    let project = dir.join("project");
    std::fs::create_dir_all(&project).expect("project");
    let file = project.join("a.txt");
    std::fs::write(&file, "one").expect("write");
    grant(&live, &project);
    let hub: Arc<dyn Channels> = Arc::new(CoreChannels::new(live.slot.clone()));
    cx.update(|cx| install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx));
    cx.update(|cx| cx.set_global(ChannelHub(hub)));
    let root = real(&project);
    let (view, cx) = cx.add_window_view(|_, cx| FilesView::new(root.clone(), Arc::new(LocalFileSource), cx));
    view.update(cx, |v, cx| v.open_file(&real(&file), None, cx));
    assert!(pump(&live, &view, cx, |v| v.line_count() == 1), "first read");
    std::fs::write(&file, "one\ntwo\nthree").expect("write");
    assert!(pump(&live, &view, cx, |v| v.line_count() == 3), "the change never reached the view");
    let swap = project.join("a.txt.tmp");
    std::fs::write(&swap, "1\n2\n3\n4\n5").expect("write");
    std::fs::rename(&swap, &file).expect("rename");
    assert!(pump(&live, &view, cx, |v| v.line_count() == 5), "an atomic save never reached the view");
    drop(view);
    cx.update(|window, _| window.remove_window());
    (**cx).update(|_| {});
    cx.run_until_parked();
    assert_eq!(CoreChannels::new(live.slot.clone()).call("ccm:unwatch", &[json!(root)]), Ok(json!(false)), "nothing is left to release after the view closed");
    live.slot.shutdown();
}
