use crate::error::UiError;
use crate::hostcall::host_error;
use host_core::ipc::CallerPage;
use host_core::HostCore;
use serde_json::Value;

pub const CHANNEL: &str = host_core::adopt::CHANNEL;
pub const EVENT: &str = host_core::adopt::ADOPT_EVENT;
pub const OPS: [&str; 8] = ["list", "external", "flows", "start", "confirm", "cancel", "wait", "op"];
pub const PLANS: [&str; 4] = ["idle", "busy", "asking", "gone"];
pub const STAGES: [&str; 6] = ["waiting", "asking", "stopping", "open", "failed", "canceled"];
pub const ERRORS: [&str; 16] = ["notFound", "inPane", "provider", "noSession", "noCwd", "noPid", "self", "unavailable", "newTurn", "pid", "session", "timeout", "stuck", "denied", "stopping", "op"];

pub fn channels() -> Vec<&'static str> {
    vec![CHANNEL]
}

pub fn call(core: &HostCore, req: Value) -> Result<Value, UiError> {
    host_core::ipc::dispatch(core, CallerPage::Main, CHANNEL, &[req]).map_err(|e| host_error(&e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_contract_lists_every_plan_stage_and_error_once() {
        let mut all: Vec<&str> = PLANS.iter().chain(STAGES.iter()).copied().collect();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), 9);
        let mut e = ERRORS.to_vec();
        e.sort_unstable();
        e.dedup();
        assert_eq!(e.len(), ERRORS.len());
        assert_eq!(channels(), ["ccm:session-adopt"]);
        assert_eq!(EVENT, "ccm:session-adopt-event");
    }
}
