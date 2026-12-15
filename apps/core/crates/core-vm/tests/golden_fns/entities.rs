use core_vm::entities::{opened_link_id, peer_link_id};
use serde_json::Value;

use super::support::{arg, out, Env, Outcome};

fn pair(args: &[Value], f: fn(&str, &str) -> String) -> Outcome {
    let a: String = match arg(args, 0) {
        Ok(v) => v,
        Err(e) => return Some(Err(e)),
    };
    let b: String = match arg(args, 1) {
        Ok(v) => v,
        Err(e) => return Some(Err(e)),
    };
    out(f(&a, &b))
}

pub fn call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    match f {
        "peerLinkId" => pair(args, peer_link_id),
        "openedLinkId" => pair(args, opened_link_id),
        _ => None,
    }
}
