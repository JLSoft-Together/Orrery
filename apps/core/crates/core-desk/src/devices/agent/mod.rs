mod capture;
mod input;
mod ops;
mod panel;
mod parse;
mod selector;
mod shot_png;
mod tree;

#[cfg(all(test, unix))]
mod tests;
#[cfg(all(test, unix))]
mod tests_guard;
#[cfg(all(test, unix))]
mod tests_ops;
#[cfg(all(test, unix))]
mod tests_support;

pub use ops::{Origin, CHANNEL};
pub use panel::WAKE_ON_STOP;
pub use parse::{action, actions, Action, key_code, BATCH_MAX, CLIP_MAX, TEXT_MAX};

use super::parse::Row;
use core_adb::{AdbServer, AgentError, AgentPool, DeviceAgent};
use std::collections::{HashMap, HashSet};
use std::sync::{mpsc, Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

const FAILS_BEFORE_REST: u32 = 2;

#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub short_wait: Duration,
    pub long_wait: Duration,
    pub rest: Duration,
    pub rest_max: Duration,
    pub read: Duration,
    pub release: Duration,
    pub shot: Duration,
    pub shot_slow: Duration,
}

pub const TIMING: Timing = Timing {
    short_wait: Duration::from_millis(2_000),
    long_wait: Duration::from_secs(15),
    rest: Duration::from_secs(30),
    rest_max: Duration::from_secs(300),
    read: Duration::from_millis(3_000),
    release: Duration::from_secs(2),
    shot: Duration::from_millis(2_500),
    shot_slow: Duration::from_millis(1_200),
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wait {
    Short,
    Long,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    Shot,
    Tree,
    Input,
}

#[derive(Default)]
struct Health {
    fails: u32,
    rest_until: Option<Instant>,
}

#[derive(Default)]
struct Slot {
    gen: u64,
    transport: Option<String>,
    since: Option<Instant>,
    start: Health,
    lanes: [Health; 3],
}

#[derive(Default)]
struct Slots {
    next: u64,
    map: HashMap<String, Slot>,
}

pub type LogSink = Arc<dyn Fn(&str) + Send + Sync>;

pub struct AgentService {
    pool: Option<AgentPool>,
    slots: Arc<(Mutex<Slots>, Condvar)>,
    ui: Mutex<HashMap<String, Arc<Mutex<()>>>>,
    dark: Mutex<HashSet<String>>,
    timing: Timing,
    log: LogSink,
}

fn lock(m: &Mutex<Slots>) -> MutexGuard<'_, Slots> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn same_plug(slot: &Slot, r: &Row) -> bool {
    slot.transport.is_none() || r.transport_id.is_none() || slot.transport == r.transport_id
}

fn rest_for(t: &Timing, fails: u32) -> Duration {
    t.rest.saturating_mul(1 << fails.saturating_sub(1).min(8)).min(t.rest_max)
}

impl Health {
    fn failed(&mut self, t: &Timing) {
        self.fails = self.fails.saturating_add(1);
        self.rest_until = Some(Instant::now() + rest_for(t, self.fails));
    }

    fn resting(&self) -> bool {
        self.rest_until.is_some_and(|u| u > Instant::now())
    }
}

fn lost<T>(r: &Result<T, AgentError>) -> bool {
    matches!(r, Err(AgentError::Closed | AgentError::Timeout(_) | AgentError::NotSent(_) | AgentError::Proto(_)))
}

fn within<T: Send + 'static>(limit: Duration, f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (tx, rx) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.recv_timeout(limit).ok()
}

impl AgentService {
    pub fn new(server: Option<&str>, timing: Timing, log: LogSink) -> Self {
        AgentService { pool: server.map(|a| AgentPool::new(AdbServer::at(a))), slots: Arc::default(), ui: Mutex::default(), dark: Mutex::default(), timing, log }
    }

    pub fn from_env(server: Option<&str>) -> Self {
        Self::new(server, TIMING, Arc::new(|line| eprintln!("[devices] {line}")))
    }

    pub fn sync(&self, rows: &[Row]) {
        let Some(pool) = &self.pool else { return };
        let ready: Vec<&Row> = rows.iter().filter(|r| r.state == "ready").collect();
        let gone: Vec<String> = {
            let mut s = lock(&self.slots.0);
            let gone: Vec<String> = s.map.iter().filter(|(id, slot)| !ready.iter().any(|r| r.id == **id && same_plug(slot, r))).map(|(id, _)| id.clone()).collect();
            for id in &gone {
                s.map.remove(id);
            }
            gone
        };
        for id in &gone {
            pool.remove(id);
        }
        pool.retain(&ready.iter().map(|r| r.id.as_str()).collect::<Vec<_>>());
    }

    pub fn track(&self, id: &str, rows: &[Row]) {
        let Some(row) = rows.iter().find(|r| r.id == id) else { return };
        let mut s = lock(&self.slots.0);
        if !s.map.contains_key(id) {
            s.next += 1;
            let gen = s.next;
            s.map.insert(id.to_string(), Slot { gen, transport: row.transport_id.clone(), ..Default::default() });
        }
    }

    fn ready(&self, id: &str, wait: Wait, lane: Lane) -> Result<DeviceAgent, AgentError> {
        let Some(pool) = &self.pool else { return Err(AgentError::not_sent("device agent is off")) };
        let agent = pool.agent(id);
        let (m, cv) = &*self.slots;
        let mut s = lock(m);
        let slot = s.map.get_mut(id).ok_or_else(|| AgentError::not_sent("device is not connected"))?;
        let gen = slot.gen;
        if slot.start.resting() || slot.lanes[lane as usize].resting() {
            return Err(AgentError::not_sent("device agent failed a moment ago"));
        }
        if slot.since.is_none() && agent.is_connected() {
            return Ok(agent);
        }
        if slot.since.is_none() {
            slot.since = Some(Instant::now());
            self.deploy(id, gen, agent.clone());
        }
        let limit = match wait {
            Wait::Short => self.timing.short_wait,
            Wait::Long => self.timing.long_wait,
        };
        loop {
            let slot = s.map.get(id).filter(|x| x.gen == gen).ok_or_else(|| AgentError::not_sent("device was disconnected"))?;
            let Some(since) = slot.since else {
                return if slot.start.resting() { Err(AgentError::not_sent("device agent did not start")) } else { Ok(agent) };
            };
            let left = limit.saturating_sub(since.elapsed());
            if left.is_zero() {
                return Err(AgentError::not_sent("device agent is still starting"));
            }
            s = cv.wait_timeout(s, left).unwrap_or_else(|e| e.into_inner()).0;
        }
    }

    fn deploy(&self, id: &str, gen: u64, agent: DeviceAgent) {
        let (slots, timing, id) = (self.slots.clone(), self.timing, id.to_string());
        std::thread::spawn(move || {
            let r = agent.ensure();
            let mut s = lock(&slots.0);
            if let Some(slot) = s.map.get_mut(&id).filter(|x| x.gen == gen) {
                slot.since = None;
                match r {
                    Ok(()) => slot.start = Health::default(),
                    Err(_) => slot.start.failed(&timing),
                }
            }
            drop(s);
            slots.1.notify_all();
        });
    }

    fn note(&self, id: &str, lane: Lane, healthy: bool) {
        let mut s = lock(&self.slots.0);
        let Some(h) = s.map.get_mut(id).map(|x| &mut x.lanes[lane as usize]) else { return };
        if healthy {
            *h = Health::default();
            return;
        }
        h.fails = h.fails.saturating_add(1);
        if h.fails >= FAILS_BEFORE_REST {
            h.rest_until = Some(Instant::now() + rest_for(&self.timing, h.fails - 1));
        }
    }

    fn pause(&self, id: &str, lane: Lane) {
        if let Some(slot) = lock(&self.slots.0).map.get_mut(id) {
            slot.lanes[lane as usize].failed(&self.timing);
        }
    }

    pub fn call<T>(&self, id: &str, wait: Wait, f: impl FnOnce(&DeviceAgent) -> Result<T, AgentError>) -> Result<T, AgentError> {
        self.call_in(Lane::Input, id, wait, f)
    }

    fn call_in<T>(&self, lane: Lane, id: &str, wait: Wait, f: impl FnOnce(&DeviceAgent) -> Result<T, AgentError>) -> Result<T, AgentError> {
        let agent = self.ready(id, wait, lane)?;
        let r = f(&agent);
        self.note(id, lane, !lost(&r));
        r
    }

    pub fn read<T: Send + 'static>(&self, id: &str, f: impl FnOnce(&DeviceAgent) -> Result<T, AgentError> + Send + 'static) -> Result<T, AgentError> {
        let limit = self.timing.read;
        self.call_in(Lane::Tree, id, Wait::Short, move |a| {
            let a = a.clone();
            within(limit, move || f(&a)).unwrap_or_else(|| Err(AgentError::Timeout("read".into())))
        })
    }

    pub fn shot<T: Send + 'static>(&self, id: &str, f: impl FnOnce(&DeviceAgent) -> Result<T, AgentError> + Send + 'static) -> Result<(T, Duration), AgentError> {
        let asked = Instant::now();
        let agent = self.ready(id, Wait::Short, Lane::Shot)?;
        let left = self.timing.shot.saturating_sub(asked.elapsed());
        if left < self.timing.shot / 5 {
            return Err(AgentError::not_sent("no time left for the agent"));
        }
        let at = Instant::now();
        let r = within(left, move || f(&agent)).unwrap_or_else(|| Err(AgentError::Timeout("shot".into())));
        let took = at.elapsed();
        if matches!(r, Err(AgentError::Timeout(_))) || took > self.timing.shot_slow {
            self.pause(id, Lane::Shot);
        } else {
            self.note(id, Lane::Shot, !lost(&r));
        }
        r.map(|v| (v, took))
    }

    pub fn automation(&self, id: &str) -> Arc<Mutex<()>> {
        self.ui.lock().unwrap_or_else(|e| e.into_inner()).entry(id.to_string()).or_default().clone()
    }

    pub fn release(&self, id: &str) -> bool {
        let Some(pool) = &self.pool else { return true };
        if lock(&self.slots.0).map.get(id).is_some_and(|s| s.since.is_some()) {
            return true;
        }
        let agent = pool.agent(id);
        let r = within(self.timing.release, move || match agent.ui_release() {
            Err(AgentError::Closed | AgentError::NotSent(_)) => agent.ui_release(),
            r => r,
        });
        match r {
            Some(Err(e)) => e.is_unsupported(),
            r => r.is_some(),
        }
    }

    pub fn log(&self, line: &str) {
        (self.log)(line)
    }
}
