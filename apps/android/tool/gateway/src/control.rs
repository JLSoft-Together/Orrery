use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;

use serde_json::{json, Value};

use crate::role::Role;
use crate::server::Gateway;

pub fn serve(g: &Arc<Gateway>, port: u16) {
    let Ok(listener) = TcpListener::bind(("127.0.0.1", port)) else { return };
    let g = Arc::clone(g);
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let g = Arc::clone(&g);
            thread::spawn(move || handle(&g, stream));
        }
    });
}

fn handle(g: &Gateway, stream: TcpStream) {
    let mut out = stream.try_clone().unwrap();
    for line in BufReader::new(stream).lines().map_while(Result::ok) {
        let reply = apply(g, line.trim());
        let _ = writeln!(out, "{reply}");
    }
}

pub fn apply(g: &Gateway, line: &str) -> String {
    let (head, rest) = line.split_once(' ').unwrap_or((line, ""));
    let mut world = g.world.lock().unwrap();
    match head {
        "role" => match Role::parse(rest) {
            Some(role) => {
                world.role = role;
                world.broadcast(json!({"t": "device.role", "role": role.as_str()}));
                format!("role {}", role.as_str())
            }
            None => "bad role".into(),
        },
        "event" => match serde_json::from_str::<Value>(rest) {
            Ok(v) => {
                world.broadcast(v);
                "sent".into()
            }
            Err(e) => format!("bad json {e}"),
        },
        "ask" => {
            let key = rest.to_owned();
            match world.pane_mut(&key) {
                Some(p) => {
                    p.rail = "asked".into();
                    p.reason = Some("permission".into());
                    p.question = Some("Allow the agent to run a command?".into());
                    p.since = crate::world::now_ms();
                    world.push_workspace();
                    world.push_dashboard();
                    format!("asked {key}")
                }
                None => "no pane".into(),
            }
        }
        "settle" => {
            world.settle(rest);
            format!("settled {rest}")
        }
        "snapshot" => {
            world.push_workspace();
            world.push_dashboard();
            "snapshot".into()
        }
        "clip" => {
            world.broadcast(json!({"t": "clip", "text": rest}));
            "clip".into()
        }
        "touch" => {
            let path = if rest.is_empty() { crate::world::ROOT.to_owned() + "/main.dart" } else { rest.to_owned() };
            world.fs_touched.push(path.clone());
            format!("touched {path}")
        }
        "drop" => {
            world.broadcast(json!({"t": "drop"}));
            "dropped".into()
        }
        "restarting" => {
            world.broadcast(json!({"t": "machine.restarting"}));
            "restarting".into()
        }
        "log" => world.log.iter().rev().take(rest.parse().unwrap_or(20)).rev().cloned().collect::<Vec<_>>().join("\n"),
        "clipboard" => format!("{:?}", world.clipboard),
        "status" => format!("role={} sinks={} rev={} devices={}", world.role.as_str(), world.sinks.len(), world.rev, g.devices.lock().unwrap().len()),
        _ => "commands: role <view|chat|full> | event <json> | ask <pane> | settle <pane> | snapshot | clip <text> | touch [path] | drop | restarting | log [n] | clipboard | status".into(),
    }
}
