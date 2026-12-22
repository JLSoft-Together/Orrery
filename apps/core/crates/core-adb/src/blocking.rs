use std::collections::HashMap;
use std::future::Future;
use std::sync::mpsc;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::Duration;

use tokio::runtime::{Builder, Runtime};

use crate::client::AgentClient;
use crate::deploy;
use crate::msg::{DisplayPowerMode, FrameFormat, KeyAction, Req, TextVia, UiQuery};
use crate::reply::{FrameReply, HelloInfo, Reply, UiTreeReply};
use crate::ui::UiNode;
use crate::wire::AdbServer;
use crate::{AgentError, DEFAULT_TIMEOUT};

const ENSURE_TIMEOUT: Duration = Duration::from_secs(90);
const ATTACH_TIMEOUT: Duration = Duration::from_millis(1_500);
const UI_TIMEOUT: Duration = Duration::from_secs(10);
const FRAME_TIMEOUT: Duration = Duration::from_secs(10);
const BATCH_TIMEOUT: Duration = Duration::from_secs(30);

fn runtime() -> Result<&'static Runtime, AgentError> {
    static RUNTIME: OnceLock<Option<Runtime>> = OnceLock::new();
    RUNTIME
        .get_or_init(|| Builder::new_multi_thread().worker_threads(2).thread_name("orrery-agent").enable_all().build().ok())
        .as_ref()
        .ok_or_else(|| AgentError::not_sent("agent runtime unavailable"))
}

fn wait<T: Send + 'static>(fut: impl Future<Output = Result<T, AgentError>> + Send + 'static) -> Result<T, AgentError> {
    let (tx, rx) = mpsc::sync_channel(1);
    runtime()?.spawn(async move {
        let _ = tx.send(fut.await);
    });
    rx.recv().unwrap_or(Err(AgentError::Closed))
}

#[derive(Default)]
struct Conn {
    token: Option<String>,
    tried: bool,
    client: Option<AgentClient>,
}

impl Conn {
    fn live(&self) -> Option<AgentClient> {
        self.client.as_ref().filter(|c| !c.is_closed()).cloned()
    }

    fn close(&mut self) {
        if let Some(c) = self.client.take() {
            c.close();
        }
    }
}

type Slot = Arc<tokio::sync::Mutex<Conn>>;

struct Shared {
    server: AdbServer,
    slots: Mutex<HashMap<String, Slot>>,
}

impl Shared {
    fn slots(&self) -> MutexGuard<'_, HashMap<String, Slot>> {
        self.slots.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn slot(&self, serial: &str) -> Slot {
        self.slots().entry(serial.to_string()).or_default().clone()
    }
}

async fn ensure_client(shared: Arc<Shared>, serial: String) -> Result<(AgentClient, String), AgentError> {
    let slot = shared.slot(&serial);
    let mut conn = slot.lock().await;
    if let (Some(c), Some(t)) = (conn.live(), conn.token.clone()) {
        return Ok((c, t));
    }
    conn.close();
    let accept_other = std::mem::replace(&mut conn.tried, true);
    let deploy = deploy::ensure(&shared.server, &serial, conn.token.clone(), accept_other);
    let (client, token) = match tokio::time::timeout(ENSURE_TIMEOUT, deploy).await {
        Ok(r) => r?,
        Err(_) => return Err(AgentError::Timeout("deploy".into())),
    };
    conn.token = Some(token.clone());
    conn.client = Some(client.clone());
    Ok((client, token))
}

async fn attach_client(shared: Arc<Shared>, serial: String) -> Result<Option<AgentClient>, AgentError> {
    let slot = shared.slot(&serial);
    let mut conn = slot.lock().await;
    if let Some(c) = conn.live() {
        return Ok(Some(c));
    }
    let Some((client, token)) = deploy::attach(&shared.server, &serial, conn.token.clone(), ATTACH_TIMEOUT).await? else { return Ok(None) };
    conn.token = Some(token);
    conn.client = Some(client.clone());
    Ok(Some(client))
}

#[derive(Clone)]
pub struct AgentPool {
    shared: Arc<Shared>,
}

impl Default for AgentPool {
    fn default() -> Self {
        Self::new(AdbServer::default())
    }
}

impl AgentPool {
    pub fn new(server: AdbServer) -> Self {
        Self { shared: Arc::new(Shared { server, slots: Mutex::new(HashMap::new()) }) }
    }

    pub fn agent(&self, serial: &str) -> DeviceAgent {
        DeviceAgent { shared: self.shared.clone(), serial: serial.to_string() }
    }

    pub fn remove(&self, serial: &str) {
        let slot = self.shared.slots().remove(serial);
        if let (Some(slot), Ok(rt)) = (slot, runtime()) {
            rt.spawn(async move { slot.lock().await.close() });
        }
    }

    pub fn retain(&self, serials: &[&str]) {
        let gone: Vec<String> = self.shared.slots().keys().filter(|k| !serials.contains(&k.as_str())).cloned().collect();
        for serial in gone {
            self.remove(&serial);
        }
    }
}

#[derive(Clone)]
pub struct DeviceAgent {
    shared: Arc<Shared>,
    serial: String,
}

impl DeviceAgent {
    pub fn serial(&self) -> &str {
        &self.serial
    }

    pub fn is_connected(&self) -> bool {
        let slot = self.shared.slots().get(&self.serial).cloned();
        slot.is_some_and(|s| s.try_lock().is_ok_and(|c| c.live().is_some()))
    }

    fn run<T, F, Fut>(&self, f: F) -> Result<T, AgentError>
    where
        T: Send + 'static,
        F: FnOnce(AgentClient) -> Fut + Send + 'static,
        Fut: Future<Output = Result<T, AgentError>> + Send,
    {
        let (shared, serial) = (self.shared.clone(), self.serial.clone());
        wait(async move {
            let (client, _) = ensure_client(shared, serial).await.map_err(AgentError::not_sent)?;
            f(client).await
        })
    }

    pub fn ensure(&self) -> Result<(), AgentError> {
        let (shared, serial) = (self.shared.clone(), self.serial.clone());
        wait(async move { ensure_client(shared, serial).await.map(|_| ()) })
    }

    pub fn hello(&self) -> Result<HelloInfo, AgentError> {
        let (shared, serial) = (self.shared.clone(), self.serial.clone());
        wait(async move {
            let (client, token) = ensure_client(shared, serial).await.map_err(AgentError::not_sent)?;
            client.hello(&token).await
        })
    }

    pub fn tap(&self, x: i32, y: i32) -> Result<(), AgentError> {
        self.run(move |c| async move { c.tap(x, y).await })
    }

    pub fn swipe(&self, x1: i32, y1: i32, x2: i32, y2: i32, duration: Duration) -> Result<(), AgentError> {
        self.run(move |c| async move { c.swipe(x1, y1, x2, y2, duration).await })
    }

    pub fn key(&self, keycode: i32) -> Result<(), AgentError> {
        self.run(move |c| async move { c.key(keycode, KeyAction::Press, 0, 0).await })
    }

    pub fn text(&self, text: &str) -> Result<TextVia, AgentError> {
        let text = text.to_string();
        self.run(move |c| async move { c.text(&text).await })
    }

    pub fn clipboard(&self) -> Result<Option<String>, AgentError> {
        self.run(|c| async move { c.get_clipboard().await })
    }

    pub fn set_clipboard(&self, text: &str, paste: bool) -> Result<(), AgentError> {
        let text = text.to_string();
        self.run(move |c| async move { c.set_clipboard(&text, paste).await })
    }

    pub fn ui_tree(&self, flags: u32, max_nodes: i32) -> Result<UiTreeReply, AgentError> {
        self.run(move |c| async move { c.ui_tree(flags, max_nodes, UI_TIMEOUT).await })
    }

    pub fn ui_find(&self, query: &UiQuery) -> Result<Vec<UiNode>, AgentError> {
        let query = query.clone();
        self.run(move |c| async move { c.ui_find(&query, UI_TIMEOUT).await })
    }

    pub fn ui_wait_idle(&self, idle: Duration, timeout: Duration) -> Result<bool, AgentError> {
        self.run(move |c| async move { c.ui_wait_idle(idle, timeout).await })
    }

    pub fn ui_release(&self) -> Result<(), AgentError> {
        let (shared, serial) = (self.shared.clone(), self.serial.clone());
        wait(async move {
            match attach_client(shared, serial).await? {
                Some(c) => c.ui_release(DEFAULT_TIMEOUT).await,
                None => Ok(()),
            }
        })
    }

    pub fn frame(&self, max_size: i32, format: FrameFormat, quality: u8) -> Result<FrameReply, AgentError> {
        self.run(move |c| async move { c.frame(max_size, format, quality, FRAME_TIMEOUT).await })
    }

    pub fn display_power(&self, mode: DisplayPowerMode) -> Result<(), AgentError> {
        self.run(move |c| async move { c.display_power(mode).await })
    }

    pub fn batch(&self, reqs: Vec<Req>, stop_on_error: bool) -> Result<Vec<Result<Reply, AgentError>>, AgentError> {
        self.run(move |c| async move { c.batch(&reqs, stop_on_error, BATCH_TIMEOUT).await })
    }
}

#[cfg(test)]
#[path = "blocking_tests.rs"]
mod tests;
