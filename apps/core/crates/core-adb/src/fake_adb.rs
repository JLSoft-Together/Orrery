use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

use crate::fake::{FakeAgent, FakeAgentConfig, serve_stream};
use crate::{DEX_SHA, SERVICE};

const SLOW_CONNECT: Duration = Duration::from_millis(700);

type Preset = Box<dyn Fn(&mut FakeAgentConfig) + Send + Sync>;

#[derive(Default)]
struct Device {
    pushes: AtomicUsize,
    starts: AtomicUsize,
    slow_connects: AtomicUsize,
    commands: Mutex<Vec<String>>,
    pushed: AtomicBool,
    plugged_out: AtomicBool,
    token: Mutex<Option<String>>,
    running: Mutex<Option<FakeAgent>>,
    preset: Mutex<Option<Preset>>,
}

#[derive(Clone)]
pub struct FakeAdb {
    serial: String,
    device: Arc<Device>,
    push_delay: Duration,
    stop: Arc<watch::Sender<bool>>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl FakeAdb {
    pub fn new(serial: &str, push_delay: Duration) -> Self {
        Self { serial: serial.into(), device: Arc::default(), push_delay, stop: Arc::new(watch::Sender::new(false)) }
    }

    pub fn pushes(&self) -> usize {
        self.device.pushes.load(Ordering::SeqCst)
    }

    pub fn starts(&self) -> usize {
        self.device.starts.load(Ordering::SeqCst)
    }

    pub fn agent(&self) -> Option<FakeAgent> {
        lock(&self.device.running).clone()
    }

    pub fn preset(&self, f: impl Fn(&mut FakeAgentConfig) + Send + Sync + 'static) {
        *lock(&self.device.preset) = Some(Box::new(f));
    }

    pub fn other_copy_deploys(&self, sha: &str) {
        let token = lock(&self.device.token).clone().unwrap_or_default();
        let agent = FakeAgent::new(&token);
        agent.configure(|c| c.sha = sha.to_string());
        if let Some(old) = lock(&self.device.running).replace(agent) {
            old.kill();
        }
    }

    pub fn commands(&self) -> Vec<String> {
        lock(&self.device.commands).clone()
    }

    pub fn token(&self) -> Option<String> {
        lock(&self.device.token).clone()
    }

    pub fn slow_connects(&self, n: usize) {
        self.device.slow_connects.store(n, Ordering::SeqCst);
    }

    pub fn unplug(&self) {
        self.device.plugged_out.store(true, Ordering::SeqCst);
        if let Some(a) = lock(&self.device.running).take() {
            a.kill();
        }
    }

    pub fn replug(&self) {
        self.device.plugged_out.store(false, Ordering::SeqCst);
    }

    pub async fn listen(&self) -> std::io::Result<SocketAddr> {
        let l = TcpListener::bind("127.0.0.1:0").await?;
        let addr = l.local_addr()?;
        let me = self.clone();
        let mut stop = self.stop.subscribe();
        tokio::spawn(async move {
            loop {
                let accepted = tokio::select! {
                    a = l.accept() => a,
                    _ = stop.wait_for(|s| *s) => break,
                };
                let Ok((s, _)) = accepted else { break };
                let me = me.clone();
                tokio::spawn(async move {
                    let _ = me.serve(s).await;
                });
            }
        });
        Ok(addr)
    }

    async fn serve(&self, mut s: TcpStream) -> std::io::Result<()> {
        let first = request(&mut s).await?;
        if first == format!("host-serial:{}:features", self.serial) {
            return match self.device.plugged_out.load(Ordering::SeqCst) {
                true => fail(&mut s, &format!("device '{}' not found", self.serial)).await,
                false => {
                    s.write_all(b"OKAY0008shell_v2").await
                }
            };
        }
        if first != format!("host:transport:{}", self.serial) || self.device.plugged_out.load(Ordering::SeqCst) {
            return fail(&mut s, &format!("device '{}' not found", self.serial)).await;
        }
        s.write_all(b"OKAY").await?;
        let service = request(&mut s).await?;
        if service == SERVICE {
            let Some(agent) = self.agent() else { return fail(&mut s, "closed").await };
            let slow = self.device.slow_connects.try_update(Ordering::SeqCst, Ordering::SeqCst, |n| n.checked_sub(1)).is_ok();
            if slow {
                tokio::time::sleep(SLOW_CONNECT).await;
            }
            s.write_all(b"OKAY").await?;
            serve_stream(agent.inner(), s).await;
            return Ok(());
        }
        s.write_all(b"OKAY").await?;
        if service == "sync:" {
            return self.sync(s).await;
        }
        if let Some(cmd) = service.strip_prefix("shell,v2,raw:") {
            let out = self.shell(cmd);
            s.write_all(&[1]).await?;
            s.write_all(&(out.len() as u32).to_le_bytes()).await?;
            s.write_all(out.as_bytes()).await?;
            s.write_all(&[3, 1, 0, 0, 0, 0]).await?;
        }
        Ok(())
    }

    fn shell(&self, cmd: &str) -> String {
        lock(&self.device.commands).push(cmd.to_string());
        if cmd.starts_with("cat ") {
            return lock(&self.device.token).clone().unwrap_or_default();
        }
        if cmd.starts_with("sha256sum ") {
            return match self.device.pushed.load(Ordering::SeqCst) {
                true => format!("{DEX_SHA}  dex\n"),
                false => String::new(),
            };
        }
        if cmd.contains("app_process / ") {
            let fresh = format!("{:032x}", self.starts() + 0xabc);
            let token = lock(&self.device.token).get_or_insert(fresh).clone();
            let agent = FakeAgent::new(&token);
            agent.configure(|c| {
                c.sha = DEX_SHA.to_string();
                if let Some(f) = lock(&self.device.preset).as_ref() {
                    f(c);
                }
            });
            if let Some(old) = lock(&self.device.running).replace(agent) {
                old.kill();
            }
            self.device.starts.fetch_add(1, Ordering::SeqCst);
        }
        String::new()
    }

    async fn sync(&self, mut s: TcpStream) -> std::io::Result<()> {
        loop {
            let mut head = [0u8; 8];
            s.read_exact(&mut head).await?;
            if &head[..4] == b"DONE" {
                break;
            }
            let mut data = vec![0u8; u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize];
            s.read_exact(&mut data).await?;
        }
        tokio::time::sleep(self.push_delay).await;
        self.device.pushed.store(true, Ordering::SeqCst);
        self.device.pushes.fetch_add(1, Ordering::SeqCst);
        s.write_all(b"OKAY\0\0\0\0").await
    }
}

async fn request(s: &mut TcpStream) -> std::io::Result<String> {
    let mut len = [0u8; 4];
    s.read_exact(&mut len).await?;
    let n = std::str::from_utf8(&len).ok().and_then(|t| usize::from_str_radix(t, 16).ok()).unwrap_or(0);
    let mut buf = vec![0u8; n];
    s.read_exact(&mut buf).await?;
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

async fn fail(s: &mut TcpStream, msg: &str) -> std::io::Result<()> {
    s.write_all(format!("FAIL{:04x}{msg}", msg.len()).as_bytes()).await
}
