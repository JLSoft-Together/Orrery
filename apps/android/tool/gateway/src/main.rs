mod commands;
mod conn;
mod control;
mod danger;
mod data;
mod extra;
mod role;
mod server;
mod state;
mod viewer;
mod world;

use std::io::Write;
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use serde_json::json;

use role::Role;
use server::Gateway;
use world::{World, TINY_JPEG};

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let port: u16 = flag(&args, "--port").and_then(|p| p.parse().ok()).unwrap_or(47811);
    let control_port: u16 = flag(&args, "--control").and_then(|p| p.parse().ok()).unwrap_or(47812);
    let exp_in: i64 = flag(&args, "--exp").and_then(|p| p.parse().ok()).unwrap_or(3600);
    let role = flag(&args, "--role").and_then(|r| Role::parse(&r)).unwrap_or(Role::Full);
    let jpeg = flag(&args, "--jpeg").and_then(|p| std::fs::read(p).ok()).unwrap_or_else(|| TINY_JPEG.to_vec());
    let state = flag(&args, "--state").map(std::path::PathBuf::from);
    let gateway = Gateway::new(exp_in, World::new(role, jpeg), state);
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("bind");
    gateway.serve(listener);
    control::serve(&gateway, control_port);
    thread::sleep(Duration::from_millis(50));
    let info = json!({"qr": gateway.qr(), "port": *gateway.port.lock().unwrap(), "control": control_port, "machine": gateway.machine_id, "role": role.as_str()});
    println!("{info}");
    let _ = std::io::stdout().flush();
    loop {
        thread::sleep(Duration::from_secs(3600));
    }
}
