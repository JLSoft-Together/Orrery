use super::tests_support::{node, Rig, Setup, SERIAL};
use super::Origin;
use core_adb::proto::tag;
use core_adb::{DisplayPowerMode, Req};
use serde_json::{json, Value};

fn op(r: &Rig, mut v: Value) -> Value {
    v["serial"] = json!(SERIAL);
    v["from"] = json!("pane-1");
    r.m.agent_op(&v)
}

fn act(r: &Rig, action: Value) -> Value {
    op(r, json!({"op": "act", "action": action}))
}

fn log(r: &Rig) -> Vec<String> {
    r.lines.lock().unwrap().clone()
}

fn taps(r: &Rig) -> Vec<(i32, i32)> {
    let all = r.adb.agent().map(|a| a.received()).unwrap_or_default();
    all.iter()
        .filter(|f| f.tag == tag::TAP)
        .map(|f| match Req::decode(f.tag, &f.body) {
            Ok(Req::Tap { x, y }) => (x, y),
            _ => (-1, -1),
        })
        .collect()
}

#[test]
fn input_goes_through_the_agent_and_logs_no_content() {
    let r = Rig::new(Setup::default());
    assert_eq!(act(&r, json!({"type": "text", "text": "tiếng Việt bí mật"})), json!({"ok": true, "via": "agent"}));
    assert_eq!(act(&r, json!({"type": "tap", "x": 4321, "y": 12}))["ok"], true);
    assert_eq!(act(&r, json!({"type": "key", "key": "back"}))["ok"], true);
    assert_eq!(op(&r, json!({"op": "clipboard_set", "text": "copied-secret"}))["ok"], true);
    assert_eq!(op(&r, json!({"op": "clipboard_get"})), json!({"ok": true, "text": "copied-secret", "truncated": false}));
    let l = log(&r);
    assert_eq!(l.len(), 5);
    assert_eq!(l[0], format!("device input pane=pane-1 serial={SERIAL} kind=text via=agent"));
    let all = l.join("\n");
    for leak in ["bí mật", "4321", "secret"] {
        assert!(!all.contains(leak), "{all}");
    }
    assert!(r.shell().is_empty());
}

#[test]
fn without_the_agent_input_uses_adb_and_never_types_wrong_text() {
    let r = Rig::new(Setup { agent: false, ..Default::default() });
    assert_eq!(act(&r, json!({"type": "tap", "x": 1, "y": 2}))["via"], "adb");
    assert_eq!(act(&r, json!({"type": "long_press", "x": 1, "y": 2}))["via"], "adb");
    assert_eq!(act(&r, json!({"type": "swipe", "x": 1, "y": 2, "x2": 3, "y2": 4, "ms": 250}))["via"], "adb");
    assert_eq!(act(&r, json!({"type": "key", "key": "66"}))["via"], "adb");
    assert_eq!(act(&r, json!({"type": "text", "text": "it's"}))["via"], "adb");
    let s = |t: &str| format!("-s {SERIAL} shell {t}");
    assert_eq!(r.shell(), [s("input tap 1 2"), s("input swipe 1 2 1 2 800"), s("input swipe 1 2 3 4 250"), s("input keyevent 66"), s(r"input text 'it'\''s'")]);
    assert_eq!(act(&r, json!({"type": "text", "text": "được"})), json!({"ok": false, "error": "text-needs-agent"}));
    assert_eq!(op(&r, json!({"op": "screen", "on": false})), json!({"ok": false, "error": "needs-agent"}));
    assert_eq!(op(&r, json!({"op": "clipboard_set", "text": "x"}))["error"], "needs-agent");
    assert_eq!(op(&r, json!({"op": "clipboard_get"}))["error"], "needs-agent");
    assert_eq!(r.shell().len(), 5);
    r.fail_shell();
    assert_eq!(act(&r, json!({"type": "tap", "x": 1, "y": 2}))["error"], "input-failed");
}

#[test]
fn an_input_lost_after_sending_is_not_sent_again() {
    let r = Rig::new(Setup::default());
    act(&r, json!({"type": "key", "key": "home"}));
    let fake = r.adb.agent().unwrap();
    fake.configure(|c| {
        c.hang.insert(tag::TAP);
    });
    let m = r.m.clone();
    let job = std::thread::spawn(move || m.act(Origin::Owner, SERIAL, &json!({"type": "tap", "x": 5, "y": 6})));
    for _ in 0..400 {
        if r.count(tag::TAP) == 1 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    fake.kill();
    assert_eq!(job.join().unwrap(), json!({"ok": false, "error": "not-confirmed"}));
    assert!(!r.shell().iter().any(|l| l.contains("input")), "{:?}", r.shell());
    assert_eq!(r.adb.starts(), 1);
}

#[test]
fn an_unsupported_input_may_use_adb() {
    let r = Rig::with(Setup::default(), |c| {
        c.unsupported.insert(tag::TAP);
        c.unsupported.insert(tag::DISPLAY_POWER);
    });
    assert_eq!(act(&r, json!({"type": "tap", "x": 5, "y": 6}))["via"], "adb");
    assert_eq!(op(&r, json!({"op": "screen", "on": false}))["error"], "unsupported");
    assert!(!r.shell().iter().any(|l| l.contains("keyevent")));
}

#[test]
fn node_taps_pick_the_button_and_avoid_children() {
    let r = Rig::with(Setup::default(), |c| {
        let mut off = node("0.3", "Send", "", true, (0, 1500, 1080, 1600));
        off.enabled = false;
        c.nodes = vec![node("0", "", "", false, (0, 0, 1080, 2340)), node("0.0", "Send", "", false, (0, 10, 100, 20)), node("0.1", "Send", "com.a:id/send", true, (0, 400, 1000, 800)), node("0.1.0", "x", "", true, (400, 500, 600, 700)), off, node("0.4", "Low", "", true, (0, 3000, 100, 3100))];
    });
    let v = act(&r, json!({"type": "tap_node", "node": {"text": "Send"}}));
    assert_eq!(v, json!({"ok": true, "via": "agent", "x": 250, "y": 600}));
    assert_eq!(taps(&r), [(250, 600)]);
    assert_eq!(act(&r, json!({"type": "tap_node", "node": {"id": "send"}, "long": true}))["ok"], true);
    assert_eq!(r.count(tag::SWIPE), 1);
    assert_eq!(act(&r, json!({"type": "tap_node", "node": {"text": "Nope"}}))["error"], "node-missing");
    assert_eq!(act(&r, json!({"type": "tap_node", "node": {"path": "0.3"}}))["error"], "node-hidden");
    assert_eq!(act(&r, json!({"type": "tap_node", "node": {"text": "Low"}}))["error"], "node-hidden");
    assert_eq!(act(&r, json!({"type": "tap_node", "node": {}}))["error"], "invalid");
    assert_eq!(taps(&r).len(), 1);
}

#[test]
fn turning_the_setting_off_blocks_agents_but_not_the_screen_views_or_the_owner() {
    let r = Rig::new(Setup::default());
    assert_eq!(r.m.snapshot()["agentInput"], true);
    r.m.set_agent_input(false);
    assert_eq!(r.m.snapshot()["agentInput"], false);
    let refused = [
        json!({"op": "act", "action": {"type": "tap", "x": 1, "y": 1}}),
        json!({"op": "act", "action": {"type": "tap_node", "node": {"text": "OK"}}}),
        json!({"op": "clipboard_set", "text": "x"}),
        json!({"op": "clipboard_get"}),
        json!({"op": "screen", "on": false}),
        json!({"op": "batch", "steps": [{"type": "wait", "ms": 0}, {"type": "tap", "x": 1, "y": 1}]}),
    ];
    for v in refused {
        assert_eq!(op(&r, v.clone())["error"], "input-off", "{v}");
    }
    assert_eq!(r.adb.starts(), 0);
    assert!(r.shell().is_empty());
    assert_eq!(op(&r, json!({"op": "tree"}))["ok"], true);
    assert_eq!(r.m.clip_read(Origin::Owner, SERIAL)["ok"], true);
    assert_eq!(op(&r, json!({"op": "batch", "steps": [{"type": "wait", "ms": 0}]}))["ok"], true);
    assert_eq!(r.m.act(Origin::Owner, SERIAL, &json!({"type": "tap", "x": 1, "y": 1}))["ok"], true);
    let kept = crate::devices::history::History::load(r.dir.join(crate::devices::history::DEVICES_FILE));
    assert!(!kept.agent_input());
}

#[test]
fn tree_is_capped_and_hides_passwords() {
    let r = Rig::with(Setup::default(), |c| {
        let mut pw = node("0.0", "hunter2", "com.a:id/pw", true, (0, 0, 10, 10));
        pw.password = true;
        c.nodes = vec![node("0", "", "", false, (0, 0, 1080, 2340)), pw];
        c.nodes.extend((1..900).map(|i| node(&format!("0.{i}"), &"w".repeat(400), "", i % 2 == 0, (0, i, 100, i + 50))));
    });
    let v = op(&r, json!({"op": "tree", "maxNodes": 500}));
    assert!(v.to_string().len() < 45_000, "{}", v.to_string().len());
    assert_eq!((&v["truncated"], &v["total"]), (&json!(true), &json!(900)));
    assert_eq!(v["nodes"][0]["password"], true);
    assert!(!v.to_string().contains("hunter2"));
    assert_eq!(act(&r, json!({"type": "tap_node", "node": {"text": "hunter2"}}))["error"], "node-missing");
    assert_eq!(op(&r, json!({"op": "tree", "maxNodes": 3}))["nodes"].as_array().unwrap().len(), 3);
    assert_eq!(op(&r, json!({"op": "tree", "maxNodes": 501}))["error"], "invalid");
}

#[test]
fn batch_stops_at_the_first_failure() {
    let r = Rig::new(Setup::default());
    let v = op(&r, json!({"op": "batch", "tree": true, "steps": [{"type": "tap", "x": 1, "y": 1}, {"type": "wait", "ms": 1}, {"type": "tap_node", "node": {"text": "OK"}}]}));
    assert_eq!((&v["ok"], &v["done"], &v["tree"]["ok"]), (&json!(true), &json!(3), &json!(true)));
    let v = op(&r, json!({"op": "batch", "steps": [{"type": "tap", "x": 2, "y": 2}, {"type": "tap_node", "node": {"text": "Gone"}}, {"type": "tap", "x": 3, "y": 3}]}));
    assert_eq!(v, json!({"ok": false, "error": "node-missing", "done": 1, "steps": 3, "failed": "tap_node"}));
    assert!(!taps(&r).contains(&(3, 3)));
    let before = taps(&r).len();
    assert_eq!(op(&r, json!({"op": "batch", "steps": [{"type": "tap", "x": 1, "y": 1}, {"type": "shell", "cmd": "id"}]}))["error"], "invalid");
    assert_eq!(taps(&r).len(), before);
}

#[test]
fn screen_power_and_bad_serials() {
    let r = Rig::new(Setup::default());
    assert_eq!(op(&r, json!({"op": "screen", "on": false}))["via"], "agent");
    assert_eq!(r.adb.agent().unwrap().display_power(), Some(DisplayPowerMode::Off));
    for serial in ["-s", "a b", "x;reboot", ""] {
        assert_eq!(r.m.agent_op(&json!({"op": "tree", "serial": serial}))["error"], "invalid");
    }
    assert_eq!(r.m.agent_op(&json!({"op": "tree", "serial": "other"}))["error"], "not-connected");
}
