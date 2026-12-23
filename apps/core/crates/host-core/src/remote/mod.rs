mod api;
mod access_log;
mod apk_relay;
mod alerts;
pub mod awake;
mod cf_api;
mod chat;
pub mod chat_src;
mod cf_http;
mod check;
mod config;
mod confirm;
mod ctx;
mod danger;
mod dashboard;
mod dashboard_msg;
mod dashboard_ping;
mod device_info;
mod devices;
mod devices_push;
mod fcm;
mod fit;
mod fcm_files;
mod fcm_jwt;
mod guard;
mod guard_hooks;
mod guard_ip;
mod guard_ops;
mod guest;
mod guest_filter;
mod guest_link;
mod guest_ops;
pub mod host;
mod install;
mod install_http;
mod install_ops;
mod install_page;
mod install_pair;
mod install_release;
mod install_tickets;
pub(crate) mod keys;
mod lan;
mod loopback;
mod limits;
mod liveness;
mod link;
mod mdns;
mod pair;
mod pair_meta;
mod pair_ops;
pub mod pane_link;
mod patch;
mod phone_pty;
mod push;
mod renew;
mod push_setup;
mod push_watch;
pub(crate) mod push_content;
mod push_seal;
mod push_web;
mod phone_ws;
pub mod pty_bridge;
mod pty_vt;
mod rebind;
pub mod scope;
mod relay;
mod relay_setup;
mod revoke;
mod role;
mod role_gate;
pub(crate) mod secret_gate;
mod session;
mod status;
mod text;
mod viewer;
mod viewer_events;
mod viewer_map;
mod webpush;
mod webpush_send;
mod workspace;

#[cfg(test)]
mod test_util;
#[cfg(test)]
mod pair_tests;
#[cfg(test)]
mod pair_relay_tests;
#[cfg(test)]
mod session_tests;
#[cfg(test)]
mod relay_tests;
#[cfg(test)]
mod liveness_tests;
#[cfg(test)]
mod unit_tests;
#[cfg(test)]
mod device_info_tests;
#[cfg(test)]
mod renew_tests;
#[cfg(test)]
mod ws_tests;
#[cfg(test)]
mod danger_tests;
#[cfg(test)]
mod chat_tests;
#[cfg(test)]
mod viewer_tests;
#[cfg(test)]
mod viewer_guard_tests;
#[cfg(test)]
mod secret_gate_tests;
#[cfg(test)]
mod secret_gate_more_tests;
#[cfg(test)]
mod pty_tests;
#[cfg(test)]
mod pty_snapshot_tests;
#[cfg(test)]
mod push_tests;
#[cfg(test)]
mod fcm_tests;
#[cfg(test)]
mod push_setup_tests;
#[cfg(test)]
mod push_watch_tests;
#[cfg(test)]
mod relay_setup_tests;
#[cfg(test)]
mod guard_tests;
#[cfg(test)]
mod access_log_tests;
#[cfg(test)]
mod webpush_tests;
#[cfg(test)]
mod push_web_tests;
#[cfg(test)]
mod push_desk_tests;
#[cfg(test)]
mod push_content_tests;
#[cfg(test)]
mod push_seal_tests;
#[cfg(test)]
mod webpush_live_tests;
#[cfg(test)]
mod fit_tests;
#[cfg(test)]
mod install_tests;
#[cfg(test)]
mod install_page_tests;
#[cfg(test)]
mod pair_via_tests;
#[cfg(test)]
mod revoke_tests;
#[cfg(test)]
mod role_tests;
#[cfg(test)]
mod guest_tests;

use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};
use tokio::runtime::Runtime;
use tokio::sync::watch;

pub use ctx::{Asked, Control, Host, PtyEndpoint, Welcome};
#[cfg(test)]
pub use push::menu_of as push_menu_of;
pub use viewer_events::VEvent;

use config::{now_secs, port_override, Config};
use ctx::Ctx;
use devices::Devices;
use keys::Keys;
use crate::sync::lock;
use keys::KeyStore;

pub const CHANGED: &str = "ccm:remote-changed";
pub const MAX_SUMMARY: usize = 1 << 20;
pub const CHANNELS: [&str; 31] = [
    "ccm:remote-publish",
    "ccm:remote-status",
    "ccm:remote-enable",
    "ccm:remote-pair-start",
    "ccm:remote-pair-cancel",
    "ccm:remote-revoke",
    "ccm:remote-revoke-all",
    "ccm:remote-device-rename",
    "ccm:remote-device-role",
    "ccm:remote-keep-awake",
    "ccm:remote-relay-status",
    "ccm:remote-relay-token",
    "ccm:remote-relay-deploy",
    "ccm:remote-relay-remove",
    "ccm:remote-relay-quick",
    "ccm:remote-relay-cancel",
    "ccm:remote-relay-clipboard",
    "ccm:remote-push-status",
    "ccm:remote-push-setup",
    "ccm:remote-push-test",
    "ccm:remote-push-remove",
    "ccm:remote-push-device",
    "ccm:remote-guard",
    "ccm:remote-guest",
    "ccm:remote-install",
    "ccm:remote-check",
    "ccm:remote-revoke-undo",
    "ccm:remote-send-pane",
    "ccm:remote-offer-apk",
    "ccm:remote-clip-send",
    "ccm:remote-push-clash",
];
pub const RELAY_PROGRESS: &str = "ccm:remote-relay-progress";

const SWEEP_EVERY: Duration = Duration::from_secs(3600);
const DRAIN: Duration = Duration::from_millis(400);

#[derive(Default, Clone)]
pub struct Options {
    pub addrs: Option<Vec<Ipv4Addr>>,
    pub port: Option<u16>,
    pub mdns: bool,
    pub name: Option<String>,
}

struct Running {
    rt: Runtime,
    stop: watch::Sender<bool>,
}

pub struct Remote {
    host: Arc<dyn Host>,
    secrets: Box<dyn KeyStore>,
    dir: PathBuf,
    opts: Options,
    ctx: Mutex<Option<Arc<Ctx>>>,
    running: Mutex<Option<Running>>,
    error: Mutex<Option<&'static str>>,
    setup: relay_setup::Setup,
}

async fn sweep(ctx: Arc<Ctx>, mut stop: watch::Receiver<bool>) {
    loop {
        ctx.sweep(now_secs());
        tokio::select! {
            _ = tokio::time::sleep(SWEEP_EVERY) => {}
            _ = stop.changed() => break,
        }
    }
}

impl Remote {
    pub fn new(host: Arc<dyn Host>, secrets: Box<dyn KeyStore>, dir: PathBuf, opts: Options) -> Remote {
        Remote { host, secrets, dir, opts, ctx: Mutex::new(None), running: Mutex::new(None), error: Mutex::new(None), setup: relay_setup::Setup::default() }
    }

    fn ctx(&self) -> Result<Arc<Ctx>, &'static str> {
        let mut slot = lock(&self.ctx);
        if let Some(c) = slot.as_ref() {
            return Ok(c.clone());
        }
        let keys = Keys::load_or_create(self.secrets.as_ref()).ok_or("keyring")?;
        let name = self.opts.name.clone().unwrap_or_else(config::machine_name);
        let c = Arc::new(Ctx::new(self.host.clone(), self.dir.clone(), keys, name));
        c.fcm.set_account(self.saved_account());
        c.webpush.set_vapid(webpush::Vapid::load_or_create(self.secrets.as_ref()));
        *slot = Some(c.clone());
        Ok(c)
    }

    pub fn wants_on(&self) -> bool {
        std::fs::read_to_string(Config::path(&self.dir)).ok().and_then(|t| serde_json::from_str::<Config>(&t).ok()).is_some_and(|c| c.enabled)
    }

    pub fn status(&self) -> Value {
        let mut out = match lock(&self.ctx).clone() {
            Some(c) => c.status(),
            None => {
                let cfg = Config::load(&self.dir);
                let name = self.opts.name.clone().unwrap_or_else(config::machine_name);
                let shape = status::Shape { running: false, port: cfg.port, addresses: Vec::new(), relay: "off", pairing: None, pair_ended: None, name: &name };
                shape.json(&cfg, Devices::load(&self.dir).list(), &[])
            }
        };
        if let Some(e) = *lock(&self.error) {
            out["error"] = Value::from(e);
        } else if out.get("error").is_none() {
            out["error"] = Value::Null;
        }
        out
    }

    #[cfg(test)]
    pub fn bound(&self) -> Vec<SocketAddr> {
        lock(&self.ctx).as_ref().map(|c| c.lan()).unwrap_or_default()
    }

    fn set_error(&self, e: Option<&'static str>) {
        *lock(&self.error) = e;
    }

}

pub fn dispatch_with(core: &crate::HostCore, channel: &str, args: &[Value], progress: &dyn Fn(&str)) -> Result<Value, String> {
    core.remote().ok_or("remote unavailable")?.call_with(channel, args, progress)
}

pub fn handles(channel: &str) -> bool {
    CHANNELS.contains(&channel)
}
