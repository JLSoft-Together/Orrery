mod golden_util;

use golden_util::load;
use serde_json::{json, Value};
use term_core::bookmarks::{BookmarkKind, BookmarkList};
use term_core::history::{clock_text, filter_history, is_multiline, move_selection, pick_mode, CmdEntry};
use term_core::marks::{
    elapsed_text, escape_value, output_prompt, redact_line, sanitize, unescape_value, CommandTracker, PromptFacts, ShellCommand,
};
use term_proto::osc::Mark;
use term_proto::osc_parse::parse_osc;

fn s(v: &Value) -> &str {
    v.as_str().unwrap()
}

fn mark_json(m: Option<Mark>) -> Value {
    match m {
        Some(Mark::PromptStart) => json!({"kind": "promptStart"}),
        Some(Mark::CommandStart) => json!({"kind": "commandStart"}),
        Some(Mark::Executed) => json!({"kind": "executed"}),
        Some(Mark::Finished(code)) => json!({"kind": "finished", "exitCode": code}),
        Some(Mark::CommandLine { command, nonce }) => json!({"kind": "commandLine", "command": command, "nonce": nonce}),
        _ => Value::Null,
    }
}

const PROTO_DIFFS: &[&str] = &["D;0;x", "E;a;b;c"];

#[test]
fn osc633_parse_matches_ts_except_known_term_proto_diffs() {
    let g = load("marks.json");
    let mut diffs = Vec::new();
    for c in g["parses"].as_array().unwrap() {
        let data = s(&c["data"]);
        let got = mark_json(parse_osc(&format!("633;{data}")));
        if got != c["expect"] {
            diffs.push(data.to_owned());
        }
    }
    assert_eq!(diffs, PROTO_DIFFS);
}

#[test]
fn escape_and_unescape_match_ts() {
    let g = load("marks.json");
    for c in g["escapes"].as_array().unwrap() {
        let text = s(&c["text"]);
        assert_eq!(escape_value(text), s(&c["escaped"]), "escape {text:?}");
        assert_eq!(unescape_value(text), s(&c["unescaped"]), "unescape {text:?}");
        assert_eq!(unescape_value(&escape_value(text)), text);
    }
    for c in g["unescapes"].as_array().unwrap() {
        assert_eq!(unescape_value(s(&c["text"])), s(&c["expect"]), "unescape {}", c["text"]);
    }
}

#[test]
fn elapsed_text_matches_ts() {
    let g = load("marks.json");
    for c in g["elapsed"].as_array().unwrap() {
        let Some(ms) = c["ms"].as_u64() else { continue };
        assert_eq!(elapsed_text(ms), s(&c["expect"]), "{ms}");
    }
}

#[test]
fn redact_and_sanitize_match_ts() {
    let g = load("marks.json");
    for c in g["redacts"].as_array().unwrap() {
        let max = c["max"].as_u64().unwrap() as usize;
        assert_eq!(redact_line(s(&c["text"]), max), s(&c["expect"]), "redact {:?}", c["text"]);
    }
    for c in g["sanitizes"].as_array().unwrap() {
        let max = c["max"].as_u64().unwrap() as usize;
        assert_eq!(sanitize(s(&c["text"]), max), s(&c["expect"]), "sanitize {:?}", c["text"]);
    }
}

#[test]
fn output_prompt_matches_ts() {
    let g = load("marks.json");
    for c in g["prompts"].as_array().unwrap() {
        let cmd = &c["cmd"];
        let facts = PromptFacts { command: s(&cmd["command"]), exit_code: cmd["exitCode"].as_i64(), elapsed_ms: cmd["elapsedMs"].as_u64() };
        assert_eq!(output_prompt(facts, s(&c["output"]), s(&c["where"])), s(&c["expect"]), "prompt {}", cmd["command"]);
    }
}

fn opt(v: Option<i64>, oldest: i64) -> Value {
    match v {
        Some(l) if l >= oldest => json!(l),
        Some(_) => json!(-1),
        None => Value::Null,
    }
}

fn cmd_json(c: &ShellCommand, oldest: i64) -> Value {
    json!({
        "id": c.id, "line": c.line(oldest), "prompt": opt(c.prompt, oldest), "start": opt(c.start, oldest), "startX": c.start_x,
        "output": opt(c.output, oldest), "end": opt(c.end, oldest), "command": c.command, "trusted": c.trusted,
        "executedAt": c.executed_at, "endedAt": c.ended_at, "exitCode": c.exit_code, "elapsedMs": c.elapsed_ms,
    })
}

#[test]
fn command_tracker_matches_ts() {
    let g = load("marks.json");
    for case in g["trackers"].as_array().unwrap() {
        let name = s(&case["name"]);
        let mut tr = CommandTracker::new(case["max"].as_u64().unwrap() as usize);
        let mut oldest = 0;
        let mut results = Vec::new();
        for op in case["ops"].as_array().unwrap() {
            let a = op.as_array().unwrap();
            let n = |i: usize| a[i].as_i64().unwrap();
            let r = match s(&a[0]) {
                "prompt" => {
                    tr.prompt_start(n(1));
                    Value::Null
                }
                "start" => {
                    tr.command_start(n(1), n(2) as u16);
                    Value::Null
                }
                "line" => {
                    tr.command_line(s(&a[1]), a[2].as_bool().unwrap());
                    Value::Null
                }
                "exec" => {
                    let typed = s(&a[3]).to_owned();
                    tr.executed(n(1), n(2) as u64, |_| typed);
                    Value::Null
                }
                "finish" => json!(tr.finished(a[1].as_i64(), n(2), n(3) as u64, a[4].as_bool().unwrap()).map(|c| c.id)),
                "drop" => {
                    tr.drop_cmd(n(1) as u64);
                    Value::Null
                }
                "clear" => {
                    tr.clear();
                    Value::Null
                }
                "near" => json!(tr.near(n(1), n(2) as i8, oldest).map(|c| c.id)),
                "trim" => {
                    oldest = oldest.max(n(1));
                    tr.prune(oldest);
                    Value::Null
                }
                other => panic!("op {other}"),
            };
            results.push(r);
        }
        assert_eq!(json!(results), case["results"], "results: {name}");
        let done: Vec<Value> = tr.done().map(|c| cmd_json(c, oldest)).collect();
        assert_eq!(json!(done), case["done"], "done: {name}");
        assert_eq!(tr.current().map(|c| cmd_json(c, oldest)).unwrap_or(Value::Null), case["current"], "current: {name}");
        assert_eq!(json!(tr.take_dropped()), case["dropped"], "dropped: {name}");
    }
}

fn kind(v: &Value) -> BookmarkKind {
    match s(v) {
        "manual" => BookmarkKind::Manual,
        "error" => BookmarkKind::Error,
        "server" => BookmarkKind::Server,
        other => panic!("kind {other}"),
    }
}

#[test]
fn bookmark_list_matches_ts() {
    let g = load("marks.json");
    for case in g["bookmarks"].as_array().unwrap() {
        let name = s(&case["name"]);
        let mut list = BookmarkList::new(case["max"].as_u64().unwrap() as usize);
        let mut oldest = 0;
        let mut results = Vec::new();
        for op in case["ops"].as_array().unwrap() {
            let a = op.as_array().unwrap();
            let n = |i: usize| a[i].as_i64().unwrap();
            let r = match s(&a[0]) {
                "add" => json!(list.add(kind(&a[1]), n(2), s(&a[3]))),
                "at" => json!(list.at(n(1)).map(|b| b.id)),
                "drop" => {
                    list.drop_mark(n(1) as u64);
                    Value::Null
                }
                "clear" => {
                    list.clear();
                    Value::Null
                }
                "near" => json!(list.near(n(1), n(2) as i8, a[3].as_u64()).map(|b| b.id)),
                "trim" => {
                    oldest = oldest.max(n(1));
                    list.prune(oldest);
                    Value::Null
                }
                "sorted" => json!(list.sorted().iter().map(|b| b.id).collect::<Vec<_>>()),
                other => panic!("op {other}"),
            };
            results.push(r);
        }
        assert_eq!(json!(results), case["results"], "results: {name}");
        let items: Vec<Value> =
            list.sorted().iter().map(|b| json!({"id": b.id, "kind": b.kind.as_str(), "line": b.line, "detail": b.detail})).collect();
        assert_eq!(json!(items), case["items"], "items: {name}");
        assert_eq!(json!(list.take_dropped()), case["dropped"], "dropped: {name}");
    }
}

#[test]
fn history_helpers_match_ts() {
    let g = load("marks.json");
    let h = &g["history"];
    let items: Vec<CmdEntry> = h["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| CmdEntry { cmd: s(&e["cmd"]).to_owned(), code: e["code"].as_i64().unwrap(), ms: e["ms"].as_u64().unwrap(), at: e["at"].as_u64().unwrap() })
        .collect();
    for c in h["filters"].as_array().unwrap() {
        let got: Vec<&str> = filter_history(&items, s(&c["query"])).iter().map(|e| e.cmd.as_str()).collect();
        assert_eq!(json!(got), c["expect"], "filter {:?}", c["query"]);
    }
    let big: Vec<CmdEntry> = (0..250).map(|i| CmdEntry { cmd: format!("c{i}"), code: 0, ms: 10, at: 1 }).collect();
    assert_eq!(filter_history(&big, "").len() as u64, h["bigCount"].as_u64().unwrap());
    for c in h["moves"].as_array().unwrap() {
        let got = move_selection(c["sel"].as_i64().unwrap(), c["delta"].as_i64().unwrap(), c["count"].as_i64().unwrap());
        assert_eq!(got, c["expect"].as_i64().unwrap(), "move {c}");
    }
    for c in h["picks"].as_array().unwrap() {
        let cmd = s(&c["cmd"]);
        assert_eq!(pick_mode(c["shift"].as_bool().unwrap(), cmd, c["atPrompt"].as_bool().unwrap()).as_str(), s(&c["expect"]), "pick {c}");
        assert_eq!(is_multiline(cmd), c["multiline"].as_bool().unwrap());
    }
    for c in h["clocks"].as_array().unwrap() {
        assert_eq!(clock_text(c["at"].as_i64().unwrap(), c["now"].as_i64().unwrap(), 0), s(&c["expect"]), "clock {c}");
    }
}
