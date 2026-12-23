use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use core_prefs::{now_ms, PrefOp, Prefs};

const CHILD_DIR: &str = "CORE_PREFS_KILL_DIR";

#[test]
#[ignore]
fn child_writer() {
    let Ok(dir) = std::env::var(CHILD_DIR) else { return };
    let p = Prefs::open(&PathBuf::from(dir)).unwrap();
    let big = "w".repeat(256 * 1024);
    let mut i = 0u64;
    loop {
        p.apply(&[PrefOp::Set { key: "ccm.counter".into(), value: i.to_string() }, PrefOp::Set { key: format!("ccm.k{}", i % 7), value: format!("{i}{big}") }]).unwrap();
        p.flush().unwrap();
        i += 1;
    }
}

#[test]
fn kill_9_during_writes_never_leaves_a_broken_file() {
    let exe = std::env::current_exe().unwrap();
    let mut most = 0u64;
    for ms in [50u64, 150, 240, 1500] {
        let dir = std::env::temp_dir().join(format!("core-prefs-kill-{ms}-{}-{}", std::process::id(), now_ms()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut child = Command::new(&exe)
            .args(["child_writer", "--exact", "--ignored", "--nocapture", "--test-threads=1"])
            .env(CHILD_DIR, &dir)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let start = Instant::now();
        while !dir.join(core_prefs::FILE).exists() && start.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(5));
        }
        std::thread::sleep(Duration::from_millis(ms));
        child.kill().unwrap();
        child.wait().unwrap();
        let p = Prefs::open(&dir).unwrap();
        assert!(!p.read_only(), "{ms} ms");
        let counter: u64 = p.get("ccm.counter").expect("counter kept").parse().unwrap();
        most = most.max(counter);
        assert_eq!(p.rev(), counter + 1, "{ms} ms");
        assert_eq!(p.key_rev("ccm.counter"), p.rev(), "{ms} ms");
        let _ = std::fs::remove_dir_all(dir);
    }
    assert!(most > 0);
}
