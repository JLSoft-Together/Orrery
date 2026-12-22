use super::{within, AgentService, Lane, Wait};
use crate::devices::history::History;
use crate::devices::manager::{merge_devices, DeviceManager};
use crate::devices::parse::Row;
use core_adb::{AgentError, DisplayPowerMode};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::MutexGuard;
use std::time::Duration;

pub const WAKE_ON_STOP: Duration = Duration::from_millis(1_000);

impl AgentService {
    fn off(&self) -> MutexGuard<'_, HashSet<String>> {
        self.dark.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn panel_is_off(&self, id: &str) -> bool {
        self.off().contains(id)
    }

    pub fn panel(&self, id: &str, on: bool) -> Result<(), AgentError> {
        if on {
            self.wake_up(id);
            self.call(id, Wait::Long, |a| a.display_power(DisplayPowerMode::On))?;
            self.off().remove(id);
            return Ok(());
        }
        let r = self.call(id, Wait::Long, |a| a.display_power(DisplayPowerMode::Off));
        if matches!(r, Ok(()) | Err(AgentError::Closed | AgentError::Timeout(_))) {
            self.off().insert(id.to_string());
        }
        r
    }

    fn wake_up(&self, id: &str) {
        let mut s = super::lock(&self.slots.0);
        if let Some(slot) = s.map.get_mut(id) {
            slot.start = Default::default();
            slot.lanes[Lane::Input as usize] = Default::default();
        }
    }

    pub fn restore_panels(&self, rows: &[Row], limit: Duration) {
        let Some(pool) = &self.pool else { return };
        let ids: Vec<String> = self.off().drain().filter(|id| rows.iter().any(|r| r.id == *id && r.state == "ready")).collect();
        let jobs: Vec<_> = ids
            .into_iter()
            .map(|id| {
                let agent = pool.agent(&id);
                std::thread::spawn(move || within(limit, move || agent.display_power(DisplayPowerMode::On)))
            })
            .collect();
        for j in jobs {
            let _ = j.join();
        }
    }
}

impl DeviceManager {
    pub(in crate::devices) fn listed(&self, rows: &[Row], history: &History) -> Vec<Value> {
        let mut all = merge_devices(rows, history);
        for d in &mut all {
            if d["online"] == json!(true) && d["id"].as_str().is_some_and(|id| self.agent.panel_is_off(id)) {
                d["screenOff"] = json!(true);
            }
        }
        all
    }
}
