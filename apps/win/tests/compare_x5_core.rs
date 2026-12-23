#![cfg(feature = "host")]

use host_core::config::BootOptions;
use orrery_win::host::bridge::bridge;
use orrery_win::vm::channels::Channels;
use orrery_win::vm::commands::ChannelCommands;
use orrery_win::vm::core_source::{CoreChannels, CoreSlot, CoreSource, Lookup};
use orrery_win::vm::notify::RecordingNotifier;
use orrery_win::vm::source::SessionSource;
use orrery_win::vm::wt_compare::{self as wt, Outcome, Pair, Ticket};
use serde_json::json;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn free_port() -> u16 {
    std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).map(|a| a.port()).unwrap_or(4498)
}

fn isolate(dir: &Path) -> Lookup {
    let _ = std::fs::remove_dir_all(dir);
    for sub in ["claude", "codex", "data"] {
        std::fs::create_dir_all(dir.join(sub)).expect("dir");
    }
    let text = |p: &Path| p.to_string_lossy().into_owned();
    let env = [
        ("HOME", text(dir)),
        ("USERPROFILE", text(dir)),
        ("GIT_CONFIG_GLOBAL", "/dev/null".to_owned()),
        ("GIT_CONFIG_NOSYSTEM", "1".to_owned()),
        ("CLAUDE_CONFIG_DIR", text(&dir.join("claude"))),
        ("CODEX_HOME", text(&dir.join("codex"))),
        ("CCM_DATA_DIR", text(&dir.join("data"))),
        ("CCM_KEYRING_SERVICE", "Orrery Win Test".to_owned()),
        ("CCM_E2E_CONFIRM", "cancel".to_owned()),
        ("CCM_CODEX", "0".to_owned()),
        ("CCM_VERIFY_PROCESSES", "0".to_owned()),
        ("CCM_UPDATE_FEED", "http://127.0.0.1:9/none".to_owned()),
    ];
    for (k, v) in &env {
        unsafe { std::env::set_var(k, v) };
    }
    let mut vars: HashMap<&'static str, String> = env.into_iter().collect();
    vars.insert("CCM_PORT", free_port().to_string());
    Arc::new(move |k| vars.get(k).cloned())
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .output()
        .expect("git");
    assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn compare_and_take_between_two_real_worktrees() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("compare-x5-{}", std::process::id()));
    let lookup = isolate(&dir);
    let dir = PathBuf::from(std::fs::canonicalize(&dir).expect("real dir").to_string_lossy().trim_start_matches(r"\\?\"));
    assert!(!dir.join("app").exists());
    let main = dir.join("app");
    std::fs::create_dir_all(&main).expect("repo");
    git(&main, &["init", "-q", "-b", "main"]);
    std::fs::write(main.join("f.txt"), "base\n").expect("f");
    std::fs::write(main.join("g.txt"), "base g\n").expect("g");
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-q", "-m", "base"]);
    let other = dir.join("feature");
    git(&main, &["worktree", "add", "-q", "-b", "feature", &other.to_string_lossy()]);
    std::fs::write(other.join("f.txt"), "from feature\n").expect("f");
    std::fs::write(other.join("g.txt"), "g feature\n").expect("g");
    git(&other, &["commit", "-q", "-am", "feature"]);
    let read = |root: &Path, name: &str| std::fs::read_to_string(root.join(name)).expect("read");

    let slot = CoreSlot::new();
    let (ui, fx, _calls, _flags) = bridge(Arc::new(RecordingNotifier::default()), "Open".into());
    let (_commands, cmd_rx) = ChannelCommands::pair();
    let (tx, _rx) = async_channel::unbounded();
    Box::new(CoreSource::new(slot.clone(), ui, fx).with_lookup(lookup).with_options(BootOptions { desk: true, mcp: false }).with_commands(cmd_rx)).start(tx);
    let core = CoreChannels::new(slot.clone());
    let deadline = Instant::now() + Duration::from_secs(30);
    while core.call("ccm:log-refs", &[json!(main.to_string_lossy())]).is_err() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(40));
    }

    let repo = main.to_string_lossy().into_owned();
    let sides = wt::load_sides(&core, &repo).expect("sides");
    let side = |branch: &str| sides.iter().find(|s| s.branch == branch).cloned().unwrap_or_else(|| panic!("{branch}: {sides:?}"));
    let pair = Pair { from: side("feature"), into: side("main") };
    let cmp = core.call("ccm:wt-compare", &[json!({ "dir": pair.into.path, "branch": "feature" })]).expect("compare");
    assert_eq!((cmp["ok"].as_bool(), cmp["files"].as_i64()), (Some(true), Some(2)), "{cmp}");
    let list = wt::load_list(&core, &pair).expect("list");
    assert_eq!(list.files.iter().map(|f| (f.path.as_str(), f.status.as_str())).collect::<Vec<_>>(), [("f.txt", "M"), ("g.txt", "M")]);
    let patch = wt::load_patch(&core, &pair, "f.txt").expect("patch");
    assert!(patch.text.contains("-base") && patch.text.contains("+from feature"), "{}", patch.text);
    let ticket = |path: &str| Ticket { repo: repo.clone(), pair: pair.clone(), path: path.into(), shown: wt::load_patch(&core, &pair, path).expect("patch"), delete: false };
    let log = || std::fs::read_to_string(dir.join("data").join("e2e-confirms.log")).unwrap_or_default();

    assert_eq!(wt::take(&core, &ticket("f.txt")), Outcome::Cancelled);
    assert_eq!(read(&main, "f.txt"), "base\n");
    assert_eq!(log().lines().count(), 1, "{}", log());

    std::fs::write(dir.join("data").join("e2e-confirm-answer"), "ok").expect("answer");
    std::fs::write(main.join("g.txt"), "typing\n").expect("g");
    let refused = wt::take(&core, &ticket("g.txt"));
    assert!(matches!(&refused, Outcome::Failed(e) if e.code == "dirty"), "{refused:?}");
    assert_eq!(read(&main, "g.txt"), "typing\n");

    assert_eq!(wt::take(&core, &ticket("f.txt")), Outcome::Taken);
    assert_eq!(read(&main, "f.txt"), "from feature\n");
    assert_eq!(read(&other, "f.txt"), "from feature\n");
    assert_eq!(read(&main, "g.txt"), "typing\n");
    assert_eq!(log().lines().count(), 2, "{}", log());
    assert!(log().contains("f.txt") && log().contains("feature"), "{}", log());

    let flipped = Pair { from: side("main"), into: pair.from.clone() };
    let flipped_into = flipped.into.path.clone();
    let back = Ticket { repo: repo.clone(), shown: wt::load_patch(&core, &flipped, "f.txt").expect("patch"), pair: flipped, path: "f.txt".into(), delete: false };
    let (taken, undo) = wt::take_undoable(&core, &back);
    assert_eq!(taken, Outcome::Taken);
    assert_eq!(read(&other, "f.txt"), "base\n");
    let undo = undo.expect("undo token");
    assert_eq!(undo.dir, flipped_into);
    assert_eq!(wt::undo(&core, &undo), Outcome::Undone);
    assert_eq!(read(&other, "f.txt"), "from feature\n");
    assert!(matches!(wt::undo(&core, &undo), Outcome::UndoFailed(e) if e.code == "expired"));

    git(&other, &["update-index", "--skip-worktree", "g.txt"]);
    let g_pair = Pair { from: side("main"), into: pair.from.clone() };
    let g = Ticket { repo: repo.clone(), shown: wt::load_patch(&core, &g_pair, "g.txt").expect("patch"), pair: g_pair, path: "g.txt".into(), delete: false };
    let flagged = wt::take(&core, &g);
    assert!(matches!(&flagged, Outcome::Failed(e) if e.code == "skip-worktree"), "{flagged:?}");
    assert_eq!(read(&other, "g.txt"), "g feature\n");
    slot.shutdown();
    let _ = std::fs::remove_dir_all(&dir);
}
