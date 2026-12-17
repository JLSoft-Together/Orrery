#![cfg(all(feature = "host", windows))]

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use core_instance::compat::windows::{Hold, hold, legacy_alive};
use core_instance::compat::{Inbox, tauri_names};
use host_core::facade::{InstanceOptions, InstanceStart, instance_acquire};
use orrery_win::boot::{single, tauri_compat};
use orrery_win::host::bridge::bridge;
use orrery_win::vm::core_env::{self, Identity};
use orrery_win::vm::core_source::{CoreSlot, CoreSource, host_config_with};
use orrery_win::vm::notify::RecordingNotifier;
use orrery_win::vm::source::{Conn, SessionSource, SourceMsg};

type Vars = HashMap<&'static str, String>;

struct Home(PathBuf);

impl Home {
    fn new(tag: &str) -> Home {
        let dir = std::env::temp_dir().join(format!("orrery-win-release-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("AppData").join("Local")).expect("home");
        Home(dir)
    }

    fn data(&self) -> PathBuf {
        self.0.join("AppData").join("Local").join("ccm")
    }

    fn vars(&self) -> Vars {
        let s = |p: PathBuf| p.to_string_lossy().into_owned();
        HashMap::from([
            ("USERPROFILE", s(self.0.clone())),
            ("HOME", s(self.0.clone())),
            ("LOCALAPPDATA", s(self.0.join("AppData").join("Local"))),
            ("CLAUDE_CONFIG_DIR", s(self.0.join("claude"))),
            ("CCM_CODEX", "0".to_owned()),
            ("CCM_DEEPSEEK", "0".to_owned()),
            ("CCM_VERIFY_PROCESSES", "0".to_owned()),
        ])
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn as_release(vars: Vars) -> impl Fn(&str) -> Option<String> {
    move |k| core_env::resolve(Identity::Real, &|k| vars.get(k).cloned(), Path::new("Z:\\never"), k)
}

fn free_port() -> u16 {
    std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).expect("port").port()
}

fn sources(sub: &str) -> Vec<(PathBuf, String)> {
    fn walk(dir: &Path, out: &mut Vec<(PathBuf, String)>) {
        for p in std::fs::read_dir(dir).expect("dir").flatten().map(|e| e.path()) {
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push((p.clone(), std::fs::read_to_string(&p).expect("read")));
            }
        }
    }
    let mut out = Vec::new();
    walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join(sub), &mut out);
    out
}

#[test]
fn only_the_app_entry_point_can_switch_to_the_real_data() {
    let claim = ["core_env::", "claim("].concat();
    let run = ["boot::", "run("].concat();
    let holds = |sub: &str, needle: &str| -> Vec<String> {
        sources(sub).into_iter().filter(|(_, t)| t.contains(needle)).map(|(p, _)| p.file_name().unwrap_or_default().to_string_lossy().into_owned()).collect()
    };
    assert_eq!(holds("src", &claim), ["mod.rs"]);
    assert_eq!(holds("src", &run), ["main.rs"]);
    assert!(holds("tests", &claim).is_empty() && holds("tests", &run).is_empty());
    let boot = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/boot/mod.rs")).expect("boot");
    let body = boot.split("pub fn run()").nth(1).expect("run");
    assert!(body.trim_start_matches([' ', '{', '\r', '\n']).starts_with(&claim), "the identity is set before anything reads a path");
}

#[test]
fn a_test_process_opens_neither_the_real_folder_nor_the_tauri_mutex() {
    let real = core_env::real_data_dir(&|k| std::env::var(k).ok());
    assert_eq!(core_env::current(), Identity::Dev);
    assert_ne!(single::data_dir(), real);
    assert!(!tauri_compat::enabled());
    let cfg = host_config_with(&|k| (k == "LOCALAPPDATA").then(|| "Z:\\never".to_owned())).expect("config");
    assert_ne!(cfg.data_dir, PathBuf::from("Z:\\never\\ccm"));
    assert_ne!(cfg.port, 4317);
    assert_ne!(host_core::legacy::keyring_service(), core_env::REAL_KEYRING);
}

#[test]
fn the_release_config_lands_in_the_folder_and_port_of_the_installed_app() {
    let home = Home::new("config");
    let cfg = host_config_with(&as_release(home.vars())).expect("config");
    assert_eq!(cfg.data_dir, home.data());
    assert_eq!(cfg.serve.monitor.data_dir, home.data());
    assert_eq!(cfg.port, if core_env::is_release() { 4437 } else { 4317 });
    assert!(!home.data().exists(), "reading the config writes nothing");
}

#[test]
fn a_release_start_is_refused_while_the_tauri_app_runs() {
    let home = Home::new("legacy");
    let dir = home.data();
    std::fs::create_dir_all(&dir).expect("data");
    let names = tauri_names(&format!("dev.ccm.win17.test{}", std::process::id()));
    let inbox = || Arc::new(Inbox::new(Box::new(|_: &str| false), Box::new(|_| {})));
    assert!(!legacy_alive(&names));
    let Hold::Held(old_app) = hold(&names, inbox()).expect("mutex") else { panic!("mutex taken") };
    let start = |names| instance_acquire(&InstanceOptions::new(dir.clone(), "stable", "5.0.0", Vec::new(), legacy_alive(names)), &|_| panic!("never asks")).expect("acquire");
    assert!(tauri_compat::enabled_for(core_env::identity_for(true, false) == Identity::Real, false));
    assert!(matches!(start(&names), InstanceStart::LegacyRunning));
    assert!(!dir.join("instance.json").exists());
    assert!(matches!(hold(&names, inbox()).expect("mutex"), Hold::LegacyRunning));
    drop(old_app);
    assert!(matches!(start(&names), InstanceStart::Owner(_)));
}

#[test]
fn the_release_core_writes_instance_json_where_the_claude_hook_looks() {
    let home = Home::new("boot");
    let port = free_port();
    let mut vars = home.vars();
    vars.insert("CCM_PORT", port.to_string());
    let get = Arc::new(as_release(vars));
    let dir = PathBuf::from(get("CCM_DATA_DIR").expect("dir"));
    assert_eq!(dir, home.data());
    std::fs::create_dir_all(&dir).expect("data");
    let InstanceStart::Owner(instance) = instance_acquire(&InstanceOptions::new(dir.clone(), single::channel_id(), single::VERSION, Vec::new(), false), &|_| false).expect("acquire") else { panic!("not owner") };
    instance.publish_headless(Arc::new(|_| {}), None).expect("publish");
    let info = core_instance::read_info(&dir.join("instance.json")).expect("instance.json");
    assert_eq!((info.pid, info.channel.as_str()), (std::process::id(), single::channel_id()));

    let slot = CoreSlot::new();
    let (ui, fx, _calls, _flags) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
    let (tx, rx) = async_channel::unbounded();
    Box::new(CoreSource::new(slot.clone(), ui, fx).with_lookup(Arc::new(move |k| get(k))).headless()).start(tx);
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut live = false;
    while !live && Instant::now() < deadline {
        match rx.try_recv() {
            Ok(SourceMsg::Conn(c)) => live = c == Conn::Live,
            Ok(_) => {}
            Err(_) => std::thread::sleep(Duration::from_millis(40)),
        }
    }
    assert!(live, "never live");
    let core = slot.core().expect("core");
    assert_eq!((core.data_dir.clone(), core.port), (dir.clone(), port));
    slot.shutdown();
    drop(instance);
}

#[test]
fn the_claude_hook_bridge_and_the_release_app_agree_on_the_folder() {
    let bin = Path::new(env!("CARGO_MANIFEST_DIR")).join("../core/target/debug/orrery-bridge.exe");
    if !bin.is_file() {
        eprintln!("SKIPPED: build it with cargo build -p core-bridge in apps/core");
        return;
    }
    let home = Home::new("hook");
    let vars = home.vars();
    let mut child = Command::new(bin)
        .arg("hook-bridge")
        .env_clear()
        .envs(["USERPROFILE", "LOCALAPPDATA"].map(|k| (k, vars[k].clone())))
        .env("SystemRoot", std::env::var("SystemRoot").unwrap_or_default())
        .stdin(Stdio::piped())
        .spawn()
        .expect("bridge");
    let id = "0123abcd-0000-4000-8000-abcdef012345";
    let msg = serde_json::json!({ "session_id": id, "hook_event_name": "PreCompact", "trigger": "manual" }).to_string();
    child.stdin.take().expect("stdin").write_all(msg.as_bytes()).expect("write");
    assert!(child.wait().expect("exit").success());
    let app = host_config_with(&as_release(vars)).expect("config").data_dir;
    assert!(app.join("hooks").join(format!("{id}.json")).is_file());
}
