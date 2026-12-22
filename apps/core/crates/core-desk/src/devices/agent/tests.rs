use super::input::shell_text;
use super::tests_support::{node, png, Rig, Setup, SERIAL};
use crate::devices::uidump::parse_ui_dump;
use base64::Engine;
use core_adb::proto::tag;
use core_adb::CAP_FRAME;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

pub fn image(v: &Value) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD.decode(v["png"].as_str().unwrap().strip_prefix("data:image/png;base64,").unwrap()).unwrap()
}

pub fn with_frame(w: i32, h: i32) -> impl Fn(&mut core_adb::fake::FakeAgentConfig) + Send + Sync {
    move |c| {
        c.caps |= CAP_FRAME;
        c.frame = Some((w, h, pixels(w, h)));
    }
}

fn pixels(w: i32, h: i32) -> Vec<u8> {
    (0..w * h).flat_map(|i| [(i % 251) as u8, (i / w % 241) as u8, 9, 255]).collect()
}

fn decoded(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut r = ::png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
    let mut out = vec![0; r.output_buffer_size().unwrap()];
    let i = r.next_frame(&mut out).unwrap();
    assert_eq!((i.color_type, i.bit_depth), (::png::ColorType::Rgb, ::png::BitDepth::Eight));
    (i.width, i.height, out)
}

pub fn is_agent_shot(v: &Value) -> bool {
    let want: Vec<u8> = pixels(1080, 2340).chunks(4).flat_map(|p| p[..3].to_vec()).collect();
    let bytes = image(v);
    bytes != png(1080, 2340, 7) && decoded(&bytes) == (1080, 2340, want)
}

#[test]
fn nothing_is_deployed_before_a_command() {
    let r = Rig::new(Setup::default());
    r.m.snapshot();
    r.m.ready_check(SERIAL);
    assert_eq!((r.adb.pushes(), r.adb.starts()), (0, 0));
}

#[test]
fn screenshot_comes_from_the_agent_at_native_size() {
    let r = Rig::with(Setup::default(), with_frame(1080, 2340));
    let v = r.m.screencap(SERIAL, None);
    assert_eq!((&v["ok"], &v["width"], &v["height"]), (&json!(true), &json!(1080), &json!(2340)));
    assert!(is_agent_shot(&v));
    assert!(r.shell().is_empty(), "{:?}", r.shell());
    let l = r.lines.lock().unwrap().join("\n");
    assert!(l.starts_with("device screenshot serial=R58M12345 via=agent frame=") && l.contains(" png="), "{l}");
}

#[test]
fn a_scaled_or_broken_frame_uses_screencap() {
    for f in [(540, 1170), (1080, 2338)] {
        let r = Rig::with(Setup::default(), with_frame(f.0, f.1));
        let v = r.m.screencap(SERIAL, None);
        assert_eq!(image(&v), png(1080, 2340, 7));
        assert_eq!((&v["width"], &v["height"]), (&json!(1080), &json!(2340)));
    }
    let r = Rig::with(Setup::default(), |c| {
        c.caps |= CAP_FRAME;
        c.frame = Some((1080, 2340, vec![0; 1080 * 2340 * 4 - 4]));
    });
    assert_eq!(image(&r.m.screencap(SERIAL, None)), png(1080, 2340, 7));
    let r = Rig::with(Setup::default(), |c| {
        c.caps |= CAP_FRAME;
        c.screen = (4000, 2400, 0);
    });
    assert_eq!(image(&r.m.screencap(SERIAL, None)), png(1080, 2340, 7));
    assert_eq!(r.count(tag::FRAME), 0);
    let r = Rig::with(Setup::default(), |c| c.caps |= CAP_FRAME);
    assert_eq!(image(&r.m.screencap(SERIAL, None)), png(1080, 2340, 7));
}

#[test]
fn ui_dump_keeps_the_contract_and_hides_passwords() {
    let r = Rig::with(Setup::default(), |c| {
        c.screen = (2340, 1080, 1);
        let mut secret = node("0.1", "hunter2", "com.a:id/pw", true, (0, 1000, 400, 1200));
        secret.password = true;
        secret.focusable = Some(true);
        c.nodes = vec![node("0", "", "", false, (0, 0, 2340, 1080)), node("0.0", "Hi", "com.a:id/t", false, (0, 0, 10, 10)), node("0.0.3", "Deep", "", true, (1, 1, 5, 5)), secret];
    });
    let v = r.m.ui_dump(SERIAL);
    assert_eq!((&v["ok"], &v["rotation"], &v["density"]), (&json!(true), &json!(1), &json!(420)));
    let n = v["nodes"].as_array().unwrap();
    assert_eq!(n.iter().map(|x| (x["parent"].as_i64().unwrap(), x["depth"].as_i64().unwrap())).collect::<Vec<_>>(), [(-1, 0), (0, 1), (1, 2), (0, 1)]);
    assert_eq!((&n[3]["text"], &n[3]["bounds"], &n[3]["focusable"]), (&json!(""), &json!([0, 1000, 400, 1080]), &json!(true)));
    assert!(!v.to_string().contains("hunter2"));
    let legacy = parse_ui_dump(r#"<hierarchy rotation="0"><node class="a"/></hierarchy>"#).unwrap().0;
    let keys = |v: &Value| v.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    assert_eq!(keys(&n[0]), keys(&legacy[0]));
    assert!(!r.shell().iter().any(|l| l.contains("uiautomator")));
}

#[test]
fn agent_that_cannot_deploy_rests_and_the_old_path_answers_at_once() {
    let r = Rig::new(Setup::default());
    r.adb.unplug();
    assert_eq!(image(&r.m.screencap(SERIAL, None)), png(1080, 2340, 7));
    r.adb.replug();
    let at = Instant::now();
    assert_eq!(r.m.ui_dump(SERIAL)["nodes"][1]["text"], "Legacy");
    assert_eq!(r.adb.starts(), 0);
    assert!(at.elapsed() < Duration::from_secs(3));
    std::thread::sleep(Duration::from_millis(450));
    assert_eq!(r.m.ui_dump(SERIAL)["nodes"][1]["text"], "OK");
    assert_eq!(r.adb.starts(), 1);
}

#[test]
fn a_slow_deploy_does_not_hold_the_caller() {
    let r = Rig::with(Setup { push_ms: 1_500, ..Default::default() }, with_frame(1080, 2340));
    let at = Instant::now();
    assert_eq!(image(&r.m.screencap(SERIAL, None)), png(1080, 2340, 7));
    assert!(at.elapsed() < Duration::from_millis(1_300), "{:?}", at.elapsed());
    let again = Instant::now();
    r.m.screencap(SERIAL, None);
    assert!(again.elapsed() < Duration::from_millis(400), "{:?}", again.elapsed());
    for _ in 0..200 {
        if r.adb.starts() == 1 {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    std::thread::sleep(Duration::from_millis(200));
    assert!(is_agent_shot(&r.m.screencap(SERIAL, None)));
    assert_eq!((r.adb.pushes(), r.adb.starts()), (1, 1));
}

#[test]
fn a_replugged_device_is_tried_again_without_waiting() {
    let slow = super::Timing { rest: Duration::from_secs(60), rest_max: Duration::from_secs(60), ..super::tests_support::FAST };
    let r = Rig::new(Setup { timing: slow, ..Default::default() });
    r.adb.unplug();
    r.m.ui_dump(SERIAL);
    r.adb.replug();
    r.m.ui_dump(SERIAL);
    assert_eq!(r.adb.starts(), 0);
    r.plug(2);
    assert_eq!(r.m.ui_dump(SERIAL)["nodes"][1]["text"], "OK");
    assert_eq!(r.adb.starts(), 1);
    r.unplug();
    assert_eq!(r.m.ui_dump(SERIAL)["error"], "not-connected");
    r.adb.replug();
    r.plug(3);
    assert_eq!(r.m.ui_dump(SERIAL)["nodes"][1]["text"], "OK");
    assert_eq!(r.adb.starts(), 2);
}

#[test]
fn automation_is_released_before_uiautomator_runs() {
    let r = Rig::new(Setup::default());
    r.m.ui_dump(SERIAL);
    assert_eq!(r.count(tag::UI_RELEASE), 0);
    r.adb.agent().unwrap().configure(|c| {
        c.unsupported.insert(tag::UI_TREE);
        c.delays.insert(tag::UI_RELEASE, Duration::from_millis(100));
    });
    let m = r.m.clone();
    let job = std::thread::spawn(move || m.ui_dump(SERIAL));
    let mut seen = None;
    for _ in 0..600 {
        if r.shell().iter().any(|l| l.contains("uiautomator dump")) {
            seen = Some(r.count(tag::UI_RELEASE));
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(seen, Some(1));
    assert_eq!(job.join().unwrap()["nodes"][1]["text"], "Legacy");
    r.m.ui_read(SERIAL, None);
    assert_eq!(r.count(tag::UI_RELEASE), 2);
}

#[test]
fn perf_releases_automation_first() {
    let r = Rig::new(Setup::default());
    r.m.ui_dump(SERIAL);
    crate::devices::perf::Perf::new(r.m.clone(), &r.dir).measure(SERIAL, "com.a", "Pixel");
    assert_eq!(r.count(tag::UI_RELEASE), 1);
}

#[test]
fn a_disabled_service_never_opens_a_socket() {
    let r = Rig::new(Setup { agent: false, ..Default::default() });
    assert_eq!(r.m.ui_dump(SERIAL)["nodes"][1]["text"], "Legacy");
    assert_eq!(r.adb.starts(), 0);
    assert!(crate::DeskEnv::default().adb_server.is_none());
}

#[test]
fn typed_text_is_quoted_for_the_device_shell() {
    assert_eq!(shell_text("hi you").unwrap(), "input text 'hi%syou'");
    assert_eq!(shell_text("a'; reboot; '").unwrap(), r"input text 'a'\'';%sreboot;%s'\'''");
    assert_eq!(shell_text("$(id) `id` \"&|<>\\").unwrap(), "input text '$(id)%s`id`%s\"&|<>\\'");
    assert_eq!(shell_text("50%sure").unwrap(), "input text '50%' && input text 'sure'");
    for bad in ["", "tiếng Việt", "a\nb", "a\tb", "\u{7f}"] {
        assert_eq!(shell_text(bad), None, "{bad:?}");
    }
    for text in ["a'; reboot; '", "$(id) `id`", "50%sure", "x && y"] {
        let line = shell_text(text).unwrap();
        let out = std::process::Command::new("/bin/sh").args(["-c", &format!("input() {{ printf '[%s]' \"$1|$2\"; }}; {line}")]).output().unwrap();
        let got = String::from_utf8(out.stdout).unwrap();
        let typed: String = got.trim_matches(['[', ']']).split("][").map(|p| p.strip_prefix("text|").unwrap().replace("%s", " ")).collect();
        assert_eq!(typed, text);
    }
}
