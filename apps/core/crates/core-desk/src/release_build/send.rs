use super::fail;
use super::plan::clean_caption;
use crate::apk::analyze::is_apk_name;
use crate::js;
use crate::preview::paths::{is_absolute, is_within, real_or_null};
use crate::telegram::parse::is_secret_file_name;
use crate::{Caller, Ctx};
use serde_json::{json, Value};

const DEVICE_MAX: usize = 128;
const VERSION_MAX: usize = 40;
const CHANGELOG_MAX: usize = 600;

pub fn file_in(root: &str, path: &Value) -> Result<String, Value> {
    let Some(p) = path.as_str().filter(|s| js::len(s) <= 4096 && is_absolute(s) && is_apk_name(s)) else { return Err(fail("invalid")) };
    let Some(real) = real_or_null(p) else { return Err(fail("missing")) };
    if !is_apk_name(&real) || is_secret_file_name(&crate::util::basename(&real)) {
        return Err(fail("invalid"));
    }
    if !is_within(root, &real) {
        return Err(fail("outside"));
    }
    Ok(real)
}

pub fn target_of(to: &Value, path: &str, device: &Value) -> Result<(&'static str, Option<String>), &'static str> {
    match to.as_str() {
        Some("telegram") => Ok(("telegram", None)),
        Some("phone") if path.to_ascii_lowercase().ends_with(".apk") => Ok(("phone", None)),
        Some("phone") => Err("notApk"),
        Some("usb") => {
            if !path.to_ascii_lowercase().ends_with(".apk") {
                return Err("notApk");
            }
            let id = device.as_str().filter(|d| !d.is_empty() && d.len() <= DEVICE_MAX && !d.chars().any(char::is_control)).ok_or("device")?;
            Ok(("usb", Some(id.to_string())))
        }
        _ => Err("invalid"),
    }
}

pub fn send(ctx: &Ctx, caller: &Caller, req: &Value) -> Value {
    let root = match super::root_of(ctx, req.get("root").unwrap_or(&Value::Null)) {
        Ok(r) => r,
        Err(v) => return v,
    };
    let file = match file_in(&root, &req["path"]) {
        Ok(f) => f,
        Err(v) => return v,
    };
    let (to, device) = match target_of(&req["to"], &file, &req["device"]) {
        Ok(x) => x,
        Err(e) => return fail(e),
    };
    if to == "phone" {
        return to_phone(ctx, caller, &root, &file, req);
    }
    let res = match to {
        "telegram" => {
            let caption = clean_caption(req["caption"].as_str().unwrap_or(""));
            caller.call(ctx, "desk:tg-report", json!([{"cwd": root, "text": caption, "file": file}]))
        }
        _ => caller.call(ctx, "ccm:dev-install", json!([device, file])),
    };
    match res {
        Ok(v) if v.is_object() => {
            let mut out = v;
            out["to"] = json!(to);
            out
        }
        _ => fail("unavailable"),
    }
}

pub fn phone_args(root: &str, file: &str, req: &Value) -> Value {
    let text = |k: &str, max: usize| req[k].as_str().map(|s| js::slice(s, max)).unwrap_or_default();
    json!({"root": root, "path": file, "version": text("version", VERSION_MAX), "changelog": text("changelog", CHANGELOG_MAX)})
}

fn to_phone(ctx: &Ctx, caller: &Caller, root: &str, file: &str, req: &Value) -> Value {
    if let Ok(check) = caller.call(ctx, "ccm:build-check", json!([{"root": root, "path": file, "cached": true}])) {
        if check["blocked"] == json!(true) {
            return fail("blocked");
        }
    }
    let mut out = match ctx.host("remote.offerFile", phone_args(root, file, req)) {
        Ok(v) if v.is_object() => v,
        _ => return fail("unavailable"),
    };
    out["to"] = json!("phone");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_are_checked() {
        assert_eq!(target_of(&json!("telegram"), "/p/a.aab", &Value::Null), Ok(("telegram", None)));
        assert_eq!(target_of(&json!("usb"), "/p/a.aab", &json!("emu-1")), Err("notApk"));
        assert_eq!(target_of(&json!("usb"), "/p/a.apk", &Value::Null), Err("device"));
        assert_eq!(target_of(&json!("usb"), "/p/a.APK", &json!("R5CT")), Ok(("usb", Some("R5CT".into()))));
        assert_eq!(target_of(&json!("phone"), "/p/a.apk", &Value::Null), Ok(("phone", None)));
        assert_eq!(target_of(&json!("phone"), "/p/a.aab", &Value::Null), Err("notApk"));
        assert_eq!(target_of(&json!("email"), "/p/a.apk", &Value::Null), Err("invalid"));
    }

    #[test]
    fn phone_args_carry_only_root_file_and_cut_texts() {
        let v = phone_args("/r", "/r/a.apk", &json!({"version": "1.2.3 (4)", "changelog": "x".repeat(900), "path": "/other"}));
        assert_eq!(v["path"], "/r/a.apk");
        assert_eq!(v["version"], "1.2.3 (4)");
        assert_eq!(v["changelog"].as_str().unwrap().len(), CHANGELOG_MAX);
        assert_eq!(phone_args("/r", "/r/a.apk", &json!({}))["version"], "");
    }

    #[test]
    fn files_must_be_builds_inside_the_root() {
        let d = std::env::temp_dir().join(format!("ccm-relsend-{}", crate::util::uuid()));
        std::fs::create_dir_all(&d).unwrap();
        let root = real_or_null(&d.to_string_lossy()).unwrap();
        let apk = d.join("app-release.apk");
        std::fs::write(&apk, "x").unwrap();
        assert!(file_in(&root, &json!(apk.to_string_lossy())).is_ok());
        assert_eq!(file_in(&root, &json!("relative.apk")), Err(fail("invalid")));
        assert_eq!(file_in(&root, &json!(d.join("missing.apk").to_string_lossy())), Err(fail("missing")));
        let other = std::env::temp_dir().join(format!("ccm-relsend-out-{}.apk", crate::util::uuid()));
        std::fs::write(&other, "x").unwrap();
        assert_eq!(file_in(&root, &json!(other.to_string_lossy())), Err(fail("outside")));
        let _ = std::fs::remove_file(other);
        let _ = std::fs::remove_dir_all(d);
    }
}
