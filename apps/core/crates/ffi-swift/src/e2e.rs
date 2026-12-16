use std::sync::Arc;

use crate::error::OrreryError;
use crate::handle::CoreHandle;

#[derive(uniffi::Record, Clone, Debug)]
pub struct E2eConfigDto {
    pub token: String,
    pub data_dir: String,
    pub port: u16,
    pub allow_os_input: bool,
    pub allow_agent_input: bool,
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct E2eInfoDto {
    pub app: String,
    pub version: String,
    pub os: String,
    pub build: String,
}

#[uniffi::export(with_foreign)]
pub trait E2eAdapterCallback: Send + Sync {
    fn info(&self) -> E2eInfoDto;
    fn targets_agent_pane(&self, cmd_json: String) -> bool;
    fn handle(&self, cmd_json: String) -> String;
    fn core(&self) -> Option<Arc<CoreHandle>>;
}

#[derive(uniffi::Object)]
pub struct E2eServerFfi {
    port: u16,
    #[cfg(feature = "e2e")]
    imp: imp::Running,
}

#[uniffi::export]
impl E2eServerFfi {
    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn emit_frame(&self, seq: u64, t: u64) {
        #[cfg(feature = "e2e")]
        self.imp.emit(seq, t);
        #[cfg(not(feature = "e2e"))]
        let _ = (seq, t);
    }

    pub fn stop(&self) {
        #[cfg(feature = "e2e")]
        self.imp.stop();
    }
}

#[uniffi::export]
pub fn e2e_compiled() -> bool {
    cfg!(feature = "e2e")
}

#[uniffi::export]
pub fn e2e_start(cfg: E2eConfigDto, adapter: Arc<dyn E2eAdapterCallback>) -> Result<Arc<E2eServerFfi>, OrreryError> {
    start_impl(cfg, adapter)
}

#[cfg(not(feature = "e2e"))]
fn start_impl(_cfg: E2eConfigDto, _adapter: Arc<dyn E2eAdapterCallback>) -> Result<Arc<E2eServerFfi>, OrreryError> {
    Err(OrreryError::Unavailable { reason: "e2e bridge not compiled".into() })
}

#[cfg(feature = "e2e")]
fn start_impl(cfg: E2eConfigDto, adapter: Arc<dyn E2eAdapterCallback>) -> Result<Arc<E2eServerFfi>, OrreryError> {
    let (imp, port) = imp::start(cfg, adapter)?;
    Ok(Arc::new(E2eServerFfi { port, imp }))
}

#[cfg(feature = "e2e")]
pub(crate) mod imp {
    use super::{E2eAdapterCallback, E2eConfigDto};
    use crate::error::OrreryError;
    use e2e_host::{Adapter, AppInfo, BoxFuture, Config, Ops, StartError};
    use e2e_proto::{Cmd, ErrorBody, ErrorCode, Event};
    use serde_json::Value;
    use std::sync::{Arc, Mutex};
    use tokio::sync::mpsc;

    enum Ctl {
        Emit(Event),
        Stop,
    }

    pub struct Running {
        tx: mpsc::UnboundedSender<Ctl>,
        join: Mutex<Option<std::thread::JoinHandle<()>>>,
    }

    impl Running {
        pub fn emit(&self, seq: u64, t: u64) {
            let _ = self.tx.send(Ctl::Emit(Event { event: "frame".into(), seq, t }));
        }

        pub fn stop(&self) {
            let _ = self.tx.send(Ctl::Stop);
            if let Some(j) = self.join.lock().ok().and_then(|mut g| g.take()) {
                let _ = j.join();
            }
        }
    }

    pub struct Bridge {
        cb: Arc<dyn E2eAdapterCallback>,
        ops: crate::e2e_ops::MacOps,
    }

    #[cfg(test)]
    pub fn test_bridge(cb: Arc<dyn E2eAdapterCallback>) -> Bridge {
        Bridge { ops: crate::e2e_ops::MacOps::new(cb.clone()), cb }
    }

    #[cfg(test)]
    pub fn bridge_targets(b: &Bridge, cmd: &Cmd) -> bool {
        b.targets_agent_pane(cmd)
    }

    pub fn parse_reply(raw: &str) -> Result<Value, ErrorBody> {
        let v: Value = serde_json::from_str(raw).map_err(|e| ErrorBody::unsupported(format!("bad adapter reply: {e}")))?;
        if v.get("ok").and_then(Value::as_bool) == Some(true) {
            return Ok(v.get("result").cloned().unwrap_or(Value::Null));
        }
        match v.get("error").cloned().and_then(|e| serde_json::from_value::<ErrorBody>(e).ok()) {
            Some(e) => Err(e),
            None => Err(ErrorBody::unsupported("bad adapter error")),
        }
    }

    impl Adapter for Bridge {
        fn info(&self) -> AppInfo {
            let i = self.cb.info();
            AppInfo { app: i.app, version: i.version, os: i.os, build: i.build }
        }

        fn ops(&self) -> &dyn Ops {
            &self.ops
        }

        fn targets_agent_pane(&self, cmd: &Cmd) -> bool {
            if matches!(cmd, Cmd::Mcp { .. }) {
                return cmd.sends_input();
            }
            serde_json::to_string(cmd).map(|j| self.cb.targets_agent_pane(j)).unwrap_or(false)
        }

        fn handle(&self, cmd: Cmd) -> BoxFuture<Result<Value, ErrorBody>> {
            let cb = self.cb.clone();
            Box::pin(async move {
                let json = serde_json::to_string(&cmd).map_err(|e| ErrorBody::bad_args(e.to_string()))?;
                let raw = tokio::task::spawn_blocking(move || cb.handle(json))
                    .await
                    .map_err(|_| ErrorBody::new(ErrorCode::Timeout, "adapter panicked"))?;
                parse_reply(&raw)
            })
        }
    }

    pub fn start(cfg: E2eConfigDto, adapter: Arc<dyn E2eAdapterCallback>) -> Result<(Running, u16), OrreryError> {
        let mut c = Config::new(cfg.token, cfg.data_dir);
        c.port = cfg.port;
        c.allow_os_input = cfg.allow_os_input;
        c.allow_agent_input = cfg.allow_agent_input;
        let (tx, mut rx) = mpsc::unbounded_channel::<Ctl>();
        let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<u16, OrreryError>>();
        let join = std::thread::Builder::new()
            .name("e2e-ws".into())
            .spawn(move || {
                let rt = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
                    Ok(rt) => rt,
                    Err(e) => {
                        let _ = ready_tx.send(Err(OrreryError::Start { reason: format!("e2e runtime: {e}") }));
                        return;
                    }
                };
                rt.block_on(async move {
                    let bridge: Arc<dyn Adapter> = Arc::new(Bridge { ops: crate::e2e_ops::MacOps::new(adapter.clone()), cb: adapter });
                    let server = match e2e_host::start(c, bridge).await {
                        Ok(s) => s,
                        Err(StartError::Sandbox(e)) => {
                            let _ = ready_tx.send(Err(OrreryError::Config { reason: format!("e2e sandbox: {e:?}") }));
                            return;
                        }
                        Err(StartError::Bind(e)) => {
                            let _ = ready_tx.send(Err(OrreryError::Start { reason: format!("e2e bind: {e}") }));
                            return;
                        }
                    };
                    let _ = ready_tx.send(Ok(server.port));
                    while let Some(ctl) = rx.recv().await {
                        match ctl {
                            Ctl::Emit(e) => server.emit(e),
                            Ctl::Stop => break,
                        }
                    }
                    server.stop().await;
                });
            })
            .map_err(|e| OrreryError::Start { reason: format!("e2e thread: {e}") })?;
        let port = ready_rx.recv().map_err(|_| OrreryError::Start { reason: "e2e thread died".into() })??;
        Ok((Running { tx, join: Mutex::new(Some(join)) }, port))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn reply_ok_and_error_are_parsed() {
            assert_eq!(parse_reply(r#"{"ok":true,"result":{"a":1}}"#).unwrap()["a"], 1);
            let e = parse_reply(r#"{"ok":false,"error":{"code":"not_found","message":"x","timeoutMs":0}}"#).unwrap_err();
            assert_eq!(e.code, ErrorCode::NotFound);
            assert_eq!(parse_reply("nope").unwrap_err().code, ErrorCode::Unsupported);
            assert_eq!(parse_reply(r#"{"ok":false}"#).unwrap_err().code, ErrorCode::Unsupported);
        }
    }
}
