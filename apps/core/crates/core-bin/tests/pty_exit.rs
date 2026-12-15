mod common;

use common::*;
use serde_json::json;
use std::time::{Duration, Instant};

const PARENT: &str = "const {spawn}=require('child_process');const g=spawn(process.execPath,['-e','setInterval(()=>{},1000)'],{detached:process.platform==='win32',stdio:'ignore'});g.unref();process.stdout.write('grandchild:'+g.pid+';\\n');setInterval(()=>{},1000)";

fn spawn_pane(core: &mut Core, c: &mut Client, id: &str, cwd: &str) -> (u64, u64) {
    c.send(json!({ "t": "spawn", "preset": "shell", "cols": 100, "rows": 30, "cwd": cwd }));
    let req = core.next(|m| m["t"] == "resolve", 5_000);
    core.resolved(&req["rid"], id, &node(), &["-e", PARENT], cwd);
    let pid = c.text("ready")["pid"].as_u64().unwrap();
    let g = c.until(10_000, |c| {
        let s = c.out_str();
        let i = s.find("grandchild:")?;
        let rest = &s[i + 11..];
        rest[..rest.find(';')?].parse::<u64>().ok()
    });
    core.next(|m| m["t"] == "spawned" && m["id"] == id, 5_000);
    (pid, g)
}

fn all_dead(pids: &[u64]) -> bool {
    let gone = pids.iter().all(|p| wait_dead(*p, 5_000));
    if !gone {
        for p in pids {
            kill_pid(*p);
        }
    }
    gone
}

#[test]
fn stdin_eof_closes_all_sessions() {
    let mut core = Core::start();
    let cwd = temp_dir("eof-all");
    let mut a = Client::connect(core.port);
    let mut b = Client::connect(core.port);
    let (pa, ga) = spawn_pane(&mut core, &mut a, "6f1c1d2e-0000-4000-8000-0000000000e1", &cwd);
    let (pb, gb) = spawn_pane(&mut core, &mut b, "6f1c1d2e-0000-4000-8000-0000000000e2", &cwd);
    core.close_stdin();
    assert_eq!(core.wait_exit(5_000).code(), Some(0));
    assert!(all_dead(&[pa, ga, pb, gb]), "a pane or grandchild survived stdin EOF");
}

#[test]
fn stop_then_eof_exits_now() {
    let mut core = Core::start();
    let cwd = temp_dir("stop-eof");
    let mut c = Client::connect(core.port);
    let (pid, g) = spawn_pane(&mut core, &mut c, "6f1c1d2e-0000-4000-8000-0000000000e3", &cwd);
    let start = Instant::now();
    core.send(json!({ "t": "shutdown" }));
    core.close_stdin();
    assert_eq!(core.wait_exit(3_000).code(), Some(0));
    assert!(start.elapsed() < Duration::from_secs(3));
    assert!(all_dead(&[pid, g]));
}

#[cfg(unix)]
#[test]
fn no_orphan_after_host_kill() {
    let (reader, writer) = std::io::pipe().unwrap();
    let host_end = writer.try_clone().unwrap();
    let mut host = std::process::Command::new("/bin/sh").args(["-c", "sleep 60"]).stdout(host_end).spawn().unwrap();
    let mut core = Core::start_with(reader.into(), Some(Box::new(writer)));
    let cwd = temp_dir("host-kill");
    let mut c = Client::connect(core.port);
    let (pid, g) = spawn_pane(&mut core, &mut c, "6f1c1d2e-0000-4000-8000-0000000000e4", &cwd);
    core.close_stdin();
    assert!(pid_alive(pid) && pid_alive(g), "the host still holds the pipe");
    host.kill().unwrap();
    let _ = host.wait();
    assert_eq!(core.wait_exit(5_000).code(), Some(0));
    assert!(all_dead(&[pid, g]), "pane {pid} or grandchild {g} outlived the killed host");
}
