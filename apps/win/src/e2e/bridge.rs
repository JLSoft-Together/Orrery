use super::exec::{self, Ctx};
use super::metrics;
use super::ops::{self, WinOps};
use super::seed;
use crate::app::root::Root;
use e2e_host::{Adapter, AppInfo, BoxFuture, Config, StartError};
use e2e_proto::{Cmd, ErrorBody, ErrorCode, WorkspaceSeed};
use gpui::{App, AsyncApp, WindowHandle};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const E2E_FILE: &str = "e2e.json";
pub const MIN_TOKEN: usize = 16;

pub enum Work {
    Cmd(Cmd),
    SeedWorkspace(WorkspaceSeed),
}

pub struct Job {
    pub work: Work,
    pub reply: async_channel::Sender<Result<Value, ErrorBody>>,
}

pub async fn submit(jobs: &async_channel::Sender<Job>, work: Work) -> Result<Value, ErrorBody> {
    let (reply, rx) = async_channel::bounded(1);
    jobs.send(Job { work, reply }).await.map_err(|_| ErrorBody::new(ErrorCode::Timeout, "app is shutting down"))?;
    rx.recv().await.map_err(|_| ErrorBody::new(ErrorCode::Timeout, "app dropped the command"))?
}

struct Bridge {
    jobs: async_channel::Sender<Job>,
    ops: WinOps,
}

impl Adapter for Bridge {
    fn info(&self) -> AppInfo {
        AppInfo { app: "orrery-win".into(), version: crate::boot::single::version().into(), os: std::env::consts::OS.into(), build: if cfg!(debug_assertions) { "debug".into() } else { "qa".into() } }
    }

    fn targets_agent_pane(&self, cmd: &Cmd) -> bool {
        ops::mcp_targets_agent(cmd)
    }

    fn ops(&self) -> &dyn e2e_host::Ops {
        &self.ops
    }

    fn handle(&self, cmd: Cmd) -> BoxFuture<Result<Value, ErrorBody>> {
        let jobs = self.jobs.clone();
        Box::pin(async move { submit(&jobs, Work::Cmd(cmd)).await })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Env {
    pub token: String,
    pub port: u16,
    pub out_dir: PathBuf,
    pub allow_os_input: bool,
    pub allow_agent_input: bool,
}

pub fn env_from(get: &dyn Fn(&str) -> Option<String>) -> Option<Env> {
    let token = get("ORRERY_E2E_TOKEN").filter(|t| t.len() >= MIN_TOKEN)?;
    let on = |k: &str| get(k).is_some_and(|v| v == "1");
    Some(Env {
        token,
        port: get("ORRERY_E2E_PORT").and_then(|p| p.parse().ok()).unwrap_or(0),
        out_dir: get("ORRERY_E2E_OUT").filter(|p| !p.is_empty()).map(PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join("orrery-e2e-out")),
        allow_os_input: on("ORRERY_E2E_ALLOW_OS_INPUT"),
        allow_agent_input: on("ORRERY_E2E_ALLOW_AGENT_INPUT"),
    })
}

pub fn write_info(dir: &Path, port: u16, pid: u32) -> std::io::Result<()> {
    let body = json!({"port": port, "pid": pid}).to_string();
    let tmp = dir.join(format!("{E2E_FILE}.tmp"));
    std::fs::write(&tmp, body)?;
    std::fs::rename(tmp, dir.join(E2E_FILE))
}

fn serve(cfg: Config, adapter: Arc<dyn Adapter>, data_dir: PathBuf) {
    let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_all().thread_name("e2e-ws").build() else {
        eprintln!("orrery-win e2e: cannot build runtime");
        return;
    };
    rt.block_on(async move {
        match e2e_host::start(cfg, adapter).await {
            Ok(server) => {
                if let Err(e) = write_info(&data_dir, server.port, std::process::id()) {
                    eprintln!("orrery-win e2e: cannot write {E2E_FILE}: {e}");
                    return;
                }
                std::future::pending::<()>().await;
            }
            Err(StartError::Sandbox(e)) => eprintln!("orrery-win e2e: not a sandbox, bridge off: {e:?}"),
            Err(StartError::Bind(e)) => eprintln!("orrery-win e2e: bind failed: {e}"),
        }
    });
}

pub fn start_server(env: &Env, data_dir: PathBuf) -> Option<async_channel::Receiver<Job>> {
    let mut cfg = Config::new(env.token.clone(), data_dir.clone());
    cfg.port = env.port;
    cfg.allow_os_input = env.allow_os_input;
    cfg.allow_agent_input = env.allow_agent_input;
    let (tx, rx) = async_channel::unbounded::<Job>();
    metrics::prime();
    let adapter: Arc<dyn Adapter> = Arc::new(Bridge { ops: WinOps::new(tx.clone()), jobs: tx });
    std::thread::Builder::new().name("e2e-host".into()).spawn(move || serve(cfg, adapter, data_dir)).ok()?;
    Some(rx)
}

pub fn attach(handle: WindowHandle<Root>, cx: &mut App) {
    let Some(env) = env_from(&|k| std::env::var(k).ok()) else { return };
    let Some(rx) = start_server(&env, crate::boot::single::data_dir()) else { return };
    let ctx = Ctx { handle: handle.into(), out_dir: env.out_dir, allow_agent_input: env.allow_agent_input };
    cx.spawn(async move |cx: &mut AsyncApp| {
        while let Ok(job) = rx.recv().await {
            let r = match job.work {
                Work::Cmd(cmd) => exec::run(cmd, &ctx, cx).await,
                Work::SeedWorkspace(s) => cx.update(|app| seed::workspace(&ctx, s, app)),
            };
            let _ = job.reply.send(r).await;
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let m: HashMap<String, String> = pairs.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect();
        move |k| m.get(k).cloned()
    }

    #[test]
    fn no_token_means_no_bridge() {
        assert!(env_from(&env(&[])).is_none());
        assert!(env_from(&env(&[("ORRERY_E2E_TOKEN", "short")])).is_none());
    }

    #[test]
    fn env_parses_flags_and_port() {
        let e = env_from(&env(&[("ORRERY_E2E_TOKEN", "0123456789abcdef"), ("ORRERY_E2E_PORT", "4417"), ("ORRERY_E2E_ALLOW_OS_INPUT", "1"), ("ORRERY_E2E_OUT", "/o")])).unwrap();
        assert_eq!((e.port, e.allow_os_input, e.allow_agent_input), (4417, true, false));
        assert_eq!(e.out_dir, PathBuf::from("/o"));
    }

    #[test]
    fn info_file_is_written_atomically() {
        let d = std::env::temp_dir().join(format!("orrery-e2e-info-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        write_info(&d, 5555, 42).unwrap();
        let v: Value = serde_json::from_str(&std::fs::read_to_string(d.join(E2E_FILE)).unwrap()).unwrap();
        assert_eq!((v["port"].as_u64(), v["pid"].as_u64()), (Some(5555), Some(42)));
        assert!(!d.join("e2e.json.tmp").exists());
        std::fs::remove_dir_all(d).unwrap();
    }
}
