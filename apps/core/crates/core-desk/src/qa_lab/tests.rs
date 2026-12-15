use super::case_plan::{case_md, crash_items, seg_args, stop_args, timeline, version_of, SEG_S};
use super::crash_sig::{crashes, group, key_of, row_of, split_carry, top_lines, wanted_level, Frame, Row};
use super::scenario::{clean_result, is_flow_name, log_marks, parse_driver, prune, qa_md, scenario_files, summary};
use super::watch_state::{push_text, remote_alert, PushGate, Store, PUSH_GAP_MS, PUSH_KEY_MS, SIGS_MAX};
use serde_json::{json, Value};

const LOGCAT: &str = "12-15 10:20:30.100  1234  1234 I ActivityManager: Start proc com.ex.app
12-15 10:20:31.000  4321  4321 E AndroidRuntime: FATAL EXCEPTION: main
12-15 10:20:31.000  4321  4321 E AndroidRuntime: Process: com.ex.app, PID: 4321
12-15 10:20:31.000  4321  4321 E AndroidRuntime: java.lang.IllegalStateException: token=abcd1234secretvalue9999 boom
12-15 10:20:31.000  4321  4321 E AndroidRuntime: \tat com.ex.app.MainActivity.onCreate(MainActivity.kt:42)
12-15 10:20:31.000  4321  4321 E AndroidRuntime: \tat android.app.Activity.performCreate(Activity.java:8000)
12-15 10:20:31.000  4321  4321 E AndroidRuntime: \tat android.app.Instrumentation.callActivityOnCreate(Instrumentation.java:1300)
12-15 10:20:31.000  4321  4321 E AndroidRuntime: \tat android.app.ActivityThread.performLaunchActivity(ActivityThread.java:3500)
12-15 10:20:31.000  4321  4321 E AndroidRuntime: Caused by: java.lang.NullPointerException
12-15 10:20:32.000  1000  1100 E ActivityManager: ANR in com.ex.app (com.ex.app/.MainActivity)
12-15 10:20:32.000  1000  1100 E ActivityManager: PID: 4321
12-15 10:20:32.000  1000  1100 E ActivityManager: Reason: Input dispatching timed out
12-15 10:20:33.000  5000  5000 E flutter : [ERROR:flutter/runtime/dart_vm_initializer.cc(41)] Unhandled Exception: Bad state: no element
12-15 10:20:33.000  5000  5000 E flutter : #0      ListBase.first (dart:collection/list.dart:56:7)
12-15 10:20:33.000  5000  5000 E flutter : #1      HomePage.build (package:ex_app/home.dart:12:5)
12-15 10:20:33.000  5000  5000 E flutter : <asynchronous suspension>
12-15 10:20:34.000  1234  1234 W Something: not a crash";

fn rows(text: &str) -> Vec<Row> {
    text.lines().enumerate().map(|(i, l)| row_of(l, 1000 + i as i64 * 100)).collect()
}

fn mask(s: &str) -> String {
    s.replace("abcd1234secretvalue9999", "[masked]")
}

#[test]
fn row_of_reads_threadtime_and_brief() {
    let r = row_of("12-15 10:20:31.000  4321  4321 E AndroidRuntime: FATAL EXCEPTION: main", 5);
    assert_eq!((r.level, r.tag.as_deref(), r.text.as_str(), r.at), (Some('E'), Some("AndroidRuntime"), "FATAL EXCEPTION: main", 5));
    let b = row_of("E/flutter (5000): boom", 1);
    assert_eq!((b.level, b.tag.as_deref(), b.text.as_str()), (Some('E'), Some("flutter"), "boom"));
    let e = row_of("1734259230.123  4321  4321 F libc    : Fatal signal 11", 1);
    assert_eq!((e.level, e.tag.as_deref()), (Some('F'), Some("libc")));
    assert!(!wanted_level(&row_of("12-15 10:20:30.100  1 1 I Tag: x", 0)));
    assert!(wanted_level(&row_of("plain", 0)));
}

#[test]
fn android_anr_and_flutter_crashes_match_the_web_key() {
    let list = crashes(&rows(LOGCAT));
    assert_eq!(list.iter().map(|c| c.kind).collect::<Vec<_>>(), ["android", "anr", "flutter"]);
    let a = &list[0];
    assert_eq!(a.exception, "java.lang.IllegalStateException");
    assert_eq!(a.package.as_deref(), Some("com.ex.app"));
    assert_eq!(a.frames.len(), 4);
    assert_eq!(a.key, "android|java.lang.IllegalStateException|com.ex.app.MainActivity.onCreate@MainActivity.kt:42|android.app.Activity.performCreate@Activity.java:8000|android.app.Instrumentation.callActivityOnCreate@Instrumentation.java:1300");
    assert_eq!(list[1].key, "anr|ANR in com.ex.app");
    assert_eq!(list[1].message, "Input dispatching timed out");
    assert_eq!(list[1].package.as_deref(), Some("com.ex.app"));
    let f = &list[2];
    assert_eq!(f.exception, "Bad state");
    assert_eq!(f.key, "flutter|Bad state|ListBase.first@dart:collection/list.dart:56|HomePage.build@home.dart:12");
    assert_eq!(key_of("x", "E", &[Frame { symbol: "a".into(), file: "b".into(), line: 1 }]), "x|E|a@b:1");
}

#[test]
fn top_lines_are_three_and_grouping_counts() {
    let list = crashes(&rows(LOGCAT));
    let top = top_lines(&list[0], 3);
    assert_eq!(top.len(), 3);
    assert!(top[0].starts_with("java.lang.IllegalStateException: token="));
    assert_eq!(top[1], "at com.ex.app.MainActivity.onCreate (MainActivity.kt:42)");
    let twice: Vec<_> = list.iter().cloned().chain(std::iter::once(list[0].clone())).collect();
    let g = group(&twice);
    assert_eq!(g.len(), 3);
    assert_eq!(g.iter().find(|x| x.0.kind == "android").unwrap().1, 2);
}

#[test]
fn split_carry_keeps_a_crash_cut_at_the_end() {
    let mut r = rows("12-15 10:20:30.100  1 1 E A: x\n12-15 10:20:30.100  1 1 E A: y");
    assert_eq!(split_carry(&r), 2);
    r.push(row_of("12-15 10:20:31.000  4321  4321 E AndroidRuntime: FATAL EXCEPTION: main", 0));
    assert_eq!(split_carry(&r), 2);
}

#[test]
fn store_counts_devices_masks_and_round_trips() {
    let list = crashes(&rows(LOGCAT));
    let mut st = Store::default();
    assert!(st.note(&list[0], "Pixel 7", &mask));
    assert!(!st.note(&list[0], "Galaxy", &mask));
    assert!(!st.note(&list[0], "Pixel 7", &mask));
    let s = st.get(&list[0].key).unwrap();
    assert_eq!((s.count, s.devices.clone()), (3, vec!["Pixel 7".to_string(), "Galaxy".to_string()]));
    assert!(s.top[0].contains("[masked]") && !s.lines.iter().any(|l| l.contains("abcd1234secret")));
    let back = Store::from_value(&st.to_value());
    assert_eq!(back, st);
    assert!(Store::from_value(&json!({"v": 99, "sigs": []})).list.is_empty());
    for i in 0..SIGS_MAX + 5 {
        let mut c = list[1].clone();
        c.key = format!("k{i}");
        c.at = i as i64;
        st.note(&c, "d", &mask);
    }
    assert_eq!(st.list.len(), SIGS_MAX);
    st.remove(Some("k104"));
    assert!(st.get("k104").is_none());
    st.remove(None);
    assert!(st.list.is_empty());
}

#[test]
fn push_gate_merges_and_limits() {
    let mut g = PushGate::default();
    g.offer("a", 0);
    g.offer("b", 10);
    g.offer("a", 20);
    assert_eq!(g.take(30), Some(vec!["a".to_string(), "b".to_string()]));
    g.offer("c", 40);
    assert_eq!(g.take(50), None);
    assert_eq!(g.take(30 + PUSH_GAP_MS), Some(vec!["c".to_string()]));
    g.offer("a", 100);
    assert_eq!(g.pending(), 0);
    g.offer("a", 30 + PUSH_KEY_MS);
    assert_eq!(g.pending(), 1);
}

#[test]
fn push_text_is_short_and_masked_input_only() {
    let list = crashes(&rows(LOGCAT));
    let mut st = Store::default();
    st.note(&list[0], "Pixel 7", &mask);
    st.note(&list[0], "Pixel 7", &mask);
    st.note(&list[2], "Pixel 7", &mask);
    let one = push_text(&[st.get(&list[0].key).unwrap()], true).unwrap();
    assert_eq!(one.0, "com.ex.app crash");
    assert!(one.1.starts_with("Crash 2 lần trên Pixel 7: "));
    assert_eq!(one.1.matches(" | ").count(), 2);
    assert!(!one.1.contains("abcd1234secret"));
    let two = push_text(&[st.get(&list[0].key).unwrap(), st.get(&list[2].key).unwrap()], false).unwrap();
    assert!(two.1.starts_with("2 new crashes"));
    assert!(push_text(&[], false).is_none());
    let remote = remote_alert(&[st.get(&list[0].key).unwrap(), st.get(&list[2].key).unwrap()]).unwrap();
    assert_eq!(remote["app"], "com.ex.app");
    assert_eq!(remote["count"], 2);
    assert_eq!(remote["devices"], serde_json::json!(["Pixel 7"]));
    assert_eq!(remote["lines"].as_array().unwrap().len(), 2);
    assert_eq!(remote["more"], 1);
    assert!(!remote.to_string().contains("abcd1234secret"));
    assert!(remote_alert(&[]).is_none());
}

#[test]
fn scenario_files_skip_the_checklist_and_odd_names() {
    let names = ["home.yaml", "checklist.json", "inter.json", "notes.md", ".hidden.yaml", "home.json", "a b.yml"].iter().map(|s| s.to_string()).collect();
    assert_eq!(scenario_files(names), vec![("home".to_string(), "home.json".to_string()), ("inter".to_string(), "inter.json".to_string())]);
    assert!(is_flow_name("splash_home-2") && !is_flow_name("../x") && !is_flow_name(""));
}

#[test]
fn yaml_and_json_summaries() {
    let y = "name: Inter sau action\npackage: com.x.app # note\nsteps:\n  - launch\n  - waitFor: {text: \"Start\", timeoutMs: 10000}\n  - tap: {x: 0.5, y: 0.8}\n  - shot: home\n";
    let s = summary(y, false);
    assert_eq!(s.name.as_deref(), Some("Inter sau action"));
    assert_eq!(s.package.as_deref(), Some("com.x.app"));
    assert_eq!(s.ops, ["launch", "waitFor", "tap", "shot"]);
    assert!(s.error.is_none());
    let j = summary(r#"{"name":"J","steps":["launch",{"shot":"a"}]}"#, true);
    assert_eq!((j.name.as_deref(), j.ops.clone()), (Some("J"), vec!["launch".to_string(), "shot".to_string()]));
    assert_eq!(summary("name: x\n", false).error.as_deref(), Some("steps"));
    assert_eq!(summary("{bad", true).error.as_deref(), Some("parse"));
}

#[test]
fn driver_output_is_parsed_and_masked() {
    let out = "noise\n@@ORRERY@@{\"ok\":true,\"result\":{\"flow\":\"home\",\"name\":\"Home\",\"ok\":false,\"steps\":[{\"i\":1,\"op\":\"launch\",\"arg\":true,\"ok\":true,\"msg\":\"start\",\"ms\":5},{\"i\":2,\"op\":\"expectLog\",\"arg\":{\"match\":\"x\"},\"ok\":false,\"msg\":\"token=abcd1234secretvalue9999\",\"ms\":9}],\"shots\":[{\"name\":\"home\",\"file\":\"/p/.jin/qa/runs/1/home/home.png\",\"baseline\":\"/b.png\",\"status\":\"DIFF\",\"ratio\":0.1,\"diff\":\"/d.png\"}],\"crashes\":[],\"failures\":[\"step 2\"],\"failShot\":\"/f.png\",\"logFile\":\"/l.txt\"}}\n";
    let v = parse_driver(out).unwrap();
    let r = clean_result(&v["result"], &mask);
    assert_eq!(r["steps"][0]["arg"], "");
    assert_eq!(r["steps"][1]["arg"], "{\"match\":\"x\"}");
    assert_eq!(r["steps"][1]["msg"], "token=[masked]");
    assert_eq!(r["shots"][0]["status"], "DIFF");
    assert_eq!(r["failShot"], "/f.png");
    assert!(parse_driver("nothing").is_none());
    let md = qa_md("20261215-101010", "Pixel 7", &[r]);
    assert!(md.contains("| home | FAIL | step 2 |") && md.contains("**fail**") && md.contains("diff `/d.png`"));
}

#[test]
fn log_marks_keep_errors_and_qa_lines() {
    let text = "12-15 10:20:30.100  1 1 I A: info\n12-15 10:20:30.100  1 1 E A: bad token=abcd1234secretvalue9999\nI/x: [QA] step 2\n1734259230.123  1  1 F libc: sig";
    let m = log_marks(text, &mask);
    assert_eq!(m.len(), 3);
    assert!(m[0].contains("[masked]"));
}

#[test]
fn prune_keeps_the_newest_runs() {
    let list = ["20261201-000000", "20261215-000000", "20261210-000000"].iter().map(|s| s.to_string()).collect();
    assert_eq!(prune(list, 2), vec!["20261201-000000".to_string()]);
}

#[test]
fn case_plan_args_version_and_markdown() {
    assert_eq!(seg_args(7, 1)[2], SEG_S.to_string());
    assert!(seg_args(7, 1).last().unwrap().ends_with("orrery-case-7-1.mp4"));
    assert_eq!(stop_args(7).last().unwrap(), "orrery-case-7-");
    assert_eq!(version_of("  versionCode=42 minSdk=21\n  versionName=1.4.2\n"), (Some("1.4.2".to_string()), Some("42".to_string())));
    let list = crashes(&rows(LOGCAT));
    let items = crash_items(&list, "com.ex.app", 900, &mask);
    assert_eq!(items.len(), 3);
    assert_eq!(items.iter().find(|c| c["kind"] == "android").unwrap()["own"], true);
    let marks = vec![json!({"ms": 50, "note": "button stuck"})];
    let tl = timeline(5000, &marks, &items);
    assert_eq!(tl[0]["type"], "mark");
    assert_eq!(tl.iter().filter(|t| t["type"] == "crash").count(), 3);
    let case = json!({"stamp": "20261215-101010", "package": "com.ex.app", "durationMs": 65000, "build": {"versionName": "1.4.2", "versionCode": "42"}, "device": {"label": "Pixel 7", "model": "Pixel 7", "android": "14"}, "jank": {"total": 100, "janky": 5, "jankyPct": 5.0}, "videos": ["video-1.mp4"], "logFile": "log.txt", "note": "slow", "timeline": tl, "crashes": items});
    let md = case_md(&case);
    assert!(md.contains("- Build: 1.4.2 (42)") && md.contains("- Duration: 01:05") && md.contains("- Jank: 5 / 100 frames (5.0%)"));
    assert!(md.contains("mark button stuck") && md.contains("## Crashes") && !md.contains("abcd1234secret"));
    let none = case_md(&json!({"stamp": "s", "jank": Value::Null, "timeline": [], "crashes": []}));
    assert!(none.contains("- Jank: no data") && none.contains("- None"));
}
