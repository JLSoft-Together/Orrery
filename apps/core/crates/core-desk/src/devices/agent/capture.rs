use super::shot_png::{encode, fits_in_a_frame};
use super::tree::{dump_nodes, from_dump, hide_passwords};
use crate::devices::adb::{fail, TIMING};
use crate::devices::manager::DeviceManager;
use crate::devices::parse::{is_ok, is_wifi_id};
use crate::devices::uidump::UI_NODES_MAX;
use base64::Engine;
use core_adb::{AgentError, FrameFormat, UiNode, CAP_FRAME, UI_VISIBLE_ONLY};
use serde_json::{json, Value};
use std::sync::TryLockError;
use std::time::{Duration, Instant};

const LEGACY_SHOT_MIN_MS: u64 = 500;

fn unfit(what: &str) -> AgentError {
    AgentError::Remote { code: core_adb::ErrorCode::Failed, msg: what.to_string() }
}

struct Seen {
    nodes: Vec<UiNode>,
    screen: (i32, i32),
    rotation: i32,
}

impl DeviceManager {
    fn agent_shot(&self, id: &str, logged: bool) -> Result<Value, AgentError> {
        let automation = self.agent.automation(id);
        let guard = match automation.try_lock() {
            Err(TryLockError::WouldBlock) => return Err(AgentError::not_sent("automation is busy")),
            Err(TryLockError::Poisoned(e)) => e.into_inner(),
            Ok(g) => g,
        };
        let (f, took) = self.agent.shot(id, |a| {
            let h = a.hello()?;
            if !h.has(CAP_FRAME) || h.screen_w % 2 != 0 || h.screen_h % 2 != 0 || !fits_in_a_frame(h.screen_w, h.screen_h) {
                return Err(unfit("frame size"));
            }
            let f = a.frame(0, FrameFormat::Rgba, 100)?;
            if f.format != FrameFormat::Rgba || (f.w, f.h) != (h.screen_w, h.screen_h) {
                return Err(unfit("frame size"));
            }
            Ok(f)
        })?;
        drop(guard);
        let packing = Instant::now();
        let png = encode(f.w, f.h, &f.data).ok_or_else(|| unfit("frame data"))?;
        if logged {
            self.agent.log(&format!("device screenshot serial={id} via=agent frame={}ms png={}ms bytes={}", took.as_millis(), packing.elapsed().as_millis(), png.len()));
        }
        Ok(json!({"ok": true, "png": format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(&png)), "width": f.w, "height": f.h}))
    }

    fn shoot(&self, id: &str, logged: bool, limit: Duration) -> Value {
        let at = Instant::now();
        if !is_wifi_id(id) && self.adb.path.lock().unwrap().is_some() {
            if let Ok(v) = self.agent_shot(id, logged) {
                self.adb.used(id);
                return v;
            }
        }
        let left = limit.saturating_sub(at.elapsed()).as_millis() as u64;
        self.adb.screencap(id, left.max(LEGACY_SHOT_MIN_MS))
    }

    pub fn capture(&self, id: &str) -> Value {
        self.shoot(id, false, Duration::from_millis(TIMING.capture_ms))
    }

    pub fn screencap(&self, id: &str, limit_ms: Option<u64>) -> Value {
        let at = Instant::now();
        let r = self.ready_check(id);
        if !is_ok(&r) {
            return r;
        }
        let limit = Duration::from_millis(limit_ms.unwrap_or(TIMING.capture_ms).min(TIMING.capture_ms));
        self.shoot(id, true, limit.saturating_sub(at.elapsed()))
    }

    fn agent_nodes(&self, id: &str) -> Result<Seen, AgentError> {
        self.agent.read(id, |a| {
            let mut nodes = a.ui_tree(UI_VISIBLE_ONLY, UI_NODES_MAX as i32)?.nodes()?;
            if nodes.is_empty() {
                return Err(unfit("empty tree"));
            }
            hide_passwords(&mut nodes);
            let h = a.hello()?;
            Ok(Seen { nodes, screen: (h.screen_w, h.screen_h), rotation: h.rotation })
        })
    }

    fn legacy_dump(&self, id: &str) -> Value {
        if !self.agent.release(id) {
            return fail("timeout", "the device agent did not release UiAutomation");
        }
        self.adb.ui_dump(id)
    }

    pub fn dump(&self, id: &str) -> Value {
        let automation = self.agent.automation(id);
        let _held = automation.lock().unwrap_or_else(|e| e.into_inner());
        match self.agent_nodes(id) {
            Ok(Seen { nodes, screen, rotation }) => {
                self.adb.used(id);
                json!({"ok": true, "nodes": dump_nodes(&nodes, screen), "rotation": rotation})
            }
            Err(_) => self.legacy_dump(id),
        }
    }

    pub fn nodes(&self, id: &str) -> Result<(Vec<UiNode>, &'static str), Value> {
        let automation = self.agent.automation(id);
        let _held = automation.lock().unwrap_or_else(|e| e.into_inner());
        if let Ok(Seen { nodes, .. }) = self.agent_nodes(id) {
            self.adb.used(id);
            return Ok((nodes, "agent"));
        }
        let dump = self.legacy_dump(id);
        if is_ok(&dump) {
            Ok((from_dump(&dump), "adb"))
        } else {
            Err(dump)
        }
    }
}
