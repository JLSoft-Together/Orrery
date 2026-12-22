use super::tests::{image, is_agent_shot, with_frame};
use super::tests_support::{png, Rig, Setup, FAST, SERIAL};
use super::Origin;
use crate::devices::history::{History, DEVICES_FILE};
use core_adb::proto::tag;
use core_adb::DisplayPowerMode;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

fn op(r: &Rig, mut v: Value) -> Value {
    v["serial"] = json!(SERIAL);
    v["from"] = json!("pane-1");
    r.m.agent_op(&v)
}

fn dark(r: &Rig) -> Value {
    r.m.snapshot()["devices"][0]["screenOff"].clone()
}

fn dumps(r: &Rig) -> usize {
    r.shell().iter().filter(|l| l.contains("uiautomator dump")).count()
}

#[test]
fn a_slow_agent_shot_sends_the_next_ones_to_screencap() {
    let timing = super::Timing { rest: Duration::from_secs(3), rest_max: Duration::from_secs(3), ..FAST };
    let r = Rig::with(Setup { timing, ..Default::default() }, |c| {
        with_frame(1080, 2340)(c);
        c.delays.insert(tag::FRAME, Duration::from_millis(620));
    });
    r.m.ui_dump(SERIAL);
    r.m.screencap(SERIAL, None);
    assert_eq!(r.count(tag::FRAME), 1);
    assert_eq!(image(&r.m.screencap(SERIAL, None)), png(1080, 2340, 7));
    assert_eq!(r.count(tag::FRAME), 1);
    std::thread::sleep(Duration::from_millis(3_000));
    r.adb.agent().unwrap().configure(|c| c.delays.clear());
    assert!(is_agent_shot(&r.m.screencap(SERIAL, None)));
}

#[test]
fn failed_screenshots_do_not_stop_input_or_the_tree() {
    let r = Rig::with(Setup::default(), |c| {
        with_frame(1080, 2340)(c);
        c.hang.insert(tag::FRAME);
    });
    let at = Instant::now();
    assert_eq!(image(&r.m.screencap(SERIAL, None)), png(1080, 2340, 7));
    assert!(at.elapsed() < Duration::from_millis(2_000), "{:?}", at.elapsed());
    r.m.screencap(SERIAL, None);
    assert_eq!(r.count(tag::FRAME), 1);
    assert_eq!(op(&r, json!({"op": "act", "action": {"type": "tap", "x": 1, "y": 1}}))["via"], "agent");
    assert_eq!(op(&r, json!({"op": "tree"}))["via"], "agent");
}

#[test]
fn wifi_devices_never_ask_for_raw_frames() {
    let r = Rig::with(Setup { serial: "192.168.1.5:5555", ..Default::default() }, with_frame(1080, 2340));
    assert_eq!(image(&r.m.screencap("192.168.1.5:5555", None)), png(1080, 2340, 7));
    assert_eq!((r.adb.starts(), r.count(tag::FRAME)), (0, 0));
}

#[test]
fn recording_frames_are_not_logged() {
    let r = Rig::with(Setup::default(), with_frame(1080, 2340));
    r.m.ready_check(SERIAL);
    assert!(is_agent_shot(&r.m.capture(SERIAL)));
    assert!(r.lines.lock().unwrap().is_empty());
}

#[test]
fn no_dump_runs_when_the_release_is_not_confirmed() {
    let r = Rig::new(Setup::default());
    r.m.ui_dump(SERIAL);
    r.adb.agent().unwrap().configure(|c| {
        c.hang.insert(tag::UI_TREE);
        c.hang.insert(tag::UI_RELEASE);
    });
    assert_eq!(r.m.ui_dump(SERIAL)["error"], "timeout");
    assert_eq!(op(&r, json!({"op": "tree"}))["error"], "timeout");
    assert_eq!(dumps(&r), 0);
}

#[test]
fn the_agent_tree_waits_for_a_running_dump() {
    let r = Rig::new(Setup::default());
    r.m.ui_dump(SERIAL);
    let fake = r.adb.agent().unwrap();
    fake.configure(|c| {
        c.unsupported.insert(tag::UI_TREE);
    });
    let m = r.m.clone();
    let job = std::thread::spawn(move || m.ui_dump(SERIAL));
    for _ in 0..600 {
        if dumps(&r) == 1 {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    fake.configure(|c| c.unsupported.clear());
    let trees = r.count(tag::UI_TREE);
    let m = r.m.clone();
    let second = std::thread::spawn(move || m.ui_dump(SERIAL));
    std::thread::sleep(Duration::from_millis(60));
    assert_eq!(r.count(tag::UI_TREE), trees);
    assert_eq!(job.join().unwrap()["nodes"][1]["text"], "Legacy");
    assert_eq!(second.join().unwrap()["nodes"][1]["text"], "OK");
}

#[test]
fn the_screen_can_always_be_turned_back_on() {
    let r = Rig::new(Setup::default());
    assert_eq!(dark(&r), Value::Null);
    assert_eq!(op(&r, json!({"op": "screen", "on": false}))["ok"], true);
    assert_eq!(dark(&r), true);
    r.m.set_agent_input(false);
    assert_eq!(op(&r, json!({"op": "screen", "on": false}))["error"], "input-off");
    assert_eq!(op(&r, json!({"op": "screen", "on": true}))["ok"], true);
    assert_eq!(r.adb.agent().unwrap().display_power(), Some(DisplayPowerMode::On));
    assert_eq!(dark(&r), Value::Null);
}

#[test]
fn turning_the_screen_on_does_not_wait_for_a_resting_agent() {
    let long = super::Timing { rest: Duration::from_secs(60), rest_max: Duration::from_secs(60), ..FAST };
    let r = Rig::new(Setup { timing: long, ..Default::default() });
    assert_eq!(r.m.screen(Origin::Owner, SERIAL, false)["ok"], true);
    r.adb.unplug();
    for _ in 0..3 {
        r.m.act(Origin::Owner, SERIAL, &json!({"type": "tap", "x": 1, "y": 1}));
    }
    r.adb.replug();
    assert_eq!(r.m.act(Origin::Owner, SERIAL, &json!({"type": "tap", "x": 1, "y": 1}))["via"], "adb");
    assert_eq!(dark(&r), true);
    assert_eq!(r.m.screen(Origin::Owner, SERIAL, true)["ok"], true);
    assert_eq!(dark(&r), Value::Null);
}

#[test]
fn closing_the_app_turns_the_screen_back_on_quickly() {
    let r = Rig::new(Setup::default());
    r.m.stop();
    assert_eq!(r.adb.starts(), 0);
    r.m.screen(Origin::Owner, SERIAL, false);
    r.m.stop();
    assert_eq!(r.adb.agent().unwrap().display_power(), Some(DisplayPowerMode::On));
    r.m.screen(Origin::Owner, SERIAL, false);
    r.adb.agent().unwrap().configure(|c| {
        c.hang.insert(tag::DISPLAY_POWER);
    });
    let at = Instant::now();
    r.m.stop();
    assert!(at.elapsed() < Duration::from_millis(1_400), "{:?}", at.elapsed());
}

#[test]
fn a_second_app_cannot_turn_agent_input_back_on() {
    let r = Rig::new(Setup::default());
    let file = r.dir.join(DEVICES_FILE);
    r.m.snapshot();
    let mut other = History::load(file.clone());
    other.set_agent_input(false);
    assert_eq!(op(&r, json!({"op": "act", "action": {"type": "tap", "x": 1, "y": 1}}))["error"], "input-off");
    let mut late = History::load(r.dir.join("none.json"));
    late.set_auto_connect(false);
    r.m.set_alias(SERIAL, Some("Desk phone"));
    assert!(!History::load(file.clone()).agent_input());
    other.set_agent_input(true);
    assert!(r.m.agent_input());
    other.set_agent_input(false);
    assert!(!r.m.agent_input());
    std::fs::write(&file, "{broken").unwrap();
    assert!(!r.m.agent_input());
    assert!(!History::load(file.clone()).agent_input());
    std::fs::write(&file, r#"{"version":1,"devices":{}}"#).unwrap();
    assert!(!r.m.agent_input());
    std::fs::remove_file(&file).unwrap();
    assert!(!r.m.agent_input());
}
