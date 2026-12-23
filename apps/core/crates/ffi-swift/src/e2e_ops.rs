use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use e2e_host::{BoxFuture, Ops};
use e2e_proto::{ErrorBody, ErrorCode, PhoneSeed, TelegramSeed, WorkspaceSeed};
use host_core::facade::{CtlEvent, HostCore, InstanceOptions, InstanceStart};
use serde_json::{json, Value};

use crate::e2e::imp::parse_reply;
use crate::e2e::E2eAdapterCallback;
use crate::handle::CoreHandle;

const MCP_PANE: &str = "e2e-mcp";
const MCP_REPLY_MAX: Duration = Duration::from_secs(60);
const FORWARD_SETTLE: Duration = Duration::from_millis(1500);
static DIR_SEQ: AtomicU32 = AtomicU32::new(0);

pub struct MacOps {
    cb: Arc<dyn E2eAdapterCallback>,
    tokens: Arc<Mutex<HashMap<String, String>>>,
}

impl MacOps {
    pub fn new(cb: Arc<dyn E2eAdapterCallback>) -> MacOps {
        MacOps { cb, tokens: Arc::default() }
    }

    fn forward(&self, cmd: &'static str, args: Value) -> BoxFuture<Result<Value, ErrorBody>> {
        let cb = self.cb.clone();
        let json = json!({ "cmd": cmd, "args": args }).to_string();
        Box::pin(async move {
            let raw = tokio::task::spawn_blocking(move || cb.handle(json)).await.map_err(|_| ErrorBody::new(ErrorCode::Timeout, "adapter panicked"))?;
            parse_reply(&raw)
        })
    }

    fn core_or_unsupported(&self, what: &str) -> Result<Arc<CoreHandle>, ErrorBody> {
        self.cb.core().ok_or_else(|| ErrorBody::unsupported(format!("{what} needs the core handle")))
    }
}

impl Ops for MacOps {
    fn open_link(&self, url: String) -> BoxFuture<Result<Value, ErrorBody>> {
        self.forward("app", json!({ "op": "open-link", "url": url }))
    }

    fn second_instance(&self, args: Vec<String>) -> BoxFuture<Result<Value, ErrorBody>> {
        let core = self.core_or_unsupported("app second-instance");
        Box::pin(async move {
            let core = core?;
            tokio::task::spawn_blocking(move || second_instance(core.host(), args))
                .await
                .map_err(|_| ErrorBody::new(ErrorCode::Timeout, "second instance panicked"))?
        })
    }

    fn mcp(&self, tool: String, args: Value) -> BoxFuture<Result<Value, ErrorBody>> {
        let core = self.core_or_unsupported("mcp");
        let tokens = self.tokens.clone();
        Box::pin(async move {
            let core = core?;
            tokio::task::spawn_blocking(move || {
                let host = core.host().clone();
                let (caller, args) = split_caller(&host, args);
                let mut held = tokens.lock().unwrap_or_else(|e| e.into_inner());
                call_mcp(&host, &mut held, caller, &tool, args)
            })
            .await
            .map_err(|_| ErrorBody::new(ErrorCode::Timeout, "mcp call panicked"))?
        })
    }

    fn seed_telegram(&self, seed: TelegramSeed) -> BoxFuture<Result<Value, ErrorBody>> {
        let core = self.core_or_unsupported("seed telegram");
        Box::pin(async move {
            let core = core?;
            tokio::task::spawn_blocking(move || {
                let base = std::env::var(crate::e2e_telegram::URL_ENV).ok();
                let call = |channel: &str, args: Value| {
                    let out = core.dispatch_checked("main", channel, &args.to_string(), None).map_err(|e| e.to_string())?;
                    serde_json::from_str::<Value>(&out).map_err(|e| e.to_string())
                };
                crate::e2e_telegram::seed(&call, base.as_deref(), &seed)
            })
            .await
            .map_err(|_| ErrorBody::new(ErrorCode::Timeout, "seed telegram panicked"))?
        })
    }

    fn seed_phone(&self, _seed: PhoneSeed) -> BoxFuture<Result<Value, ErrorBody>> {
        Box::pin(async { Err(ErrorBody::unsupported("seed phone: host-core pairs phones with Noise over LAN or relay, there is no loopback relay and token hook")) })
    }

    fn seed_workspace(&self, seed: WorkspaceSeed) -> BoxFuture<Result<Value, ErrorBody>> {
        if seed.menu.is_some() {
            return Box::pin(async { Err(ErrorBody::unsupported("seed workspace menu: no click menu hook on the mac adapter")) });
        }
        self.forward("seed", json!({ "fixture": "workspace", "args": { "panes": seed.panes, "addPane": seed.add_pane, "waiting": seed.waiting } }))
    }
}

fn second_instance(core: &Arc<HostCore>, args: Vec<String>) -> Result<Value, ErrorBody> {
    let dir = scratch_dir();
    std::fs::create_dir_all(&dir).map_err(|e| ErrorBody::new(ErrorCode::Unsupported, format!("second-instance dir: {e}")))?;
    let out = forward_in(core, &dir, args);
    let _ = std::fs::remove_dir_all(&dir);
    out
}

fn scratch_dir() -> PathBuf {
    std::env::temp_dir().join(format!("oe{}-{}", std::process::id(), DIR_SEQ.fetch_add(1, Ordering::SeqCst)))
}

fn instance_opts(dir: &std::path::Path, args: Vec<String>) -> InstanceOptions {
    let mut opts = InstanceOptions::new(dir.to_path_buf(), "preview", "e2e", args, false);
    opts.no_single = false;
    opts.compat_socket = None;
    opts
}

fn forward_in(core: &Arc<HostCore>, dir: &std::path::Path, args: Vec<String>) -> Result<Value, ErrorBody> {
    let fail = |e: std::io::Error| ErrorBody::new(ErrorCode::Unsupported, format!("second-instance: {e}"));
    let events: Arc<Mutex<Vec<CtlEvent>>> = Arc::new(Mutex::new(Vec::new()));
    let owner = match host_core::facade::instance_acquire(&instance_opts(dir, Vec::new()), &|_| false).map_err(fail)? {
        InstanceStart::Owner(o) => o,
        _ => return Err(ErrorBody::unsupported("second-instance: no owner in the scratch dir")),
    };
    let sink = events.clone();
    owner.publish(core, Arc::new(move |e| sink.lock().unwrap_or_else(|p| p.into_inner()).push(e))).map_err(fail)?;
    let started = host_core::facade::instance_acquire(&instance_opts(dir, args.clone()), &|_| false).map_err(fail);
    let settle = Instant::now() + FORWARD_SETTLE;
    while events.lock().map(|e| e.is_empty()).unwrap_or(true) && Instant::now() < settle {
        std::thread::sleep(Duration::from_millis(25));
    }
    owner.release();
    let code = match started? {
        InstanceStart::Done => 0,
        InstanceStart::Owner(second) => {
            second.release();
            return Err(ErrorBody::unsupported("second-instance: the scratch owner did not answer"));
        }
        _ => 1,
    };
    Ok(json!({ "exited": true, "code": code }))
}

struct Caller {
    pane: String,
    cwd: String,
}

fn split_caller(core: &Arc<HostCore>, mut args: Value) -> (Caller, Value) {
    let mut take = |key: &str| args.as_object_mut().and_then(|o| o.remove(key)).and_then(|v| v.as_str().map(str::to_owned)).filter(|s| !s.is_empty());
    let pane = take("e2ePane");
    let cwd = take("e2eCwd");
    let caller = Caller { pane: pane.unwrap_or_else(|| MCP_PANE.to_owned()), cwd: cwd.unwrap_or_else(|| core.data_dir.to_string_lossy().into_owned()) };
    (caller, args)
}

fn call_mcp(core: &Arc<HostCore>, tokens: &mut HashMap<String, String>, caller: Caller, tool: &str, args: Value) -> Result<Value, ErrorBody> {
    core.start_mcp();
    let link = core.mcp_link().ok_or_else(|| ErrorBody::unsupported("mcp server is not running"))?;
    let bearer = tokens
        .entry(caller.pane.clone())
        .or_insert_with(|| {
            let _ = host_core::facade::term_hub(core).warm();
            let issued = link.reg.add(&caller.pane, "shell", &caller.cwd, None, None);
            link.reg.spawned(&caller.pane, std::process::id());
            issued
        })
        .clone();
    let body = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } }).to_string();
    let reply = post(link.port, &bearer, &body)?;
    if let Some(err) = reply.get("error") {
        let message = err.get("message").and_then(Value::as_str).unwrap_or("mcp error").to_owned();
        return Err(ErrorBody::bad_args(message));
    }
    let result = reply.get("result").ok_or_else(|| ErrorBody::unsupported("mcp reply without result"))?;
    Ok(result.get("structuredContent").cloned().unwrap_or_else(|| result.clone()))
}

fn post(port: u16, bearer: &str, body: &str) -> Result<Value, ErrorBody> {
    let io = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut => ErrorBody::timeout("mcp call timed out", MCP_REPLY_MAX.as_millis() as u64),
        _ => ErrorBody::new(ErrorCode::Unsupported, format!("mcp http: {e}")),
    };
    let mut s = TcpStream::connect(("127.0.0.1", port)).map_err(io)?;
    s.set_read_timeout(Some(MCP_REPLY_MAX)).map_err(io)?;
    let head = format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {bearer}\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
        body.len()
    );
    s.write_all(head.as_bytes()).and_then(|_| s.write_all(body.as_bytes())).map_err(io)?;
    let mut raw = Vec::new();
    s.read_to_end(&mut raw).map_err(io)?;
    let text = String::from_utf8_lossy(&raw);
    let (head, payload) = text.split_once("\r\n\r\n").ok_or_else(|| ErrorBody::unsupported("mcp http: bad reply"))?;
    let status: u16 = head.split_whitespace().nth(1).and_then(|s| s.parse().ok()).unwrap_or(0);
    if status != 200 {
        return Err(ErrorBody::unsupported(format!("mcp http status {status}")));
    }
    serde_json::from_str(payload).map_err(|e| ErrorBody::unsupported(format!("mcp http: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::HostConfigDto;
    use crate::e2e::{E2eInfoDto, imp};
    use e2e_proto::Cmd;

    struct Fake {
        seen: Mutex<Vec<String>>,
        core: Option<Arc<CoreHandle>>,
    }

    impl E2eAdapterCallback for Fake {
        fn info(&self) -> E2eInfoDto {
            E2eInfoDto { app: "t".into(), version: "0".into(), os: "macos".into(), build: "test".into() }
        }
        fn targets_agent_pane(&self, _cmd_json: String) -> bool {
            false
        }
        fn handle(&self, cmd_json: String) -> String {
            self.seen.lock().unwrap().push(cmd_json);
            r#"{"ok":true,"result":{"panes":["t1"]}}"#.into()
        }
        fn core(&self) -> Option<Arc<CoreHandle>> {
            self.core.clone()
        }
    }

    fn rt() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap()
    }

    fn core(tag: &str) -> (Arc<CoreHandle>, PathBuf) {
        let dir = std::env::temp_dir().join(format!("oeops-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let env = HashMap::from([("CCM_DATA_DIR".to_owned(), dir.to_string_lossy().into_owned())]);
        let h = rt().block_on(crate::handle::core_prepare_env(HostConfigDto { version: "9.9.9".into(), args: vec![] }, env, false, crate::handle::KeychainDto::Memory)).unwrap();
        (h, dir)
    }

    fn fake(core: Option<Arc<CoreHandle>>) -> Arc<Fake> {
        Arc::new(Fake { seen: Mutex::new(Vec::new()), core })
    }

    #[test]
    fn link_and_workspace_seed_are_forwarded_to_the_adapter() {
        let f = fake(None);
        let ops = MacOps::new(f.clone());
        let r = rt();
        r.block_on(ops.open_link("agent-monitor://focus?k=a".into())).unwrap();
        let seed = WorkspaceSeed { panes: Some(2), add_pane: true, ..Default::default() };
        assert_eq!(r.block_on(ops.seed_workspace(seed)).unwrap()["panes"][0], "t1");
        let seen = f.seen.lock().unwrap().clone();
        let a: Value = serde_json::from_str(&seen[0]).unwrap();
        assert_eq!((a["cmd"].as_str(), a["args"]["op"].as_str(), a["args"]["url"].as_str()), (Some("app"), Some("open-link"), Some("agent-monitor://focus?k=a")));
        let b: Value = serde_json::from_str(&seen[1]).unwrap();
        assert_eq!((b["cmd"].as_str(), b["args"]["fixture"].as_str(), b["args"]["args"]["panes"].as_u64(), b["args"]["args"]["addPane"].as_bool()), (Some("seed"), Some("workspace"), Some(2), Some(true)));
    }

    #[test]
    fn waiting_is_forwarded_while_menu_telegram_and_phone_seeds_stay_unsupported() {
        let f = fake(None);
        let ops = MacOps::new(f.clone());
        let r = rt();
        let waiting = WorkspaceSeed { waiting: true, ..Default::default() };
        let menu = WorkspaceSeed { menu: Some("permission".into()), ..Default::default() };
        r.block_on(ops.seed_workspace(waiting)).unwrap();
        let sent: Value = serde_json::from_str(&f.seen.lock().unwrap()[0]).unwrap();
        assert_eq!(sent["args"]["args"]["waiting"], json!(true));
        assert_eq!(r.block_on(ops.seed_workspace(menu)).unwrap_err().code, ErrorCode::Unsupported);
        let tg = TelegramSeed { api: "http://127.0.0.1:1".into(), token: "t".into(), paired_chat_id: json!(1) };
        assert_eq!(r.block_on(ops.seed_telegram(tg)).unwrap_err().code, ErrorCode::Unsupported);
        assert_eq!(r.block_on(ops.seed_phone(PhoneSeed { role: None })).unwrap_err().code, ErrorCode::Unsupported);
    }

    #[test]
    fn core_ops_need_the_core_handle() {
        let ops = MacOps::new(fake(None));
        let r = rt();
        assert_eq!(r.block_on(ops.mcp("list_sessions".into(), json!({}))).unwrap_err().code, ErrorCode::Unsupported);
        assert_eq!(r.block_on(ops.second_instance(vec![])).unwrap_err().code, ErrorCode::Unsupported);
    }

    #[test]
    fn second_instance_forwards_and_exits_with_zero() {
        let (core, dir) = core("second");
        let ops = MacOps::new(fake(Some(core.clone())));
        let r = rt();
        let out = r.block_on(ops.second_instance(vec!["agent-monitor://focus?k=abc".into()])).unwrap();
        assert_eq!(out, json!({ "exited": true, "code": 0 }));
        let out = r.block_on(ops.second_instance(vec![])).unwrap();
        assert_eq!(out, json!({ "exited": true, "code": 0 }));
        core.shutdown();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn mcp_goes_through_the_loopback_server_and_returns_the_structured_reply() {
        let (core, dir) = core("mcp");
        let ops = MacOps::new(fake(Some(core.clone())));
        let r = rt();
        let list = r.block_on(ops.mcp("list_sessions".into(), json!({}))).unwrap();
        assert_eq!(list["ok"], json!(false));
        let again = r.block_on(ops.mcp("list_sessions".into(), json!({}))).unwrap();
        assert_eq!(again, list);
        assert_eq!(r.block_on(ops.mcp("no_such_tool".into(), json!({}))).unwrap_err().code, ErrorCode::BadArgs);
        core.shutdown();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_mcp_caller_pane_and_folder_are_taken_out_of_the_arguments() {
        let (core, dir) = core("caller");
        let (caller, rest) = split_caller(core.host(), json!({ "text": "a", "e2ePane": "pty-7", "e2eCwd": "/tmp/p" }));
        assert_eq!((caller.pane.as_str(), caller.cwd.as_str(), rest), ("pty-7", "/tmp/p", json!({ "text": "a" })));
        let (caller, rest) = split_caller(core.host(), json!({ "e2ePane": "" }));
        assert_eq!((caller.pane.as_str(), rest), (MCP_PANE, json!({})));
        assert_eq!(caller.cwd, core.host().data_dir.to_string_lossy());
        core.shutdown();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn mcp_input_tools_count_as_agent_input() {
        let bridge = imp::test_bridge(fake(None));
        let send = Cmd::Mcp { tool: "send_to_session".into(), args: json!({}) };
        let open = Cmd::Mcp { tool: "open_session".into(), args: json!({ "submit": true }) };
        let plain = Cmd::Mcp { tool: "open_session".into(), args: json!({}) };
        let list = Cmd::Mcp { tool: "list_sessions".into(), args: json!({}) };
        assert!(imp::bridge_targets(&bridge, &send));
        assert!(imp::bridge_targets(&bridge, &open));
        assert!(!imp::bridge_targets(&bridge, &plain));
        assert!(!imp::bridge_targets(&bridge, &list));
    }
}
