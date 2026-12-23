use core_procs::stop::Stop;
use serde_json::Value;

use super::plan::{step, Facts, Flow, Next, Stage};

pub trait World: Send + Sync {
    fn now(&self) -> i64;
    fn facts(&self, terminal_id: &str) -> Option<Facts>;
    fn alive(&self, pid: u32, start_ms: Option<i64>) -> bool;
    fn verify(&self, flow: &Flow) -> Result<(), &'static str>;
    fn stop(&self, pid: u32, start_ms: Option<i64>) -> Stop;
    fn emit(&self, event: Value);
    fn fresh(&self, flow: &Flow) -> bool {
        flow.fresh
    }
}

fn set(flow: &mut Flow, stage: Stage, w: &dyn World) {
    if flow.stage != stage {
        if stage == Stage::Open && flow.fresh {
            flow.fresh = w.fresh(flow);
        }
        flow.stage = stage;
        w.emit(flow.event());
    }
}

pub fn stop_now(flow: &mut Flow, w: &dyn World) {
    if let Err(reason) = w.verify(flow) {
        return set(flow, Stage::Failed(reason), w);
    }
    match w.stop(flow.pid, flow.start_ms) {
        Stop::Sent => {
            flow.stop_at = Some(w.now());
            set(flow, Stage::Stopping, w);
        }
        Stop::Gone => set(flow, Stage::Open, w),
        Stop::Mismatch => set(flow, Stage::Failed("pid"), w),
        Stop::Denied => set(flow, Stage::Failed("denied"), w),
    }
}

pub fn tick(flow: &mut Flow, w: &dyn World) {
    if flow.stage.is_final() {
        return;
    }
    let facts = w.facts(&flow.terminal_id);
    let alive = w.alive(flow.pid, flow.start_ms);
    match step(flow, w.now(), facts.as_ref(), alive) {
        Next::Stay => {}
        Next::Become(stage) => set(flow, stage, w),
        Next::Stop => stop_now(flow, w),
    }
}

pub fn cancel(flow: &mut Flow, w: &dyn World) -> bool {
    if flow.stage.is_final() || flow.stage == Stage::Stopping {
        return false;
    }
    set(flow, Stage::Canceled, w);
    true
}
