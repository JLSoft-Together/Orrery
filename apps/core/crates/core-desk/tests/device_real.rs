#![cfg(unix)]

use base64::Engine;
use core_desk::run::settings::SettingsStore;
use core_desk::{Ctx, Desk, DeskEnv, NoHost};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};

const TYPED: &str = "xin chào Việt Nam";
const CLIP: &str = "orrery-kiểm-tra";
const SETTINGS: &str = "com.android.settings";
const OURS: &str = "dev.orrery.agent.Main";

fn serial() -> String {
    std::env::var("ORRERY_TEST_SERIAL").expect("ORRERY_TEST_SERIAL")
}

fn adb(args: &[&str]) -> Vec<u8> {
    Command::new("adb").args(["-s", &serial()]).args(args).output().expect("adb").stdout
}

fn sh(cmd: &str) -> String {
    String::from_utf8_lossy(&adb(&["shell", cmd])).into_owned()
}

fn panel() -> String {
    sh("dumpsys SurfaceFlinger | grep -iE 'powerMode' | head -2").trim().to_string()
}

fn agents() -> usize {
    sh("ps -A -o ARGS").lines().filter(|l| l.starts_with("app_process") && l.contains(OURS)).count()
}

fn size_of(png: &[u8]) -> (u64, u64) {
    assert!(png.starts_with(b"\x89PNG") && png.len() > 24);
    let n = |i: usize| u64::from(u32::from_be_bytes([png[i], png[i + 1], png[i + 2], png[i + 3]]));
    (n(16), n(20))
}

struct Rig {
    desk: Desk,
    dir: PathBuf,
    clip: Option<String>,
}

impl Rig {
    fn new() -> Rig {
        let dir = std::env::temp_dir().join(format!("orrery-device-real-{}", core_desk::util::uuid()));
        std::fs::create_dir_all(&dir).unwrap();
        let env = DeskEnv { data_dir: dir.clone(), adb_server: DeskEnv::from_env().adb_server, ..Default::default() };
        let mut desk = Desk::new();
        core_desk::devices::ipc::register(&mut desk, &env, SettingsStore::load(&dir, false));
        Rig { desk, dir, clip: None }
    }

    fn quiet(&self, channel: &str, args: Value) -> Value {
        self.desk.caller().call(&Ctx::new(&NoHost, 1), channel, args).unwrap_or(Value::Null)
    }

    fn call(&self, channel: &str, args: Value) -> Value {
        let t = Instant::now();
        let r = self.quiet(channel, args);
        println!("{channel}: {:.0} ms ok={} via={} error={}", t.elapsed().as_secs_f64() * 1000.0, r["ok"], r["via"], r["error"]);
        r
    }

    fn sent(&self, channel: &str, args: Value) {
        let r = self.call(channel, args);
        assert_eq!((&r["ok"], &r["via"]), (&json!(true), &json!("agent")), "{channel} {}", r["error"]);
    }

    fn shots(&self, label: &str, n: usize) -> Vec<Duration> {
        println!("screencap, {label}");
        (0..n)
            .map(|_| {
                let t = Instant::now();
                let shot = self.call("ccm:dev-screencap", json!([serial()]));
                assert_eq!(shot["ok"], true, "{label}: {}", shot["error"]);
                t.elapsed()
            })
            .collect()
    }

    fn nodes(&self) -> Vec<Value> {
        let r = self.call("ccm:dev-uidump", json!([serial()]));
        assert_eq!(r["ok"], true, "{}", r["error"]);
        r["nodes"].as_array().cloned().unwrap()
    }

    fn settings_nodes(&self) -> Vec<Value> {
        let all = self.nodes();
        assert!(all.iter().any(|n| n["pkg"] == SETTINGS), "Settings is not on screen; unlock the device first");
        all.into_iter().filter(|n| n["pkg"].as_str().is_some_and(|p| p.starts_with(SETTINGS))).collect()
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.quiet("ccm:dev-screen", json!([serial(), true]));
        if let Some(old) = &self.clip {
            self.quiet("ccm:dev-clipboard-set", json!([serial(), old, false]));
        }
        self.desk.close();
        sh("am force-stop com.android.settings; input keyevent 3");
        sh("pkill -f '^app_process / dev\\.orrery\\.agent\\.Main'");
        sh("rm -f /data/local/tmp/orrery-agent.dex /data/local/tmp/orrery-agent.token /data/local/tmp/orrery-agent.log /data/local/tmp/orrery-agent.log.1 /sdcard/orrery-ui.xml");
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn edit(nodes: &[Value]) -> Option<&Value> {
    nodes.iter().find(|n| n["cls"].as_str().is_some_and(|c| c.ends_with("EditText")))
}

fn search(nodes: &[Value]) -> Option<&Value> {
    nodes.iter().find(|n| n["resId"].as_str().is_some_and(|i| i.to_lowercase().contains("search")))
}

#[test]
#[ignore]
fn device_channels_work_on_a_real_device() {
    let mut r = Rig::new();
    let id = serial();
    let snap = r.quiet("ccm:dev-snapshot", json!([]));
    assert_eq!(snap["agentInput"], true);
    assert!(snap["devices"].as_array().unwrap().iter().any(|d| d["id"] == id.as_str() && d["state"] == "ready"));

    sh("am start -W -a android.settings.SETTINGS");
    sleep(Duration::from_millis(800));

    let old = Instant::now();
    let legacy = adb(&["exec-out", "screencap", "-p"]);
    println!("adb screencap -p: {:.0} ms, {} bytes", old.elapsed().as_secs_f64() * 1000.0, legacy.len());
    for round in ["first", "warm", "warm"] {
        println!("screencap {round}");
        let shot = r.call("ccm:dev-screencap", json!([id]));
        assert_eq!(shot["ok"], true, "{}", shot["error"]);
        let png = base64::engine::general_purpose::STANDARD.decode(shot["png"].as_str().unwrap().strip_prefix("data:image/png;base64,").unwrap()).unwrap();
        assert_eq!(size_of(&png), size_of(&legacy));
        assert_eq!((shot["width"].as_u64(), shot["height"].as_u64()), (Some(size_of(&png).0), Some(size_of(&png).1)));
    }
    assert_eq!(agents(), 1);
    let token = sh("cat /data/local/tmp/orrery-agent.token").trim().to_string();
    assert_eq!(token.len(), 32);
    assert!(!sh("ps -A -o ARGS").contains(&token), "the token is visible in ps");
    assert_eq!(sh("stat -c %a /data/local/tmp/orrery-agent.token").trim(), "600");

    let nodes = r.settings_nodes();
    if edit(&nodes).is_none() {
        let target = search(&nodes).expect("search node");
        r.sent("ccm:dev-tap-node", json!([id, {"id": target["resId"]}, false]));
        sleep(Duration::from_millis(1200));
    }
    let nodes = r.settings_nodes();
    edit(&nodes).expect("edit field after the tap");
    r.sent("ccm:dev-tap-node", json!([id, {"cls": "EditText"}, false]));
    sleep(Duration::from_millis(500));

    let before = r.call("ccm:dev-clipboard-get", json!([id]));
    assert_eq!(before["ok"], true);
    r.clip = Some(before["text"].as_str().unwrap_or_default().to_owned());
    r.sent("ccm:dev-input", json!([id, {"type": "text", "text": TYPED}]));
    sleep(Duration::from_millis(700));
    let nodes = r.settings_nodes();
    assert!(edit(&nodes).is_some_and(|n| n["text"] == TYPED), "typed text differs");
    let after = r.call("ccm:dev-clipboard-get", json!([id]));
    assert!(before["text"] == after["text"], "typing changed the clipboard");

    r.sent("ccm:dev-clipboard-set", json!([id, CLIP, false]));
    assert!(r.call("ccm:dev-clipboard-get", json!([id]))["text"] == CLIP, "clipboard differs");
    r.sent("ccm:dev-clipboard-set", json!([id, r.clip.clone().unwrap_or_default(), false]));

    let on = panel();
    r.sent("ccm:dev-screen", json!([id, false]));
    sleep(Duration::from_millis(1200));
    let off = panel();
    let marked = r.quiet("ccm:dev-snapshot", json!([]));
    assert!(marked["devices"].as_array().unwrap().iter().any(|d| d["id"] == id.as_str() && d["screenOff"] == true));
    r.shots("panel off", 3);
    r.sent("ccm:dev-screen", json!([id, true]));
    sleep(Duration::from_millis(800));
    let back = panel();
    println!("panel on [{on}] off [{off}] back [{back}]");
    assert_ne!(on, off);
    assert_eq!(on, back);

    assert_eq!(r.call("ccm:dev-agent-input", json!([false]))["ok"], true);
    for op in [json!({"op": "act", "action": {"type": "key", "key": "home"}}), json!({"op": "screen", "on": false}), json!({"op": "clipboard_get"}), json!({"op": "clipboard_set", "text": CLIP}), json!({"op": "batch", "steps": [{"type": "key", "key": "home"}]})] {
        let mut op = op;
        op["serial"] = json!(id);
        op["from"] = json!("real-test");
        assert_eq!(r.call("desk:dev-agent", json!([op]))["error"], "input-off");
    }
    assert_eq!(r.call("desk:dev-agent", json!([{"op": "tree", "serial": id, "from": "real-test"}]))["ok"], true);
    assert_eq!(r.call("desk:dev-agent", json!([{"op": "screen", "on": true, "serial": id, "from": "real-test"}]))["ok"], true);
    r.settings_nodes();
    assert_eq!(r.call("ccm:dev-agent-input", json!([true]))["ok"], true);
    let tap_home = r.call("desk:dev-agent", json!([{"op": "act", "serial": id, "from": "real-test", "action": {"type": "key", "key": "home"}}]));
    assert_eq!(tap_home["ok"], true, "{}", tap_home["error"]);

    r.call("ccm:dev-ui-read", json!([id, null]));
    let dump = sh("uiautomator dump /sdcard/orrery-ui.xml; rm -f /sdcard/orrery-ui.xml");
    assert!(dump.contains("dumped to"), "{dump}");

    sh("input keyevent 223");
    sleep(Duration::from_millis(1500));
    let took = r.shots("device asleep", 4);
    sh("input keyevent 224");
    assert!(took[1..].iter().all(|t| *t < Duration::from_millis(2_000)), "{took:?}");
}
