use std::path::Path;
use std::sync::{Arc, Weak};

use core_desk::{Ctx, Desk, DeskEnv, DeskError, DeskIo};
use serde_json::{json, Value};

use crate::core::HostCore;

pub type HostCall = Arc<dyn Fn(Option<&str>, &str, &Value) -> Result<Value, String> + Send + Sync>;
pub type EmitHook = Arc<dyn Fn(&str, &Value) + Send + Sync>;

pub const RUN_EVENT: &str = "ccm:run-event";

pub fn env_for(data_dir: &Path, version: &str) -> DeskEnv {
    let mut env = DeskEnv::from_env();
    env.data_dir = data_dir.to_path_buf();
    if std::env::var("CCM_APP_VERSION").map_or(true, |v| v.trim().is_empty()) {
        version.clone_into(&mut env.app_version);
    }
    env
}

pub fn boot(env: &DeskEnv) -> Desk {
    let desk = Desk::standard(env);
    if let Err(e) = desk.dispatch("desk:backup-apply-pending", Value::Null) {
        eprintln!("[shell] backup apply pending: {e}");
    }
    desk
}

pub fn goes_to_remote(event: &str) -> bool {
    event == core_desk::prompts::CHANGED || event == RUN_EVENT
}

pub fn goes_to_serve(event: &str, payload: &Value, toast_native: bool) -> bool {
    toast_native && event == core_desk::disk::ALERT_EVENT && payload.get("first") != Some(&Value::Bool(true))
}

pub fn allow_answer(allow: Option<&str>, method: &str, params: &Value) -> Option<Value> {
    let project = allow.filter(|p| Path::new(p).is_absolute())?;
    if method != "preview.allowed" || params.get("path").and_then(Value::as_str) != Some(project) {
        return None;
    }
    Some(json!({ "real": project, "roots": [] }))
}

pub fn is_page_channel(channel: &str) -> bool {
    channel.starts_with("ccm:")
}

pub fn error_text(e: DeskError) -> String {
    match e {
        DeskError::UnknownChannel(c) => format!("not ported: {c}"),
        other => other.to_string(),
    }
}

pub fn wire(core: &Arc<HostCore>, desk: Desk, host: HostCall, on_emit: EmitHook) {
    let sink = Arc::downgrade(core);
    desk.set_sink(Arc::new(move |event, payload| {
        if let Some(core) = sink.upgrade() {
            core.emit(event, payload);
        }
    }));
    let back: Weak<HostCore> = Arc::downgrade(core);
    desk.set_host(Arc::new(move |method, params| match back.upgrade() {
        Some(core) => core.host_call(None, method, &params).map_err(DeskError::Host),
        None => Err(DeskError::Host("stopped".into())),
    }));
    core.install_desk(desk, host, on_emit);
}

struct Io<'a> {
    core: &'a HostCore,
    caller: Option<&'a str>,
    allow: Option<&'a str>,
}

impl DeskIo for Io<'_> {
    fn emit(&self, event: &str, payload: Value) {
        self.core.emit(event, payload);
    }

    fn host(&self, _req: u64, method: &str, params: Value) -> Result<Value, DeskError> {
        if let Some(v) = allow_answer(self.allow, method, &params) {
            return Ok(v);
        }
        self.core.host_call(self.caller, method, &params).map_err(DeskError::Host)
    }
}

impl HostCore {
    pub fn call_desk(&self, caller: Option<&str>, channel: &str, args: Value) -> Result<Value, String> {
        self.desk_inside(caller, None, channel, args)
    }

    pub fn call_inside(&self, channel: &str, args: Value) -> Result<Value, String> {
        self.desk_inside(None, None, channel, args)
    }

    pub fn call_inside_allowing(&self, channel: &str, args: Value, project: &str) -> Result<Value, String> {
        self.desk_inside(None, Some(project), channel, args)
    }

    fn desk_inside(&self, caller: Option<&str>, allow: Option<&str>, channel: &str, args: Value) -> Result<Value, String> {
        let Some(desk) = self.desk() else {
            return Err(format!("not ported: {channel}"));
        };
        let io = Io { core: self, caller, allow };
        desk.dispatch_with(&Ctx::new(&io, 0), channel, args).map_err(error_text)
    }
}

#[cfg(test)]
mod tests;
