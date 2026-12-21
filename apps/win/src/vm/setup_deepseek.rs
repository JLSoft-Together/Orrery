use core_vm::deepseek::gate::{DeepSeekStatus, SetupStep, SetupStepId, SetupStepState, SyncState, auto_sync_after_login, setup_steps};
use serde_json::{Value, json};

pub const STATUS: &str = "ccm:deepseek-status";
pub const INSTALL: &str = "ccm:deepseek-install";
pub const CANCEL: &str = "ccm:deepseek-cancel";
pub const LOGIN: &str = "ccm:deepseek-login";
pub const LOGOUT: &str = "ccm:deepseek-logout";
pub const TELEMETRY: &str = "ccm:deepseek-telemetry";
pub const SYNC: &str = "ccm:deepseek-sync";

pub fn parse(v: &Value) -> DeepSeekStatus {
    let s = |k: &str| v.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned);
    let b = |k: &str| v.get(k).and_then(Value::as_bool);
    DeepSeekStatus {
        installed: b("installed").unwrap_or(false),
        needs_download: b("needsDownload").unwrap_or(false),
        version: s("version"),
        logged_in: b("loggedIn"),
        telemetry: b("telemetry"),
        install_route: s("installRoute"),
        origin: s("origin"),
        sync: match s("sync").as_deref() {
            Some("current") => SyncState::Current,
            Some("stale") => SyncState::Stale,
            _ => SyncState::Never,
        },
        synced_at: v.get("syncedAt").and_then(Value::as_f64).map(|f| f as i64),
        busy: s("busy"),
    }
}

pub fn steps(s: &DeepSeekStatus) -> Vec<SetupStep> {
    setup_steps(Some(s))
}

pub fn should_sync(s: &DeepSeekStatus) -> bool {
    auto_sync_after_login(Some(s))
}

pub fn step_key(id: SetupStepId) -> &'static str {
    match id {
        SetupStepId::Install => "w9.ds.step.install",
        SetupStepId::Login => "w9.ds.step.login",
        SetupStepId::Sync => "w9.ds.step.sync",
    }
}

pub fn step_done(st: SetupStepState) -> bool {
    st == SetupStepState::Done
}

pub fn sync_key(s: SyncState) -> &'static str {
    match s {
        SyncState::Never => "w9.ds.sync.never",
        SyncState::Current => "w9.ds.sync.current",
        SyncState::Stale => "w9.ds.sync.stale",
    }
}

pub fn key_args(key: &str) -> Vec<Value> {
    vec![json!(key)]
}

pub fn silent(code: &str) -> bool {
    code == "cancelled"
}

pub fn err_key(code: &str) -> &'static str {
    match code {
        "badInput" => "w9.ds.err.badInput",
        "notInstalled" => "w9.ds.err.notInstalled",
        "timeout" => "w9.ds.err.timeout",
        "busy" => "w9.ds.err.busy",
        "noInstaller" | "notFound" => "w9.ds.err.noInstaller",
        "installed" => "w9.ds.err.installed",
        _ => "w9.ds.err.failed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_tolerates_float_times_and_maps_sync() {
        let s = parse(&json!({"installed": true, "version": "1.2.0", "loggedIn": false, "telemetry": true, "sync": "stale", "syncedAt": 1.7e12, "busy": null}));
        assert!(s.installed && s.logged_in == Some(false));
        assert_eq!(s.sync, SyncState::Stale);
        assert_eq!(s.synced_at, Some(1_700_000_000_000));
        assert_eq!(sync_key(s.sync), "w9.ds.sync.stale");
        let st = steps(&s);
        assert!(step_done(st[0].state) && !step_done(st[1].state));
        assert_eq!(st[1].state, SetupStepState::Next);
        assert_eq!(step_key(st[2].id), "w9.ds.step.sync");
    }

    #[test]
    fn sync_after_first_login_only() {
        let s = parse(&json!({"installed": true, "loggedIn": true, "sync": "never"}));
        assert!(should_sync(&s));
        assert!(!should_sync(&parse(&json!({"installed": true, "loggedIn": true, "sync": "current"}))));
        assert!(!should_sync(&parse(&json!({}))));
    }

    #[test]
    fn errors() {
        assert!(silent("cancelled"));
        assert_eq!(err_key("notFound"), "w9.ds.err.noInstaller");
        assert_eq!(err_key("x"), "w9.ds.err.failed");
        assert_eq!(key_args("k"), vec![json!("k")]);
    }
}
