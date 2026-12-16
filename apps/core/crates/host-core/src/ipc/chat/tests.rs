use super::*;
use std::io::Write;
use std::path::PathBuf;

const TS: &str = "2026-11-20T01:00:00.000Z";
const SID: &str = "0f0ce96d-chat-ipc";

fn line(v: Value) -> String {
    format!("{v}\n")
}

fn prompt(uuid: &str, text: &str) -> String {
    line(json!({ "type": "user", "uuid": uuid, "timestamp": TS, "isSidechain": false, "message": { "role": "user", "content": text } }))
}

fn say(id: &str, text: &str) -> String {
    line(json!({ "type": "assistant", "timestamp": TS, "message": { "id": id, "model": "m", "content": [{ "type": "text", "text": text }], "stop_reason": "end_turn" } }))
}

fn roots(name: &str) -> (Roots, PathBuf, String) {
    let base = std::env::temp_dir().join(format!("ccm-chat-ipc-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let cwd = base.join("work").to_string_lossy().into_owned();
    let dir = base.join("projects").join("p");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{SID}.jsonl"));
    (Roots { projects: base.join("projects"), sessions: base.join("sessions") }, file, cwd)
}

fn ask(op: &str, cwd: &str) -> Value {
    json!({ "op": op, "key": "p1", "agent": "claude", "session": SID, "cwd": cwd })
}

#[test]
fn parse_checks_every_field() {
    assert_eq!(parse(&json!({ "op": "x", "key": "a", "agent": "claude" })), Err("invalid"));
    assert_eq!(parse(&json!({ "op": "page", "key": "", "agent": "claude" })), Err("invalid"));
    assert_eq!(parse(&json!({ "op": "page", "key": "a", "agent": "deepseek" })), Err("invalid"));
    assert_eq!(parse(&json!({ "op": "page", "key": "a", "agent": "codex", "limit": 0 })), Err("invalid"));
    assert_eq!(parse(&json!({ "op": "page", "key": "a", "agent": "codex", "limit": PAGE_MAX + 1 })), Err("invalid"));
    assert_eq!(parse(&json!({ "op": "page", "key": "a", "agent": "codex", "before": "x" })), Err("invalid"));
    assert_eq!(parse(&json!({ "op": "page", "key": "a", "agent": "codex", "session": "s".repeat(ID_MAX + 1) })), Err("invalid"));
    let r = parse(&json!({ "op": "page", "key": "a", "agent": "codex", "session": "abc", "cwd": "C:\\w", "before": 9, "limit": 5 })).unwrap();
    assert_eq!((r.target.agent, r.before, r.limit, r.session.as_str()), (Agent::Codex, Some(9), 5, "abc"));
    assert!(parse(&json!({ "op": "unwatch", "key": "a" })).is_ok());
}

#[test]
fn page_then_poll_streams_new_items_and_masks_secrets() {
    let (roots, file, cwd) = roots("stream");
    std::fs::write(&file, prompt("u1", "Fix login with token sk-ant-api03-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA") + &say("a1", "Done, retry is 500ms.")).unwrap();
    let chat = DeskChat::default();
    let page = chat.op(&roots, &ask("page", &cwd));
    assert_eq!(page["ok"], true);
    let items = page["items"].as_array().unwrap();
    assert!(items.iter().any(|i| i["k"] == "me" && i["text"].as_str().unwrap().contains("Fix login")));
    assert!(items.iter().all(|i| !i.to_string().contains("AAAAAAAAAAAAAAAAAAAA")));
    assert!(items.iter().any(|i| i["k"] == "ai"));
    assert_eq!(chat.watching(), 1);
    let gen = page["gen"].as_str().unwrap().to_owned();
    let mut f = std::fs::OpenOptions::new().append(true).open(&file).unwrap();
    f.write_all((prompt("u2", "Add a test") + &say("a2", "Test added.")).as_bytes()).unwrap();
    let mut q = ask("poll", &cwd);
    q["gen"] = Value::from(gen.clone());
    let polled = chat.op(&roots, &q);
    assert_eq!(polled["gen"], gen.as_str());
    let fresh = polled["items"].as_array().unwrap();
    assert!(fresh.iter().any(|i| i["text"] == "Add a test"));
    assert!(fresh.iter().any(|i| i["text"] == "Test added."));
    assert_eq!(chat.op(&roots, &q)["items"].as_array().map(Vec::len), Some(0));
    chat.op(&roots, &json!({ "op": "unwatch", "key": "p1" }));
    assert_eq!(chat.watching(), 0);
    assert_eq!(chat.op(&roots, &q)["reset"], true);
}

#[test]
fn a_shrunk_file_resets_and_a_missing_session_is_empty() {
    let (roots, file, cwd) = roots("reset");
    std::fs::write(&file, prompt("u1", "first question here") + &say("a1", "first answer")).unwrap();
    let chat = DeskChat::default();
    let page = chat.op(&roots, &ask("page", &cwd));
    std::fs::write(&file, prompt("u9", "x")).unwrap();
    let mut q = ask("poll", &cwd);
    q["gen"] = page["gen"].clone();
    assert_eq!(chat.op(&roots, &q)["reset"], true);
    let mut none = ask("page", &cwd);
    none["session"] = Value::from("");
    let empty = chat.op(&roots, &none);
    assert_eq!((empty["ok"].clone(), empty["items"].as_array().map(Vec::len)), (Value::Bool(true), Some(0)));
}

#[test]
fn export_returns_markdown_without_watching_and_checks_its_fields() {
    let (roots, file, cwd) = roots("export");
    std::fs::write(&file, prompt("u1", "Fix login with token sk-ant-api03-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA") + &say("a1", "Done, retry is 500ms.")).unwrap();
    let chat = DeskChat::default();
    let mut q = ask("export", &cwd);
    q["branch"] = Value::from("feat/x");
    let full = chat.op(&roots, &q);
    assert_eq!(full["ok"], true);
    let text = full["text"].as_str().unwrap();
    assert!(text.contains("### Bạn") && text.contains("### Claude") && text.contains("- Nhánh: feat/x"), "{text}");
    assert!(!text.contains("AAAAAAAAAAAA") && !text.contains("sk-ant-"), "{text}");
    assert_eq!((full["label"].as_str(), full["cut"].clone()), (Some("Claude"), Value::Bool(false)));
    assert!(full["name"].as_str().unwrap().ends_with(".md"));
    std::fs::create_dir_all(std::path::Path::new(&cwd).join(".git")).unwrap();
    std::fs::write(std::path::Path::new(&cwd).join(".git").join("HEAD"), "ref: refs/heads/main\n").unwrap();
    q["branch"] = Value::Null;
    assert!(chat.op(&roots, &q)["text"].as_str().unwrap().contains("- Nhánh: main"));
    q["form"] = Value::from("short");
    let short = chat.op(&roots, &q);
    assert!(short["text"].as_str().unwrap().starts_with("## Yêu cầu"));
    assert_eq!(chat.watching(), 0);
    q["form"] = Value::from("tiny");
    assert_eq!(chat.op(&roots, &q), fail("invalid"));
    q["form"] = Value::Null;
    q["session"] = Value::from("");
    assert_eq!(chat.op(&roots, &q), fail("empty"));
}

#[test]
fn watches_are_capped() {
    let (roots, file, cwd) = roots("cap");
    std::fs::write(&file, prompt("u1", "hello there") + &say("a1", "hi")).unwrap();
    let chat = DeskChat::default();
    for k in 0..WATCH_MAX + 2 {
        let mut a = ask("page", &cwd);
        a["key"] = Value::from(format!("k{k}"));
        chat.op(&roots, &a);
    }
    assert_eq!(chat.watching(), WATCH_MAX);
}

fn texts(v: &Value) -> Vec<String> {
    v["items"].as_array().unwrap().iter().filter_map(|i| i["text"].as_str().map(str::to_owned)).collect()
}

#[test]
fn seek_returns_the_page_that_ends_with_the_turn() {
    let (roots, file, cwd) = roots("seek");
    let a = prompt("u1", "first question here") + &say("a1", "first answer");
    let b = prompt("u2", "second question") + &say("a2", "second answer");
    let c = prompt("u3", "third question") + &say("a3", "third answer");
    std::fs::write(&file, a.clone() + &b + &c).unwrap();
    let chat = DeskChat::default();
    let mut q = ask("seek", &cwd);
    assert_eq!(chat.op(&roots, &q), fail("invalid"));
    q["turn"] = Value::from(a.len());
    let mid = chat.op(&roots, &q);
    assert_eq!((mid["ok"].clone(), mid["newer"].as_u64()), (Value::Bool(true), Some((a.len() + b.len()) as u64)));
    let got = texts(&mid);
    assert!(got.contains(&"second question".to_owned()) && got.contains(&"first answer".to_owned()) && !got.contains(&"third question".to_owned()), "{got:?}");
    assert_eq!(chat.watching(), 0);
    q["turn"] = Value::from(a.len() + b.len());
    let last = chat.op(&roots, &q);
    assert_eq!(last["newer"], Value::Null);
    assert!(texts(&last).contains(&"third answer".to_owned()));
    assert_eq!(chat.watching(), 1);
    q["turn"] = Value::from(3);
    assert_eq!(chat.op(&roots, &q)["missing"], true);
}

fn iso(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let (y, m, d) = core_transcript::time::civil_from_days(secs.div_euclid(86_400));
    let s = secs.rem_euclid(86_400);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.000Z", s / 3600, (s / 60) % 60, s % 60)
}

#[test]
fn commits_get_chips_from_agent_turns_and_parse_checks_input() {
    let base = std::env::temp_dir().join(format!("ccm-chat-ipc-{}-commits", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("repo").to_string_lossy().replace('\\', "/");
    std::fs::create_dir_all(&root).unwrap();
    let pdir = base.join("projects").join(core_transcript::tracker::cwd_slug(&root));
    std::fs::create_dir_all(&pdir).unwrap();
    let now = core_transcript::time::now_ms() / 1000 * 1000;
    let at = iso(now - 600_000);
    let user = line(json!({ "type": "user", "cwd": root, "timestamp": at, "message": { "role": "user", "content": "Fix login" } }));
    let edit = |id: &str, p: &str| line(json!({ "type": "assistant", "timestamp": at, "message": { "id": id, "model": "m", "content": [{ "type": "tool_use", "id": id, "name": "Edit", "input": { "file_path": format!("{root}/{p}"), "old_string": "a", "new_string": "b" } }] } }));
    std::fs::write(pdir.join(format!("{SID}.jsonl")), user + &edit("e1", "src/a.ts") + &edit("e2", "src/b.ts")).unwrap();
    let roots = Roots { projects: base.join("projects"), sessions: base.join("sessions") };
    let t = now / 1000;
    let git = |_: &str, hashes: &[String]| hashes.iter().map(|h| (h.clone(), vec!["src/a.ts".to_owned(), "src/b.ts".to_owned()])).collect::<HashMap<_, _>>();
    let v = json!({ "op": "commits", "root": root, "commits": [
        { "hash": "aaaaaaa1", "time": t },
        { "hash": "bbbbbbb2", "time": t, "files": ["src/a.ts", "x", "y"] },
        { "hash": "ccccccc3", "time": t, "files": ["README.md"] },
        { "hash": "ddddddd4", "time": t - 7 * 3600 },
    ] });
    let got = commits(&base.join("edits"), &roots, &v, &git);
    assert_eq!(got["ok"], true);
    let map = got["commits"].as_object().unwrap();
    assert_eq!(map.keys().cloned().collect::<Vec<_>>(), ["aaaaaaa1", "bbbbbbb2"]);
    let strong = &map["aaaaaaa1"]["chips"][0];
    assert_eq!((strong["agent"].as_str(), strong["session"].as_str(), strong["turn"].as_u64(), strong["strong"].as_bool()), (Some("claude"), Some(SID), Some(0), Some(true)));
    assert_eq!(strong["label"], "repo");
    assert_eq!(map["bbbbbbb2"]["chips"][0]["strong"], false);
    assert!(base.join("edits").read_dir().unwrap().count() >= 2);
    assert_eq!(commits(&base.join("edits"), &roots, &json!({ "op": "commits", "root": "rel/path", "commits": [] }), &git), fail("invalid"));
    assert_eq!(commits(&base.join("edits"), &roots, &json!({ "op": "commits", "root": root, "commits": [{ "hash": "--help", "time": t }] }), &git), fail("invalid"));
    assert_eq!(parse_show("\u{1}ABCDEF12\n\nsrc/a.ts\nsrc/b.ts\n\u{1}abcdef34\n\n")["abcdef12"], vec!["src/a.ts", "src/b.ts"]);
}
