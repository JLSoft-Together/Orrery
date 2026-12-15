use std::collections::HashMap;
use std::sync::{Arc, OnceLock, Weak};
use std::time::Duration;

use serde_json::{json, Value};
use term_core::client::{request, AttachMode, ClientEvent, Endpoint, Launch, LaunchOpts, PtyClient, SpawnSpec};
use tokio::runtime::Runtime;

use crate::core::HostCore;

const OWNERS_TIMEOUT: Duration = Duration::from_secs(3);
const MAX_OWNER_PIDS: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TermOpen {
    Attach { id: String, view: bool },
    Shell { cwd: Option<String> },
    Agent { preset: String, cwd: Option<String>, model: Option<String> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TermEvent {
    Ready { id: String, pid: u32, cwd: String, replay: bool },
    Data(Vec<u8>),
    Exit { code: i64 },
    Gone,
    Error(String),
    Closed,
}

pub type TermSink = Arc<dyn Fn(TermEvent) + Send + Sync>;

pub struct TermHub {
    core: Weak<HostCore>,
    rt: OnceLock<Option<Runtime>>,
}

pub struct TermPane {
    client: PtyClient,
}

impl TermOpen {
    pub fn launch(&self) -> Option<Launch> {
        match self {
            TermOpen::Attach { id, view } if !id.is_empty() => Some(Launch::Attach { id: id.clone(), mode: if *view { AttachMode::View } else { AttachMode::Own } }),
            TermOpen::Attach { .. } => None,
            TermOpen::Shell { cwd } => Some(Launch::Spawn(Box::new(SpawnSpec { cwd: cwd.clone(), integrate: Some(true), ..SpawnSpec::shell() }))),
            TermOpen::Agent { preset, cwd, model } => {
                if preset != "claude" && preset != "codex" {
                    return None;
                }
                let launch = model.clone().filter(|m| !m.is_empty()).map(|m| LaunchOpts { model: Some(m), ..LaunchOpts::default() });
                Some(Launch::Spawn(Box::new(SpawnSpec { preset: preset.clone(), cwd: cwd.clone(), shim: Some(true), launch, ..SpawnSpec::default() })))
            }
        }
    }
}

pub fn map_event(ev: ClientEvent) -> Option<TermEvent> {
    Some(match ev {
        ClientEvent::Ready { id, pid, cwd, replay, .. } => TermEvent::Ready { id, pid, cwd, replay },
        ClientEvent::Data(chunk) => TermEvent::Data(chunk.as_slice().to_vec()),
        ClientEvent::Exit { code } => TermEvent::Exit { code },
        ClientEvent::Gone => TermEvent::Gone,
        ClientEvent::Error { message } => TermEvent::Error(message),
        ClientEvent::Disconnected { .. } => TermEvent::Closed,
        _ => return None,
    })
}

pub fn owners_of(reply: &Value) -> HashMap<u32, String> {
    let mut out = HashMap::new();
    if reply.get("t").and_then(Value::as_str) != Some("owners") {
        return out;
    }
    let Some(map) = reply.get("owners").and_then(Value::as_object) else { return out };
    for (pid, id) in map {
        if let (Ok(pid), Some(id)) = (pid.parse::<u32>(), id.as_str()) {
            out.insert(pid, id.to_owned());
        }
    }
    out
}

impl TermHub {
    pub fn new(core: Weak<HostCore>) -> TermHub {
        TermHub { core, rt: OnceLock::new() }
    }

    fn rt(&self) -> Result<&Runtime, String> {
        self.rt
            .get_or_init(|| tokio::runtime::Builder::new_multi_thread().worker_threads(2).thread_name("term-hub").enable_all().build().ok())
            .as_ref()
            .ok_or_else(|| "term hub runtime".to_owned())
    }

    fn endpoint(&self) -> Result<Endpoint, String> {
        let core = self.core.upgrade().ok_or("core stopped")?;
        let ep = core.pty.endpoint()?;
        Ok(Endpoint { url: ep.url, protocol: ep.protocol })
    }

    pub fn open(&self, what: &TermOpen, cols: u16, rows: u16, sink: TermSink) -> Result<TermPane, String> {
        let launch = what.launch().ok_or("bad launch")?;
        let endpoint = self.endpoint()?;
        let rt = self.rt()?;
        let (client, mut events) = PtyClient::connect(rt.handle(), endpoint, launch, cols.max(2), rows.max(1));
        rt.spawn(async move {
            while let Some(ev) = events.recv().await {
                if let Some(out) = map_event(ev) {
                    let last = matches!(out, TermEvent::Gone | TermEvent::Closed);
                    sink(out);
                    if last {
                        break;
                    }
                }
            }
        });
        Ok(TermPane { client })
    }

    pub fn owners(&self, pids: &[u32]) -> HashMap<u32, String> {
        let pids: Vec<u32> = pids.iter().copied().filter(|p| *p > 0).take(MAX_OWNER_PIDS).collect();
        if pids.is_empty() {
            return HashMap::new();
        }
        let (Ok(endpoint), Ok(rt)) = (self.endpoint(), self.rt()) else { return HashMap::new() };
        rt.block_on(request(&endpoint, json!({ "t": "owners", "pids": pids }), OWNERS_TIMEOUT)).map(|v| owners_of(&v)).unwrap_or_default()
    }
}

impl Drop for TermHub {
    fn drop(&mut self) {
        if let Some(Some(rt)) = self.rt.take() {
            rt.shutdown_background();
        }
    }
}

impl TermPane {
    pub fn input(&self, data: &[u8]) -> bool {
        self.client.input(data)
    }

    pub fn resize(&self, cols: u16, rows: u16) {
        self.client.resize(cols.max(2), rows.max(1));
    }

    pub fn detach(&self) {
        self.client.detach();
    }

    pub fn kill(&self) {
        self.client.kill();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launches_map_to_hub_messages() {
        let Some(Launch::Attach { id, mode }) = (TermOpen::Attach { id: "p1".into(), view: true }).launch() else { panic!() };
        assert_eq!((id.as_str(), mode), ("p1", AttachMode::View));
        assert!((TermOpen::Attach { id: String::new(), view: false }).launch().is_none());
        let Some(Launch::Spawn(spec)) = (TermOpen::Shell { cwd: Some("/tmp".into()) }).launch() else { panic!() };
        assert_eq!((spec.preset.as_str(), spec.cwd.as_deref()), ("shell", Some("/tmp")));
        let Some(Launch::Spawn(spec)) = (TermOpen::Agent { preset: "claude".into(), cwd: None, model: Some("opus".into()) }).launch() else { panic!() };
        assert_eq!(spec.launch.and_then(|l| l.model).as_deref(), Some("opus"));
        assert!((TermOpen::Agent { preset: "rm".into(), cwd: None, model: None }).launch().is_none());
    }

    #[test]
    fn owners_reply_keeps_only_numeric_pids() {
        let reply = json!({ "t": "owners", "owners": { "42": "pane-a", "x": "pane-b", "7": 3 } });
        let got = owners_of(&reply);
        assert_eq!(got.len(), 1);
        assert_eq!(got.get(&42).map(String::as_str), Some("pane-a"));
        assert!(owners_of(&json!({ "t": "other" })).is_empty());
    }

    #[test]
    fn events_end_on_gone_or_disconnect() {
        assert_eq!(map_event(ClientEvent::Gone), Some(TermEvent::Gone));
        assert_eq!(map_event(ClientEvent::Disconnected { code: None }), Some(TermEvent::Closed));
        assert_eq!(map_event(ClientEvent::Exit { code: 3 }), Some(TermEvent::Exit { code: 3 }));
        assert_eq!(map_event(ClientEvent::Pid(5)), None);
    }

    #[test]
    fn a_hub_without_the_core_binary_cannot_open() {
        let (core, dir) = crate::testing::temp_core("term-hub");
        let hub = TermHub::new(Arc::downgrade(&core));
        let err = hub.open(&TermOpen::Shell { cwd: None }, 80, 24, Arc::new(|_| {})).err().unwrap_or_default();
        assert!(err.contains("orrery-core not found"), "{err}");
        assert!(hub.owners(&[1, 2]).is_empty());
        core.shutdown();
        let _ = std::fs::remove_dir_all(dir);
    }
}
