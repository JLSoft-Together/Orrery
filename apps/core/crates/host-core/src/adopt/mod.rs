pub mod external;
pub mod flow;
pub mod plan;
pub mod real;

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use self::flow::World;
use self::plan::{confirm_check, fail, first_stage, plan_of, plan_reply, Facts, Flow, Origin, Plan, Stage};
use self::real::{RealWorld, EVENT};
use crate::core::HostCore;
use crate::sync::lock;

pub use self::real::EVENT as ADOPT_EVENT;

pub const CHANNEL: &str = "ccm:session-adopt";
pub const TICK: Duration = Duration::from_secs(1);
pub const TICK_STOPPING: Duration = Duration::from_millis(200);
pub const WAIT_CALL_MAX_MS: u64 = 10_000;
const DONE_KEEP: usize = 20;
const ID_MAX: usize = 128;

pub fn handles(channel: &str) -> bool {
    channel == CHANNEL
}

#[derive(Default)]
pub struct Adopter {
    flows: Mutex<Vec<Flow>>,
    done: Mutex<VecDeque<Flow>>,
    ext: Mutex<external::ExtCache>,
    driving: AtomicBool,
}

fn new_id() -> String {
    format!("adopt-{}", crate::config::uuid())
}

impl Adopter {
    pub fn confirm(&self, w: &dyn World, origin: Origin, facts: &Facts, start_ms: Option<i64>, stamp: Option<&str>) -> Result<(Flow, Plan), &'static str> {
        let plan = plan_of(Some(facts))?;
        confirm_check(plan, facts, stamp)?;
        if plan != Plan::Gone && start_ms.is_none() {
            return Err("pid");
        }
        if let Some(f) = lock(&self.flows).iter().find(|f| f.terminal_id == facts.terminal_id && !f.stage.is_final()) {
            return Ok((f.clone(), plan));
        }
        let mut flow = Flow {
            id: new_id(),
            terminal_id: facts.terminal_id.clone(),
            session_id: facts.session_id.clone().unwrap_or_default(),
            preset: facts.preset.unwrap_or("claude"),
            cwd: facts.cwd.clone().unwrap_or_default(),
            title: facts.title.clone(),
            pid: facts.pid.unwrap_or(0),
            start_ms,
            began: w.now(),
            stop_at: None,
            stage: first_stage(plan),
            origin,
            fresh: facts.fresh,
        };
        w.emit(flow.event());
        if plan == Plan::Idle {
            flow::tick(&mut flow, w);
        }
        self.keep(flow.clone());
        Ok((flow, plan))
    }

    fn keep(&self, flow: Flow) {
        if flow.stage.is_final() {
            self.retire(flow);
        } else {
            lock(&self.flows).push(flow);
        }
    }

    fn retire(&self, flow: Flow) {
        let mut done = lock(&self.done);
        done.retain(|f| f.id != flow.id);
        done.push_back(flow);
        while done.len() > DONE_KEEP {
            done.pop_front();
        }
    }

    pub fn tick_all(&self, w: &dyn World) -> bool {
        let finished: Vec<Flow> = {
            let mut flows = lock(&self.flows);
            for f in flows.iter_mut() {
                flow::tick(f, w);
            }
            let (end, live): (Vec<Flow>, Vec<Flow>) = flows.drain(..).partition(|f| f.stage.is_final());
            *flows = live;
            end
        };
        for f in finished {
            self.retire(f);
        }
        !lock(&self.flows).is_empty()
    }

    pub fn stopping(&self) -> bool {
        lock(&self.flows).iter().any(|f| f.stage == Stage::Stopping)
    }

    pub fn cancel(&self, w: &dyn World, key: &str) -> Result<Flow, &'static str> {
        let mut flows = lock(&self.flows);
        let Some(pos) = flows.iter().position(|f| f.id == key || f.terminal_id == key) else { return Err("notFound") };
        if !flow::cancel(&mut flows[pos], w) {
            return Err("stopping");
        }
        let f = flows.remove(pos);
        drop(flows);
        self.retire(f.clone());
        Ok(f)
    }

    pub fn find(&self, id: &str) -> Option<Flow> {
        let live = lock(&self.flows).iter().find(|f| f.id == id).cloned();
        live.or_else(|| lock(&self.done).iter().rev().find(|f| f.id == id).cloned())
    }

    pub fn flows(&self) -> Vec<Flow> {
        lock(&self.flows).clone()
    }

    pub fn wait(&self, id: &str, max: Duration, pause: Duration) -> Option<Flow> {
        let until = Instant::now() + max;
        let first = self.find(id)?;
        loop {
            let now = self.find(id)?;
            if now.stage.is_final() || now.stage != first.stage || Instant::now() >= until {
                return Some(now);
            }
            std::thread::sleep(pause);
        }
    }

    pub fn external_update(&self, cands: Vec<(String, u32)>, panes: Vec<u32>, parents: impl FnOnce() -> Vec<(u32, u32)>) -> Option<Vec<String>> {
        lock(&self.ext).update(cands, panes, parents)
    }

    pub fn external_ids(&self) -> Vec<String> {
        lock(&self.ext).ids()
    }

    pub fn is_external(&self, id: &str) -> bool {
        lock(&self.ext).has(id)
    }
}

impl HostCore {
    pub fn adopter(&self) -> Arc<Adopter> {
        self.adopt.get_or_init(|| Arc::new(Adopter::default())).clone()
    }
}

fn arg_obj(args: &[Value]) -> Value {
    args.first().filter(|v| v.is_object()).cloned().unwrap_or_else(|| json!({}))
}

fn id_arg<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str).filter(|s| !s.is_empty() && s.len() <= ID_MAX)
}

fn terminal_of(core: &HostCore, req: &Value) -> Option<String> {
    if let Some(t) = id_arg(req, "terminalId") {
        return Some(t.to_owned());
    }
    real::find_terminal(core, id_arg(req, "sessionId")?)
}

fn flow_reply(f: &Flow) -> Value {
    let mut v = f.event();
    v["ok"] = json!(true);
    v
}

pub fn install(core: &Arc<HostCore>) {
    let weak = Arc::downgrade(core);
    core.vm().add_tap(Arc::new(move |frame: &crate::monitor::VmFrame| {
        let Some(core) = weak.upgrade() else { return };
        let cands = external::candidates(frame.snapshot.state.terminals.values().map(|t| t.as_ref()));
        let panes = real::pane_pids(&core);
        if let Some(ids) = core.adopter().external_update(cands, panes, || core_procs::pid_parents().unwrap_or_default()) {
            core.emit(EVENT, json!({ "kind": "external", "ids": ids }));
        }
    }));
}

fn drive(core: &Arc<HostCore>) {
    let ad = core.adopter();
    if ad.driving.swap(true, Ordering::SeqCst) {
        return;
    }
    let weak = Arc::downgrade(core);
    let spawned = std::thread::Builder::new().name("session-adopt".into()).spawn(move || loop {
        let Some(core) = weak.upgrade() else { return };
        let ad = core.adopter();
        let pause = if ad.stopping() { TICK_STOPPING } else { TICK };
        drop(core);
        std::thread::sleep(pause);
        let Some(core) = weak.upgrade() else { return };
        let world = RealWorld { core: Arc::downgrade(&core) };
        if !ad.tick_all(&world) {
            ad.driving.store(false, Ordering::SeqCst);
            if lock(&ad.flows).is_empty() || ad.driving.swap(true, Ordering::SeqCst) {
                return;
            }
        }
    });
    if spawned.is_err() {
        ad.driving.store(false, Ordering::SeqCst);
    }
}

fn start_ms_of(pid: Option<u32>) -> Option<i64> {
    let pid = pid?;
    core_procs::table()?.into_iter().find(|p| p.pid == pid).and_then(|p| p.start_ms)
}

fn guard(core: &HostCore, facts: &Facts, parents: &[(u32, u32)]) -> Result<(), &'static str> {
    if facts.pid.is_some_and(|p| plan::is_ancestor(p, std::process::id(), parents)) {
        return Err("self");
    }
    if !core.ui().has_main() {
        return Err("unavailable");
    }
    Ok(())
}

pub fn dispatch(core: &HostCore, origin: Origin, args: &[Value]) -> Value {
    let req = arg_obj(args);
    let ad = core.adopter();
    let world = RealWorld { core: core.weak() };
    match req.get("op").and_then(Value::as_str).unwrap_or("") {
        "list" => json!({ "ok": true, "external": ad.external_ids() }),
        "external" => json!({ "ok": true, "external": id_arg(&req, "terminalId").is_some_and(|t| ad.is_external(t)) }),
        "flows" => json!({ "ok": true, "flows": ad.flows().iter().map(Flow::event).collect::<Vec<_>>() }),
        "start" => {
            let Some(tid) = terminal_of(core, &req) else { return fail("notFound") };
            let parents = core_procs::pid_parents().unwrap_or_default();
            let facts = real::read_facts(core, &tid, &parents);
            match plan_of(facts.as_ref()) {
                Ok(p) => {
                    let f = facts.unwrap_or_default();
                    match guard(core, &f, &parents) {
                        Ok(()) => plan_reply(p, &f),
                        Err(e) => fail(e),
                    }
                }
                Err(e) => fail(e),
            }
        }
        "confirm" => {
            let Some(tid) = terminal_of(core, &req) else { return fail("notFound") };
            let parents = core_procs::pid_parents().unwrap_or_default();
            let Some(mut facts) = real::read_facts(core, &tid, &parents) else { return fail("notFound") };
            if let Err(e) = guard(core, &facts, &parents) {
                return fail(e);
            }
            let start = start_ms_of(facts.pid);
            if start.is_none() && facts.pid.is_some_and(|p| !core_procs::stop::alive(p, None)) {
                facts.ended = true;
            }
            match ad.confirm(&world, origin, &facts, start, id_arg(&req, "stamp")) {
                Ok((flow, plan)) => {
                    if !flow.stage.is_final() {
                        if let Some(c) = core.arc() {
                            drive(&c);
                        }
                    }
                    let mut v = flow_reply(&flow);
                    v["plan"] = json!(plan.as_str());
                    v
                }
                Err(e) => fail(e),
            }
        }
        "cancel" => {
            let Some(key) = id_arg(&req, "flow").or_else(|| id_arg(&req, "terminalId")) else { return fail("notFound") };
            match ad.cancel(&world, key) {
                Ok(f) => flow_reply(&f),
                Err(e) => fail(e),
            }
        }
        "wait" => {
            let Some(id) = id_arg(&req, "flow") else { return fail("notFound") };
            let ms = req.get("ms").and_then(Value::as_u64).unwrap_or(WAIT_CALL_MAX_MS).min(WAIT_CALL_MAX_MS);
            match ad.wait(id, Duration::from_millis(ms), Duration::from_millis(250)) {
                Some(f) => flow_reply(&f),
                None => fail("notFound"),
            }
        }
        _ => fail("op"),
    }
}

#[cfg(test)]
mod tests;
