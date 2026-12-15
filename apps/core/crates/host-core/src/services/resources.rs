use std::sync::Arc;

use core_vm::frame::VmSnapshot;
use serde_json::{json, Value};

use crate::core::HostCore;

pub const CONTROL: &str = "sampling.hidden";

#[derive(Default)]
pub struct ResGate {
    hidden: Option<bool>,
}

impl ResGate {
    pub fn step(&mut self, visible: bool) -> Option<bool> {
        let hidden = !visible;
        if self.hidden == Some(hidden) {
            return None;
        }
        self.hidden = Some(hidden);
        Some(hidden)
    }
}

pub fn report_of(snap: &VmSnapshot) -> Option<Value> {
    snap.state.resources.clone()
}

pub fn control(hidden: bool) -> Value {
    json!({ "type": CONTROL, "hidden": hidden })
}

pub fn poll(core: &Arc<HostCore>) -> Option<bool> {
    let svc = core.services();
    let changed = svc.res_gate_step(core.ui().main_visible())?;
    core.post_to_serve(&control(changed));
    Some(changed)
}

#[cfg(test)]
mod tests;
