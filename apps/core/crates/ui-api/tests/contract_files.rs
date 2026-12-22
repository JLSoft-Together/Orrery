mod common;
mod pv;

use common::{fixture, roundtrip};
use core_desk::preview::{history::LocalHistory, ipc_files};
use core_desk::Desk;
use pv::{desks, run_both, serial, write_fixture};
use serde_json::{json, Value};
use std::sync::Arc;
use ui_api::files::*;

type Check = fn(&Value) -> Vec<String>;

fn both() -> (Desk, Desk) {
    desks(
        |d, env| ipc_files::register(d, env, Arc::new(LocalHistory::new(env.data_dir.clone()))),
        ui_api::files::register,
    )
}

fn case(old: &Desk, new: &Desk, channel: &str, args: Value, confirm: bool, fix: bool) {
    let out = run_both(old, new, confirm, channel, args.clone());
    if let (true, Some(out)) = (fix, out) {
        write_fixture(&format!("{}.json", channel.replace(':', "_")), &args, &out);
    }
}

#[test]
fn every_channel_is_registered_and_typed() {
    let (_, new) = both();
    let mut got = new.channels();
    got.sort();
    let mut want: Vec<String> = CHANNELS.iter().map(|c| c.to_string()).collect();
    want.sort();
    assert_eq!(got, want);
    assert_eq!(want.len(), 17);
}

#[test]
fn fixtures_roundtrip_through_the_typed_responses() {
    let check = |name: &str, f: Check| {
        let (args, output) = fixture(name);
        assert!(args.is_array(), "{name}");
        assert_eq!(f(&output), Vec::<String>::new(), "{name}");
    };
    check("ccm_read-file.json", roundtrip::<Option<FilesView>>);
    check("ccm_log-read.json", roundtrip::<LogReadResp>);
    check("ccm_file-write.json", roundtrip::<FileWriteResp>);
    check("ccm_lh-list.json", roundtrip::<VersionsResp>);
    check("ccm_lh-read.json", roundtrip::<VersionTextResp>);
    check("ccm_list-dir.json", roundtrip::<Option<Vec<FilesDirRow>>>);
    check("ccm_create-entry.json", roundtrip::<EntryResp>);
    check("ccm_rename-entry.json", roundtrip::<EntryResp>);
    check("ccm_trash-entry.json", roundtrip::<EntryResp>);
    check("ccm_search.json", roundtrip::<SearchResp>);
    check("ccm_commands-list.json", roundtrip::<CommandsResp>);
    check("ccm_notes-read.json", roundtrip::<NotesResp>);
    check("ccm_notes-write.json", roundtrip::<NotesResp>);
}

#[test]
fn hand_written_shapes_roundtrip() {
    let shapes: Vec<(&str, Check, Value)> = vec![
        ("search", roundtrip::<SearchResp>, json!({"ok": true, "matches": [{"path": "a.ts", "line": 3, "col": 2, "text": "x"}], "truncated": false})),
        ("search failure", roundtrip::<SearchResp>, json!({"ok": false, "error": "bad-query", "detail": "regex"})),
        ("create invalid", roundtrip::<EntryResp>, json!({"ok": false, "error": "invalid", "reason": "reserved"})),
        ("log reset", roundtrip::<LogReadResp>, json!({"ok": true, "path": "/p/l", "text": "t", "start": 0, "end": 1, "size": 1, "mtimeMs": 5.5, "reset": true})),
        ("view image", roundtrip::<Option<FilesView>>, json!({"kind": "image", "path": "/p/i.png", "size": 4, "mtimeMs": 1.5, "lang": "png"})),
        ("view text", roundtrip::<Option<FilesView>>, json!({"kind": "text", "path": "/p/a", "size": 4, "mtimeMs": 1.5, "text": "abcd", "bom": false, "eol": "lf", "invalidUtf8": true})),
        ("view null", roundtrip::<Option<FilesView>>, Value::Null),
        ("notes null mtime", roundtrip::<NotesResp>, json!({"ok": true, "text": "", "mtimeMs": null})),
        ("draft done", roundtrip::<DraftDoneResp>, json!({"ok": true})),
        ("draft refused", roundtrip::<DraftDoneResp>, json!({"ok": false, "error": "secret"})),
        ("draft rows", roundtrip::<DraftListResp>, json!({"ok": true, "drafts": [{"path": "/p/a", "root": "/p", "owner": "00000000000000aa", "time": 1700, "seq": 4, "baseMtime": 1.5, "size": 3, "changed": false}]})),
        ("draft text", roundtrip::<DraftTextResp>, json!({"ok": true, "text": "x", "time": 1700})),
        ("versions", roundtrip::<VersionsResp>, json!({"ok": true, "versions": [{"id": "1-ab", "time": 1700, "size": 3}]})),
    ];
    for (name, f, v) in shapes {
        assert_eq!(f(&v), Vec::<String>::new(), "{name}");
    }
}

#[test]
fn read_log_and_write_answer_like_the_old_ones() {
    let _g = serial();
    let (old, new) = both();
    let p = |rel: &str| format!("<ROOT>/{rel}");
    for rel in ["a.txt", "sub/c.txt", "bin.dat", "nope.txt", "../x"] {
        case(&old, &new, "ccm:read-file", json!([p(rel)]), true, rel == "a.txt");
    }
    for arg in [json!([null]), json!([5]), json!([]), json!(["rel.txt"])] {
        case(&old, &new, "ccm:read-file", arg, true, false);
    }
    case(&old, &new, "ccm:log-read", json!([{"path": p("a.txt")}]), true, true);
    case(&old, &new, "ccm:log-read", json!([{"path": p("a.txt"), "from": 0, "bytes": 5}]), true, false);
    case(&old, &new, "ccm:log-read", json!([{"path": p("a.txt"), "from": 99}]), true, false);
    case(&old, &new, "ccm:log-read", json!([{"path": p("a.txt"), "end": 6, "bytes": 3}]), true, false);
    case(&old, &new, "ccm:log-read", json!([{"path": p("nope")}]), true, false);
    case(&old, &new, "ccm:log-read", json!(["x"]), true, false);
    case(&old, &new, "ccm:file-write", json!([{"path": p("a.txt"), "text": "new\n"}]), true, true);
    case(&old, &new, "ccm:file-write", json!([{"path": p("a.txt"), "text": "new\n", "expectedMtime": 1}]), true, false);
    case(&old, &new, "ccm:file-write", json!([{"path": p("bin.dat"), "text": "x"}]), true, false);
    case(&old, &new, "ccm:file-write", json!([{"path": p("a.txt")}]), true, false);
    case(&old, &new, "ccm:file-write", json!([{"path": 5, "text": "x"}]), true, false);
    case(&old, &new, "ccm:file-write", json!([]), true, false);
}

#[test]
fn history_and_notes_answer_like_the_old_ones() {
    let _g = serial();
    let (old, new) = both();
    let p = |rel: &str| format!("<ROOT>/{rel}");
    case(&old, &new, "ccm:lh-list", json!([p("a.txt")]), true, true);
    case(&old, &new, "ccm:lh-list", json!([p("nope")]), true, false);
    case(&old, &new, "ccm:lh-list", json!([null]), true, false);
    case(&old, &new, "ccm:lh-read", json!([{"path": p("a.txt"), "id": "1-ab"}]), true, true);
    case(&old, &new, "ccm:lh-read", json!([{"path": p("a.txt"), "id": 5}]), true, false);
    case(&old, &new, "ccm:lh-read", json!([]), true, false);
    case(&old, &new, "ccm:notes-read", json!([p("")]), true, true);
    case(&old, &new, "ccm:notes-read", json!([null]), true, false);
    case(&old, &new, "ccm:notes-write", json!([{"root": p(""), "text": "remember"}]), true, true);
    case(&old, &new, "ccm:notes-write", json!([{"root": p(""), "text": 5}]), true, false);
    case(&old, &new, "ccm:notes-write", json!([{"root": p(""), "text": "remember", "expectedMtime": 1}]), true, false);
    case(&old, &new, "ccm:notes-write", json!([{"text": "x"}]), true, false);
    let owner = "00000000000000aa";
    case(&old, &new, "ccm:draft-list", json!([{}]), true, false);
    case(&old, &new, "ccm:draft-write", json!([{"path": p("a.txt"), "root": p(""), "owner": owner, "text": "typed", "baseMtime": 1.5, "seq": 1}]), true, false);
    case(&old, &new, "ccm:draft-write", json!([{"path": "/etc/hosts", "root": "/etc", "owner": owner, "text": "x", "baseMtime": 1, "seq": 1}]), true, false);
    case(&old, &new, "ccm:draft-read", json!([{"path": p("nope.txt"), "owner": owner}]), true, false);
    case(&old, &new, "ccm:draft-delete", json!([{"path": p("a.txt"), "owner": owner, "seq": 2}]), true, false);
    case(&old, &new, "ccm:draft-delete", json!([{"path": p("a.txt"), "owner": "../x"}]), true, false);
}

#[test]
fn explorer_and_search_answer_like_the_old_ones() {
    let _g = serial();
    let (old, new) = both();
    let p = |rel: &str| format!("<ROOT>/{rel}");
    case(&old, &new, "ccm:list-dir", json!([{"root": p(""), "dir": p("sub")}]), true, true);
    case(&old, &new, "ccm:list-dir", json!([{"root": p(""), "dir": p("nope")}]), true, false);
    case(&old, &new, "ccm:list-dir", json!([{"root": "/etc", "dir": "/etc"}]), true, false);
    case(&old, &new, "ccm:list-dir", json!([]), true, false);
    case(&old, &new, "ccm:create-entry", json!([{"root": p(""), "parent": p("sub"), "name": "new.txt", "kind": "file"}]), true, true);
    case(&old, &new, "ccm:create-entry", json!([{"root": p(""), "parent": p("sub"), "name": "c.txt", "kind": "file"}]), true, false);
    case(&old, &new, "ccm:create-entry", json!([{"root": p(""), "parent": p("sub"), "name": "..", "kind": "dir"}]), true, false);
    case(&old, &new, "ccm:create-entry", json!([{"root": p(""), "parent": p("sub"), "name": "d", "kind": "folder"}]), true, false);
    case(&old, &new, "ccm:create-entry", json!([{"root": p(""), "parent": p("sub"), "name": 5, "kind": "file"}]), true, false);
    case(&old, &new, "ccm:rename-entry", json!([{"root": p(""), "path": p("a.txt"), "name": "z.txt"}]), true, true);
    case(&old, &new, "ccm:rename-entry", json!([{"root": p(""), "path": p("a.txt"), "name": "b.md"}]), true, false);
    case(&old, &new, "ccm:rename-entry", json!([{"root": p(""), "path": p("nope"), "name": "q"}]), true, false);
    case(&old, &new, "ccm:trash-entry", json!([{"root": p(""), "path": p("a.txt")}]), true, true);
    case(&old, &new, "ccm:trash-entry", json!([{"root": p(""), "path": p("nope")}]), true, false);
    case(&old, &new, "ccm:trash-entry", json!([{"root": "/etc", "path": "/etc/hosts"}]), true, false);
    case(&old, &new, "ccm:search", json!([{"query": {"q": "needle"}, "dir": p("")}]), true, true);
    case(&old, &new, "ccm:search", json!([{"query": {"q": "needle", "regex": true, "word": true}, "dir": p("")}]), true, false);
    case(&old, &new, "ccm:search", json!([{"query": {"q": ""}, "dir": p("")}]), true, false);
    case(&old, &new, "ccm:search", json!([{"query": {"q": "x"}, "dir": p("nope")}]), true, false);
    case(&old, &new, "ccm:search", json!([{"query": "x", "dir": p("")}]), true, false);
    case(&old, &new, "ccm:commands-list", json!([p("")]), true, true);
    case(&old, &new, "ccm:commands-list", json!([null]), true, false);
    case(&old, &new, "ccm:commands-list", json!([p("nope")]), true, false);
}
