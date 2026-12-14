pub mod case_plan;
pub mod case_rec;
pub mod crash_sig;
pub mod scenario;
pub mod scn_run;
pub mod watch;
pub mod watch_state;

#[cfg(test)]
mod tests;

use crate::claude::Sys;
use crate::devices::manager::DeviceManager;
use crate::release_build::root_of;
use crate::{arg, Desk, DeskEnv};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const MODULE: &str = "qaLab";
pub const EVENT: &str = "ccm:qa-lab-event";

pub type Mask = Arc<dyn Fn(&str) -> String + Send + Sync>;

pub fn fail(code: &str) -> Value {
    json!({"ok": false, "error": code})
}

pub fn qa_dir(root: &str) -> PathBuf {
    Path::new(root).join(".jin").join("qa")
}

pub fn clean_label(raw: &str) -> String {
    raw.chars().filter(|c| !c.is_control()).take(64).collect::<String>().trim().to_string()
}

fn masker() -> Mask {
    let sys = Sys::from_env();
    let (home, platform) = (sys.home.clone(), sys.platform());
    Arc::new(move |s: &str| core_sources::mask::mask_secrets(s, &home, platform))
}

pub fn register(desk: &mut Desk, m: &Arc<DeviceManager>, env: &DeskEnv) {
    let mask = masker();
    let scn = scn_run::Scenarios::new(m.clone(), desk.emitter(), mask.clone());
    let cases = case_rec::Cases::new(m.clone(), desk.emitter(), mask.clone());
    let watch = watch::Watch::new(m.clone(), desk.emitter(), desk.host_link(), desk.caller(), mask, &env.data_dir);
    let (s, c, w) = (scn.clone(), cases.clone(), watch.clone());
    desk.on_close(Arc::new(move || {
        s.dispose();
        c.dispose();
        w.dispose();
    }));

    macro_rules! rooted {
        ($ch:expr, $x:ident, $f:expr) => {{
            let $x = $x.clone();
            desk.on(MODULE, $ch, move |ctx, args| {
                let req = arg(args, 0);
                Ok(match root_of(ctx, req.get("root").unwrap_or(&Value::Null)) {
                    Ok(root) => $f(&$x, &root, req),
                    Err(v) => v,
                })
            });
        }};
    }

    rooted!("ccm:qa-scn-list", scn, |s: &Arc<scn_run::Scenarios>, root: &str, _req: &Value| s.list(root));
    rooted!("ccm:qa-scn-run", scn, |s: &Arc<scn_run::Scenarios>, root: &str, req: &Value| s.run(root, req));
    rooted!("ccm:qa-scn-stop", scn, |s: &Arc<scn_run::Scenarios>, root: &str, _req: &Value| s.stop(root));
    rooted!("ccm:qa-scn-image", scn, |s: &Arc<scn_run::Scenarios>, root: &str, req: &Value| s.image(root, &req["path"]));
    rooted!("ccm:qa-scn-export", scn, |s: &Arc<scn_run::Scenarios>, root: &str, req: &Value| s.export(root, req));

    rooted!("ccm:qa-case-start", cases, |c: &Arc<case_rec::Cases>, root: &str, req: &Value| c.start(root, req));
    rooted!("ccm:qa-case-list", cases, |c: &Arc<case_rec::Cases>, root: &str, _req: &Value| c.list(root));
    rooted!("ccm:qa-case-read", cases, |c: &Arc<case_rec::Cases>, root: &str, req: &Value| c.read(root, &req["stamp"]));
    let (cs, caller) = (cases.clone(), desk.caller());
    desk.on(MODULE, "ccm:qa-case-send", move |ctx, args| {
        let req = arg(args, 0);
        let root = match root_of(ctx, req.get("root").unwrap_or(&Value::Null)) {
            Ok(r) => r,
            Err(v) => return Ok(v),
        };
        let Some(file) = cs.case_file(&root, &req["stamp"]) else { return Ok(fail("missing")) };
        let caption: String = req["caption"].as_str().unwrap_or("").chars().filter(|c| !c.is_control() || *c == '\n').take(1000).collect();
        Ok(match caller.call(ctx, "desk:tg-report", json!([{"cwd": root, "text": caption, "file": crate::util::path_str(&file)}])) {
            Ok(v) if v.is_object() => v,
            _ => fail("unavailable"),
        })
    });
    let cs = cases.clone();
    desk.on(MODULE, "ccm:qa-case-state", move |_, _| Ok(cs.state()));
    let cs = cases.clone();
    desk.on(MODULE, "ccm:qa-case-mark", move |_, args| {
        let req = arg(args, 0);
        Ok(cs.mark(req["device"].as_str().unwrap_or(""), req["note"].as_str().unwrap_or("")))
    });
    let cs = cases.clone();
    desk.on(MODULE, "ccm:qa-case-stop", move |_, args| {
        let req = arg(args, 0);
        Ok(cs.stop(req["device"].as_str().unwrap_or(""), req["note"].as_str().unwrap_or("")))
    });
    let cs = cases;
    desk.on(MODULE, "ccm:qa-case-cancel", move |_, args| Ok(cs.cancel(arg(args, 0)["device"].as_str().unwrap_or(""))));

    let w = watch.clone();
    desk.on(MODULE, "ccm:qa-watch-state", move |_, _| Ok(w.state()));
    let w = watch.clone();
    desk.on(MODULE, "ccm:qa-watch-set", move |_, args| {
        let req = arg(args, 0);
        let Some(device) = req["device"].as_str().filter(|d| crate::devices::ipc::is_id(&json!(d))) else { return Ok(fail("device")) };
        let Some(on) = req["on"].as_bool() else { return Ok(fail("invalid")) };
        Ok(w.set(device, on, req["label"].as_str().unwrap_or("")))
    });
    let w = watch;
    desk.on(MODULE, "ccm:qa-watch-clear", move |_, args| {
        let key = arg(args, 0)["key"].as_str().filter(|k| !k.is_empty() && k.len() <= 4000);
        Ok(w.clear(key))
    });
}
