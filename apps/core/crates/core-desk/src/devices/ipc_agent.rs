use super::agent::{Origin, CHANNEL};
use super::ipc::{denied, invalid, is_id, MODULE};
use super::manager::DeviceManager;
use crate::{arg, Desk, DeskError};
use serde_json::{json, Value};
use std::sync::Arc;

pub const ALLOW: &str = "ccm:dev-agent-input";
pub const INPUT: &str = "ccm:dev-input";
pub const TAP_NODE: &str = "ccm:dev-tap-node";
pub const SCREEN: &str = "ccm:dev-screen";
pub const CLIP_GET: &str = "ccm:dev-clipboard-get";
pub const CLIP_SET: &str = "ccm:dev-clipboard-set";
pub const CHANNELS: [&str; 7] = [ALLOW, INPUT, TAP_NODE, SCREEN, CLIP_GET, CLIP_SET, CHANNEL];

fn on_id<F>(desk: &mut Desk, m: &Arc<DeviceManager>, channel: &str, f: F)
where
    F: Fn(&DeviceManager, &str, &[Value]) -> Value + Send + Sync + 'static,
{
    let m = m.clone();
    desk.on(MODULE, channel, move |_, args| {
        Ok::<Value, DeskError>(match arg(args, 0).as_str().filter(|_| is_id(arg(args, 0))) {
            Some(id) => f(&m, id, args),
            None => denied(),
        })
    });
}

pub fn register(desk: &mut Desk, m: &Arc<DeviceManager>) {
    let me = m.clone();
    desk.on(MODULE, ALLOW, move |_, args| Ok::<Value, DeskError>(arg(args, 0).as_bool().map(|b| me.set_agent_input(b)).unwrap_or_else(denied)));
    on_id(desk, m, INPUT, |m, id, args| match arg(args, 1)["type"].as_str() {
        Some("tap" | "long_press" | "swipe" | "key" | "text") => m.act(Origin::Owner, id, arg(args, 1)),
        _ => invalid(),
    });
    on_id(desk, m, TAP_NODE, |m, id, args| m.act(Origin::Owner, id, &json!({"type": "tap_node", "node": arg(args, 1), "long": arg(args, 2) == &json!(true)})));
    on_id(desk, m, SCREEN, |m, id, args| arg(args, 1).as_bool().map(|on| m.screen(Origin::Owner, id, on)).unwrap_or_else(invalid));
    on_id(desk, m, CLIP_GET, |m, id, _| m.clip_read(Origin::Owner, id));
    on_id(desk, m, CLIP_SET, |m, id, args| m.clip_write(Origin::Owner, id, arg(args, 1), arg(args, 2) == &json!(true)));
    let me = m.clone();
    desk.on(MODULE, CHANNEL, move |_, args| Ok::<Value, DeskError>(me.agent_op(arg(args, 0))));
}
