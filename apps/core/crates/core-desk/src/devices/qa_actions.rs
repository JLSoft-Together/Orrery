use super::adb::{fail, Adb};
use super::install::{clean_apk, guarded, install};
use super::ipc::{denied, invalid, is_id, MODULE};
use super::manager::DeviceManager;
use super::parse::{err, err_detail, ok};
use super::toggles::{is_package, parse_launch, sh_quote};
use crate::run::parse::parse_resolved_activity;
use crate::{arg, Desk, DeskError};
use serde_json::{json, Value};
use std::sync::Arc;

pub const LAUNCHER: &str = "android.intent.category.LAUNCHER";
pub const CLEAR_MS: u64 = 30_000;
pub const UNINSTALL_MS: u64 = 60_000;
pub const LAUNCH_MS: u64 = 20_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Removed {
    Done,
    Absent,
    Failed,
}

pub fn clear_ok(out: &str) -> bool {
    out.lines().any(|l| l.trim() == "Success")
}

pub fn uninstall_outcome(out: &str) -> Removed {
    if out.lines().any(|l| l.trim() == "Success") {
        return Removed::Done;
    }
    let low = out.to_lowercase();
    if low.contains("unknown package") || low.contains("not installed") || out.contains("DELETE_FAILED_INTERNAL_ERROR") {
        return Removed::Absent;
    }
    Removed::Failed
}

pub fn launch_component(out: &str, pkg: &str) -> Option<String> {
    let c = parse_resolved_activity(out, pkg)?;
    let (head, tail) = c.split_once('/')?;
    let fine = |s: &str| !s.is_empty() && s.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '$'));
    (fine(head) && fine(tail)).then_some(c)
}

fn shell(adb: &Adb, id: &str, args: Vec<String>, ms: u64) -> Result<String, Value> {
    match adb.shell(id, &args, Some(ms)) {
        None => Err(err("adb-missing")),
        Some(r) if r.timed_out => Err(err("timeout")),
        Some(r) => Ok(r.out),
    }
}

fn confirmed(adb: &Adb, ask: Value) -> bool {
    matches!(adb.host.call("devices.confirm", ask), Ok(Value::Bool(true)))
}

pub fn open_app(adb: &Adb, id: &str, pkg: &str) -> Value {
    let resolve = ["cmd", "package", "resolve-activity", "--brief", "-c", LAUNCHER].iter().map(|s| s.to_string()).chain([sh_quote(pkg)]).collect();
    let out = match shell(adb, id, resolve, LAUNCH_MS) {
        Ok(o) => o,
        Err(e) => return e,
    };
    let Some(component) = launch_component(&out, pkg) else { return err("no-launcher") };
    let start = ["am", "start", "-W", "-n"].iter().map(|s| s.to_string()).chain([component]).collect();
    let out = match shell(adb, id, start, LAUNCH_MS) {
        Ok(o) => o,
        Err(e) => return e,
    };
    match parse_launch(&out) {
        (true, _) => ok(),
        (false, detail) => err_detail("launch-failed", &detail.unwrap_or_default()),
    }
}

pub fn clear_data(adb: &Adb, id: &str, name: &str, pkg: &str) -> Value {
    if !confirmed(adb, json!({"kind": "clear-data", "serial": id, "name": name, "pkg": pkg})) {
        return err("cancelled");
    }
    match shell(adb, id, vec!["pm".into(), "clear".into(), sh_quote(pkg)], CLEAR_MS) {
        Ok(out) if clear_ok(&out) => ok(),
        Ok(out) => fail("clear-failed", &out),
        Err(e) => e,
    }
}

pub fn reinstall(adb: &Adb, id: &str, name: &str, pkg: &str, apk: &str) -> Value {
    if !confirmed(adb, json!({"kind": "reinstall", "serial": id, "name": name, "pkg": pkg})) {
        return err("cancelled");
    }
    let Some(r) = adb.run(&["-s", id, "uninstall", pkg], UNINSTALL_MS) else { return err("adb-missing") };
    if r.timed_out {
        return err("timeout");
    }
    if uninstall_outcome(&r.out) == Removed::Failed {
        return fail("uninstall-failed", &r.out);
    }
    install(adb, id, apk)
}

fn pkg_arg(v: &Value) -> Option<&str> {
    v.as_str().filter(|p| is_package(p))
}

pub fn register(desk: &mut Desk, m: &Arc<DeviceManager>) {
    let mm = m.clone();
    desk.on(MODULE, "ccm:dev-open-app", move |_, args| {
        Ok::<Value, DeskError>(match pkg_arg(arg(args, 1)) {
            Some(pkg) => guarded(&mm, arg(args, 0), |adb, id| open_app(adb, id, pkg)),
            None if is_id(arg(args, 0)) => invalid(),
            None => denied(),
        })
    });
    let mm = m.clone();
    desk.on(MODULE, "ccm:dev-clear-data", move |_, args| {
        Ok::<Value, DeskError>(match pkg_arg(arg(args, 1)) {
            Some(pkg) => guarded(&mm, arg(args, 0), |adb, id| clear_data(adb, id, &mm.name_of(id), pkg)),
            None if is_id(arg(args, 0)) => invalid(),
            None => denied(),
        })
    });
    let mm = m.clone();
    desk.on(MODULE, "ccm:dev-reinstall", move |_, args| {
        Ok::<Value, DeskError>(match (pkg_arg(arg(args, 1)), clean_apk(arg(args, 2))) {
            (Some(pkg), Some(apk)) => guarded(&mm, arg(args, 0), |adb, id| reinstall(adb, id, &mm.name_of(id), pkg, apk)),
            _ if is_id(arg(args, 0)) => invalid(),
            _ => denied(),
        })
    });
}
