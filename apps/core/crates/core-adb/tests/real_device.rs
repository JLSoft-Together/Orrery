use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};

use core_adb::ui::{screen_of, tap_point};
use core_adb::{AgentPool, CAP_CLIPBOARD, CAP_FRAME, CAP_INPUT, CAP_UI, DeviceAgent, DisplayPowerMode, FrameFormat, UiNode};

const HOME: i32 = 3;
const TYPED: &str = "xin chào Việt Nam";
const OURS: &str = "dev.orrery.agent.Main";
const JIN: &str = "vn.jinvu.agent.Main";

fn serial() -> String {
    std::env::var("ORRERY_TEST_SERIAL").expect("ORRERY_TEST_SERIAL")
}

fn sh(cmd: &str) -> String {
    let out = Command::new("adb").args(["-s", &serial(), "shell", cmd]).output().expect("adb");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn agents(class: &str) -> usize {
    sh("ps -A -o ARGS").lines().filter(|l| l.starts_with("app_process") && l.contains(class)).count()
}

fn panel() -> String {
    sh("dumpsys SurfaceFlinger | grep -iE 'powerMode' | head -2").trim().to_string()
}

fn timed<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let t = Instant::now();
    let r = f();
    println!("{name}: {:.1} ms", t.elapsed().as_secs_f64() * 1000.0);
    r
}

fn tree(a: &DeviceAgent) -> (String, Vec<UiNode>) {
    let t = a.ui_tree(0, 3000).expect("ui_tree");
    let nodes = t.nodes().expect("nodes");
    (t.package, nodes)
}

fn find_edit(nodes: &[UiNode]) -> Option<&UiNode> {
    nodes.iter().find(|n| n.class.ends_with("EditText"))
}

fn find_search(nodes: &[UiNode]) -> Option<&UiNode> {
    nodes.iter().find(|n| n.resource_id.to_lowercase().contains("search") && n.bounds.2 > n.bounds.0)
}

struct Cleanup(DeviceAgent);

impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = self.0.display_power(DisplayPowerMode::On);
        sh("am force-stop com.android.settings; input keyevent 3");
        sh("pkill -f '^app_process / dev\\.orrery\\.agent\\.Main'");
        sh("rm -f /data/local/tmp/orrery-agent.dex /data/local/tmp/orrery-agent.token /data/local/tmp/orrery-agent.log /data/local/tmp/orrery-agent.log.1");
    }
}

#[test]
#[ignore]
fn agent_works_on_a_real_device() {
    let theirs = agents(JIN);
    let a = AgentPool::default().agent(&serial());
    let _cleanup = Cleanup(a.clone());

    timed("ensure (deploy)", || a.ensure()).expect("ensure");
    let token = sh("cat /data/local/tmp/orrery-agent.token").trim().to_string();
    assert_eq!(token.len(), 32);
    assert!(!sh("ps -A -o ARGS").contains(&token), "the token is visible in ps");
    let h = timed("hello", || a.hello()).expect("hello");
    println!("sdk {} screen {}x{} caps {:#x} rot {}", h.sdk, h.screen_w, h.screen_h, h.caps, h.rotation);
    assert!(h.has(CAP_INPUT | CAP_CLIPBOARD | CAP_UI | CAP_FRAME));

    let second = AgentPool::default().agent(&serial());
    timed("ensure (reuse)", || second.ensure()).expect("reuse");
    assert_eq!(agents(OURS), 1);

    let f = timed("frame png full (first)", || a.frame(0, FrameFormat::Png, 100)).expect("frame");
    assert_eq!((f.w, f.h), (h.screen_w, h.screen_h));
    assert!(f.data.starts_with(b"\x89PNG"));
    let f = timed("frame png full (warm)", || a.frame(0, FrameFormat::Png, 100)).expect("frame");
    assert_eq!((f.w, f.h), (h.screen_w, h.screen_h));
    let j = timed("frame jpeg 1024", || a.frame(1024, FrameFormat::Jpeg, 80)).expect("jpeg");
    assert!(j.w.max(j.h) <= 1024 && j.data.starts_with(b"\xff\xd8"));

    sh("am start -W -a android.settings.SETTINGS");
    let idle = a.ui_wait_idle(Duration::from_millis(300), Duration::from_secs(5)).expect("wait idle");
    let (pkg, nodes) = timed("ui_tree", || tree(&a));
    println!("idle {idle} package {pkg} nodes {}", nodes.len());
    assert_eq!(pkg, "com.android.settings");

    if find_edit(&nodes).is_none() {
        let n = find_search(&nodes).expect("search node");
        let (x, y) = tap_point(&nodes, n, screen_of(&nodes)).expect("tap point");
        timed("tap", || a.tap(x, y)).expect("tap");
        sleep(Duration::from_millis(1200));
    }
    let (_, nodes) = tree(&a);
    let edit = find_edit(&nodes).expect("edit field after tap");
    let (x, y) = tap_point(&nodes, edit, screen_of(&nodes)).expect("edit point");
    a.tap(x, y).expect("focus");
    sleep(Duration::from_millis(500));

    let before = a.clipboard().expect("clipboard get");
    let via = timed("text (vi)", || a.text(TYPED)).expect("text");
    sleep(Duration::from_millis(700));
    let (_, nodes) = tree(&a);
    let typed = find_edit(&nodes).map(|n| n.text.clone()).unwrap_or_default();
    let after = a.clipboard().expect("clipboard get");
    println!("typed via {via:?}, matches {}, clipboard kept {}", typed == TYPED, before == after);

    a.set_clipboard("orrery-kiểm-tra", false).expect("set");
    let got = a.clipboard().expect("get");
    a.set_clipboard(before.as_deref().unwrap_or(""), false).expect("restore");
    assert_eq!(got.as_deref(), Some("orrery-kiểm-tra"));
    assert!(typed == TYPED);
    assert!(before == after);

    a.key(HOME).expect("home");
    sleep(Duration::from_millis(600));

    let on = panel();
    timed("display off", || a.display_power(DisplayPowerMode::Off)).expect("off");
    sleep(Duration::from_millis(1200));
    let off = panel();
    let wake = sh("dumpsys power | grep -m1 mWakefulness=");
    timed("display on", || a.display_power(DisplayPowerMode::On)).expect("on");
    sleep(Duration::from_millis(800));
    let back = panel();
    println!("panel on [{on}] off [{off}] back [{back}] {}", wake.trim());
    assert_ne!(on, off);
    assert_eq!(on, back);
    assert!(wake.contains("Awake"));

    a.ui_release().expect("ui_release");
    let dump = sh("uiautomator dump /data/local/tmp/orrery-ui.xml; rm -f /data/local/tmp/orrery-ui.xml");
    println!("uiautomator after release: {}", dump.trim());
    assert!(dump.contains("dumped to"));

    println!("jin-tools agent before {theirs} after {}", agents(JIN));
    assert_eq!(agents(JIN), theirs);
}

#[test]
#[ignore]
fn full_frame_cost_against_screencap() {
    let a = AgentPool::default().agent(&serial());
    let _cleanup = Cleanup(a.clone());
    a.ensure().expect("ensure");
    for round in 0..3 {
        println!("round {round}");
        let old = timed("adb screencap -p", || {
            Command::new("adb").args(["-s", &serial(), "exec-out", "screencap", "-p"]).output().expect("adb").stdout
        });
        let png = timed("agent png", || a.frame(0, FrameFormat::Png, 100)).expect("png");
        let raw = timed("agent rgba", || a.frame(0, FrameFormat::Rgba, 100)).expect("rgba");
        let jpg = timed("agent jpeg 90", || a.frame(0, FrameFormat::Jpeg, 90)).expect("jpeg");
        println!("bytes {} {} {} {}", old.len(), png.data.len(), raw.data.len(), jpg.data.len());
        assert_eq!((jpg.w, jpg.h), (png.w, png.h));
    }
}
