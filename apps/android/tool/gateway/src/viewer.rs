use serde_json::{json, Value};

use crate::commands::{ask, Session};
use crate::conn::Conn;
use crate::server::Gateway;
use crate::world::{now_ms, World, ROOT};

const FILE: &str = "/work/demo/main.dart";
const CHANGED: [(&str, &str); 3] = [("main.dart", "modified"), ("lib/util.dart", "modified"), ("notes.md", "untracked")];

fn denied(conn: &mut Conn, id: &Value) -> bool {
    conn.fail(id, "denied");
    true
}

fn big_diff() -> String {
    let mut s = String::from("diff --git a/main.dart b/main.dart\n--- a/main.dart\n+++ b/main.dart\n");
    for h in 0..20 {
        let start = h * 40 + 1;
        s.push_str(&format!("@@ -{start},30 +{start},32 @@ class Widget{h}\n"));
        for i in 0..30 {
            let n = start + i;
            if i % 7 == 3 {
                s.push_str(&format!("-  final value{n} = compute(old, {n}); // removed line number {n} with a longer tail to wrap\n"));
                s.push_str(&format!("+  final value{n} = compute(next, {n}, extra: true); // added line number {n}\n"));
            } else {
                s.push_str(&format!("   print(\"context line {n} of the file with some text to fill the row width\");\n"));
            }
        }
        s.push_str(&format!("+  // added block {h}\n+  void added{h}() {{}}\n"));
    }
    s
}

fn status(world: &World) -> Value {
    let entries: Vec<Value> = CHANGED
        .iter()
        .map(|(path, kind)| {
            let staged = world.staged.iter().any(|s| s == path);
            let (x, y) = match (*kind, staged) {
                ("untracked", _) => ("?", "?"),
                (_, true) => ("M", "."),
                _ => (".", "M"),
            };
            json!({"path": path, "x": x, "y": y, "kind": kind, "added": 12, "removed": 3})
        })
        .collect();
    json!({"ok": true, "root": ROOT, "branch": "main", "upstream": "origin/main", "ahead": 2, "behind": 0, "truncated": false, "entries": entries})
}

fn commit_json(hash: &str, subject: &str, refs: &str, time: u64) -> Value {
    json!({"hash": hash, "parents": ["0000000000000000"], "author": "Dev", "time": time, "refs": refs, "subject": subject})
}

fn refs(world: &World) -> Value {
    let local: Vec<Value> = world
        .branches
        .iter()
        .map(|b| json!({"ref": format!("refs/heads/{b}"), "name": b, "upstream": format!("origin/{b}"), "ahead": if b == "main" { 2 } else { 0 }, "behind": if b == "main" { 0 } else { 1 }}))
        .collect();
    json!({"ok": true, "head": {"branch": "main"}, "local": local,
        "remotes": [{"name": "origin", "refs": [{"ref": "refs/remotes/origin/main", "name": "origin/main"}]}],
        "tags": [{"ref": "refs/tags/v1.0", "name": "v1.0"}]})
}

fn log_page(world: &World) -> Value {
    let now = now_ms() / 1000;
    let commits: Vec<Value> = world
        .commits
        .iter()
        .enumerate()
        .map(|(i, (hash, subject))| commit_json(hash, subject, if i == 0 { "HEAD -> main, origin/main" } else { "" }, now - 3600 * (i as u64 + 1)))
        .collect();
    json!({"ok": true, "commits": commits, "more": false})
}

pub fn confirmed(world: &mut World, kind: &str, arg: &Value) {
    match kind {
        "git.discard" => {
            let path = arg["path"].as_str().unwrap_or("").to_owned();
            world.staged.retain(|s| *s != path);
        }
        "git.commit" => {
            world.staged.clear();
            world.commits.insert(0, ("d4e5f60718293041aa".into(), arg["message"].as_str().unwrap_or("amend").to_owned()));
        }
        "branch.delete" => {
            let name = arg["ref"].as_str().unwrap_or("").trim_start_matches("refs/heads/").to_owned();
            world.branches.retain(|b| *b != name);
        }
        _ => {}
    }
}

pub fn holds_secret(kind: &str, arg: &Value) -> bool {
    let field = match kind {
        "branch.push" => "ref",
        "git.commit" => "message",
        _ => return false,
    };
    arg["_held"] != true && arg[field].as_str().is_some_and(|s| s.contains("leak"))
}

pub fn ask_secret(conn: &mut Conn, session: &mut Session, id: &Value, kind: &str, mut arg: Value) {
    arg["_held"] = json!(true);
    let ok = if kind == "branch.push" { "Push anyway" } else { "Commit anyway" };
    ask(conn, session, id, kind, arg, "1 possible secret", "app.env:1 (GitHub token)", ok, "Cancel");
}

pub fn write_allowed(base: Option<u64>, mtime: u64, path: &str, touched: &mut Vec<String>) -> bool {
    let was_touched = touched.iter().any(|p| p == path);
    touched.retain(|p| p != path);
    !was_touched && base == Some(mtime)
}

pub fn run(conn: &mut Conn, g: &Gateway, session: &mut Session, command: &Value) -> bool {
    let id = &command["id"];
    let t = command["t"].as_str().unwrap_or("");
    match t {
        "fs.list" => {
            if command["root"] != ROOT {
                return denied(conn, id);
            }
            conn.data(id, json!([
                {"name": "lib", "path": "/work/demo/lib", "directory": true, "outOfRoot": false},
                {"name": "main.dart", "path": FILE, "directory": false, "outOfRoot": false},
                {"name": "pubspec.yaml", "path": "/work/demo/pubspec.yaml", "directory": false, "outOfRoot": false},
            ]));
        }
        "fs.files" => conn.data(id, json!({"files": ["lib/util.dart", "lib/app/home.dart", "main.dart", "pubspec.yaml"], "truncated": false})),
        "fs.read" => {
            if command["path"] != FILE {
                return denied(conn, id);
            }
            conn.data(id, json!({"kind": "text", "path": FILE, "size": session.fs_text.len(), "mtimeMs": session.fs_mtime, "text": session.fs_text, "lang": "dart"}));
        }
        "fs.write" => {
            if command["path"] != FILE {
                return denied(conn, id);
            }
            let allowed = {
                let mut world = g.world.lock().unwrap();
                write_allowed(command["base"].as_u64(), session.fs_mtime, FILE, &mut world.fs_touched)
            };
            if !allowed {
                conn.data(id, json!({"ok": false, "error": "conflict"}));
                return true;
            }
            session.fs_text = command["text"].as_str().unwrap_or("").to_owned();
            session.fs_mtime += 1000;
            conn.data(id, json!({"ok": true, "path": FILE, "mtimeMs": session.fs_mtime, "size": session.fs_text.len()}));
            if session.fs_watching {
                conn.json(&json!({"t": "fs.changed", "root": ROOT, "paths": [FILE]}));
            }
        }
        "fs.watch" => {
            session.fs_watching = true;
            conn.data(id, json!(true));
        }
        "fs.unwatch" => {
            session.fs_watching = false;
            conn.data(id, json!(false));
        }
        "git.diff" => conn.data(id, json!({"ok": true, "text": big_diff()})),
        "git.watch" | "git.unwatch" | "run.watch" | "run.unwatch" => conn.data(id, json!(true)),
        "git.status" => conn.data(id, status(&g.world.lock().unwrap())),
        "git.stage" | "git.unstage" => {
            let paths: Vec<String> = command["paths"].as_array().map(|a| a.iter().filter_map(|p| p.as_str().map(str::to_owned)).collect()).unwrap_or_default();
            {
                let mut world = g.world.lock().unwrap();
                for p in paths {
                    world.staged.retain(|s| *s != p);
                    if t == "git.stage" {
                        world.staged.push(p);
                    }
                }
            }
            conn.data(id, json!({"ok": true}));
            conn.json(&json!({"t": "git.changed", "root": ROOT}));
        }
        "git.commit" => {
            if command["amend"] == true {
                ask(conn, session, id, "git.commit", command.clone(), "Amend the last commit?", "This rewrites the previous commit.", "Amend", "Cancel");
            } else if holds_secret("git.commit", command) {
                ask_secret(conn, session, id, "git.commit", command.clone());
            } else {
                let mut world = g.world.lock().unwrap();
                confirmed(&mut world, "git.commit", command);
                drop(world);
                conn.data(id, json!({"ok": true, "hash": "d4e5f60718293041aa"}));
                conn.json(&json!({"t": "git.changed", "root": ROOT}));
            }
        }
        "git.discard" => ask(conn, session, id, "git.discard", command.clone(), "Discard changes?", "The changes in this file are lost.", "Discard", "Keep"),
        "log.refs" => conn.data(id, refs(&g.world.lock().unwrap())),
        "log.page" => conn.data(id, log_page(&g.world.lock().unwrap())),
        "log.commit" => conn.data(id, json!({"ok": true, "hash": command["hash"], "author": "Dev", "message": "Add login screen\n\nWires the new login form to the auth repository.", "authorTime": now_ms() / 1000 - 3600,
            "files": [{"path": "lib/login.dart", "kind": "added", "added": 80, "removed": 0, "binary": false}, {"path": "main.dart", "kind": "modified", "added": 6, "removed": 2, "binary": false}]})),
        "log.diff" => conn.data(id, json!({"ok": true, "text": big_diff().lines().take(40).collect::<Vec<_>>().join("\n")})),
        "branch.create" | "branch.update" | "branch.fetch" => {
            if t == "branch.create" {
                if let Some(name) = command["name"].as_str() {
                    g.world.lock().unwrap().branches.push(name.to_owned());
                }
            }
            conn.data(id, json!({"ok": true}));
        }
        "branch.delete" => ask(conn, session, id, "branch.delete", command.clone(), "Delete branch?", "The branch is removed.", "Delete", "Keep"),
        "branch.push" => ask(conn, session, id, "branch.push", command.clone(), "Push branch?", "Pushes to origin.", "Push", "Cancel"),
        "branch.push-preview" => {
            let world = g.world.lock().unwrap();
            conn.data(id, json!({"ok": true, "local": "main", "remote": "origin", "branch": "main", "exists": true, "hasUpstream": true,
                "commits": [commit_json(&world.commits[0].0, &world.commits[0].1, "", now_ms() / 1000)], "more": false}));
        }
        _ => return run_pane(conn, g, session, command),
    }
    true
}

fn run_line(n: usize, text: &str, level: &str) -> Value {
    json!({"n": n, "stream": "app", "text": text, "level": level})
}

fn run_pane(conn: &mut Conn, g: &Gateway, _session: &mut Session, command: &Value) -> bool {
    let id = &command["id"];
    let t = command["t"].as_str().unwrap_or("");
    match t {
        "run.configs" => conn.data(id, json!([{"id": "debug", "name": "Debug app", "type": "flutter"}, {"id": "release", "name": "Release build", "type": "flutter"}, {"id": "tests", "name": "Unit tests", "type": "custom"}])),
        "run.devices" => conn.data(id, json!([{"id": "R58M12345AB", "name": "Galaxy Test", "state": "ready"}, {"id": "emulator-5554", "name": "Pixel 8 emu", "state": "ready"}])),
        "run.sessions" => conn.data(id, Value::Array(g.world.lock().unwrap().runs.clone())),
        "run.start" => {
            let now = now_ms();
            let sid = format!("run{}", now % 100_000);
            let cfg = command["configId"].as_str().unwrap_or("debug").to_owned();
            let session = |state: &str, progress: &str| json!({"id": sid, "configName": cfg, "state": state, "cwd": ROOT, "deviceName": "Galaxy Test", "progress": progress});
            {
                let mut world = g.world.lock().unwrap();
                world.runs.insert(0, session("building", "Gradle assembleDebug"));
                world.run_lines.clear();
                world.run_lines.push(run_line(1, "Launching lib/main.dart on Galaxy Test in debug mode...", "info"));
                world.run_lines.push(run_line(2, "Running Gradle task 'assembleDebug'...", "info"));
                world.run_lines.push(run_line(3, "E/flutter ( 4242): [ERROR:flutter/runtime/dart_vm_initializer.cc] Unhandled Exception: Bad state", "error"));
                world.run_lines.push(run_line(4, "#0      main (package:demo/main.dart:12:3)", "error"));
                world.delayed.push((now + 1500, json!({"t": "run.event", "event": {"type": "session", "session": session("installing", "Installing APK")}})));
                world.delayed.push((now + 3000, json!({"t": "run.event", "event": {"type": "session", "session": session("running", "")}})));
                world.delayed.push((now + 3100, json!({"t": "run.event", "event": {"type": "log", "sessionId": sid, "lines": [{"text": "Syncing files to device Galaxy Test...", "level": "info", "stream": "app"}]}})));
            }
            conn.data(id, json!({"ok": true, "sessionId": sid}));
            let world = g.world.lock().unwrap();
            conn.json(&json!({"t": "run.event", "event": {"type": "session", "session": world.runs[0].clone()}}));
        }
        "run.stop" | "run.reload" => {
            let sid = command["sessionId"].clone();
            {
                let mut world = g.world.lock().unwrap();
                if t == "run.stop" {
                    if let Some(run) = world.runs.iter_mut().find(|r| r["id"] == sid) {
                        run["state"] = json!("stopped");
                    }
                }
            }
            conn.data(id, json!({"ok": true}));
            if t == "run.stop" {
                let world = g.world.lock().unwrap();
                if let Some(run) = world.runs.iter().find(|r| r["id"] == sid) {
                    conn.json(&json!({"t": "run.event", "event": {"type": "session", "session": run.clone()}}));
                }
            }
        }
        "run.log" => {
            let world = g.world.lock().unwrap();
            let since = command["since"].as_u64().unwrap_or(0) as usize;
            let lines: Vec<Value> = world.run_lines.iter().filter(|l| l["n"].as_u64().unwrap_or(0) as usize > since).cloned().collect();
            conn.data(id, json!({"known": true, "lines": lines, "last": world.run_lines.len(), "gap": false, "more": false}));
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_leaky_push_or_commit_is_held_once() {
        assert!(holds_secret("branch.push", &json!({"ref": "refs/heads/leak"})));
        assert!(holds_secret("git.commit", &json!({"message": "leak key"})));
        assert!(!holds_secret("branch.push", &json!({"ref": "refs/heads/leak", "_held": true})));
        assert!(!holds_secret("branch.push", &json!({"ref": "refs/heads/main"})));
        assert!(!holds_secret("branch.delete", &json!({"ref": "refs/heads/leak"})));
    }

    #[test]
    fn write_conflicts_on_stale_base_or_touched_path() {
        let mut touched: Vec<String> = Vec::new();
        assert!(write_allowed(Some(1000), 1000, "/a", &mut touched));
        assert!(!write_allowed(Some(999), 1000, "/a", &mut touched));
        assert!(!write_allowed(None, 1000, "/a", &mut touched));
        touched.push("/b".into());
        assert!(write_allowed(Some(1000), 1000, "/a", &mut touched));
        assert!(!write_allowed(Some(1000), 1000, "/b", &mut touched));
        assert!(touched.is_empty());
        assert!(write_allowed(Some(1000), 1000, "/b", &mut touched));
    }
}
