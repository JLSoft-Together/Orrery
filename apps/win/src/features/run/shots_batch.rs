use crate::ui::i18n::{base_args, t};
use crate::ui::kit::Step;
use crate::vm::channels::{Channels, Reply, str_of};
use gpui::App;
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub const SETTLE: Duration = Duration::from_secs(2);
const FONT_LARGE: f64 = 1.3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShotVariant {
    #[default]
    Current,
    Light,
    Dark,
    Font,
}

impl ShotVariant {
    pub(super) const ALL: [ShotVariant; 4] = [ShotVariant::Current, ShotVariant::Light, ShotVariant::Dark, ShotVariant::Font];

    pub fn id(self) -> &'static str {
        match self {
            ShotVariant::Current => "current",
            ShotVariant::Light => "light",
            ShotVariant::Dark => "dark",
            ShotVariant::Font => "font",
        }
    }

    pub(super) fn key(self) -> &'static str {
        match self {
            ShotVariant::Current => "run.shots.current",
            ShotVariant::Light => "run.shots.light",
            ShotVariant::Dark => "run.shots.dark",
            ShotVariant::Font => "run.shots.font",
        }
    }

    pub(super) fn apply_args(self, serial: &str) -> Option<Value> {
        match self {
            ShotVariant::Current => None,
            ShotVariant::Light => Some(json!({ "op": "apply", "id": serial, "night": false })),
            ShotVariant::Dark => Some(json!({ "op": "apply", "id": serial, "night": true })),
            ShotVariant::Font => Some(json!({ "op": "apply", "id": serial, "fontScale": FONT_LARGE })),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Apply,
    Settle,
    Shoot,
    Restore,
}

#[derive(Clone, Debug)]
pub(super) struct Batch {
    pub(super) ids: Vec<String>,
    pub(super) at: usize,
    pub(super) phase: Phase,
    pub(super) variant: ShotVariant,
}

impl Batch {
    pub(super) fn first(variant: ShotVariant) -> Phase {
        if variant == ShotVariant::Current { Phase::Shoot } else { Phase::Apply }
    }

    pub(super) fn serial(&self) -> &str {
        &self.ids[self.at]
    }

    pub(super) fn step(&self) -> Step {
        let serial = self.serial();
        match self.phase {
            Phase::Apply => self.variant.apply_args(serial).map_or(Step::Nothing, |a| Step::Call { channel: "ccm:dev-variant", args: vec![a] }),
            Phase::Settle => Step::Delay { tag: "settle", wait: SETTLE },
            Phase::Shoot => Step::Call { channel: "ccm:dev-screencap", args: vec![json!(serial)] },
            Phase::Restore => Step::Call { channel: "ccm:dev-variant", args: vec![restore_args(serial)] },
        }
    }
}

pub(super) struct Guarded {
    pub(super) inner: Arc<dyn Channels>,
    pub(super) closed: Arc<AtomicBool>,
}

pub(super) fn restore_args(serial: &str) -> Value {
    json!({ "op": "restore", "id": serial })
}

impl Channels for Guarded {
    fn call(&self, channel: &str, args: &[Value]) -> Reply {
        let apply = args.first().filter(|a| channel == "ccm:dev-variant" && a["op"] == "apply").and_then(|a| a["id"].as_str());
        let guarded = apply.is_some() || matches!(channel, "ccm:run-start" | "ccm:dev-install" | "ccm:dev-open-app");
        if guarded && self.closed.load(Ordering::SeqCst) {
            return Ok(json!({ "ok": false, "error": "cancelled" }));
        }
        let reply = self.inner.call(channel, args);
        if self.closed.load(Ordering::SeqCst) {
            if let Some(serial) = apply {
                let _ = self.inner.call(channel, &[restore_args(serial)]);
            }
            if let Some(session) = reply.as_ref().ok().filter(|_| channel == "ccm:run-start").and_then(|v| str_of(v, "sessionId")) {
                let _ = self.inner.call("ccm:run-stop", &[json!(session)]);
            }
        }
        reply
    }
}

pub(super) fn changed_nothing(v: &Value) -> bool {
    match str_of(v, "error") {
        Some("adb-missing" | "not-connected" | "read-failed" | "save-failed" | "denied" | "invalid") => true,
        Some("apply-failed") => str_of(v, "detail") == Some("restored"),
        _ => false,
    }
}

pub(super) fn error_text(code: &str, cx: &App) -> String {
    match code {
        "read-failed" | "save-failed" | "apply-failed" | "restore-failed" | "corrupt" => t(cx, &format!("run.shots.err.{code}")).to_string(),
        "adb-missing" | "capture-failed" | "denied" | "invalid" | "not-connected" | "secure" | "timeout" | "unsupported" => base_args(cx, &format!("devices.error.{code}"), &[]).to_string(),
        _ => t(cx, "run.shots.err.unknown").to_string(),
    }
}

