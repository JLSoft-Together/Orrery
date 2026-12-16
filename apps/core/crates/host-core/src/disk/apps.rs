use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use crate::core::HostCore;

use crate::disk::apps_left::{self as left, Hit, LeftApp, Query, Root};
use crate::disk::apps_reg::{self as reg, App};
use crate::disk::guard::{self as guard, GuardContext, Plat, RealIo};
use crate::text::disk::{delete_box, Ask};
use crate::sync::lock;

mod ops;
mod leftovers;

pub const CHANNELS: [&str; 5] = ["ccm:diskapps-list", "ccm:diskapps-uninstall", "ccm:diskapps-leftovers", "ccm:diskapps-delete", "ccm:diskapps-settings"];
const REMOVED_MAX: usize = 20;
const MAX_LEFTOVER_DELETE: usize = 200;
const MAX_INDEX_PATHS: usize = 2000;

pub fn handles(channel: &str) -> bool {
    CHANNELS.contains(&channel)
}

pub struct Text {
    pub uninstall_title: String,
    pub uninstall_detail: String,
    pub uninstall_confirm: &'static str,
    pub cancel: &'static str,
}

pub fn uninstall_text(locale: &str, name: &str, cmd: &str) -> Text {
    if locale == "en" {
        Text { uninstall_title: format!("Uninstall {name}?"), uninstall_detail: format!("Orrery will start the app's own uninstaller with this command:\n\n{cmd}\n\nThe uninstaller may ask for administrator rights. Nothing else is run."), uninstall_confirm: "Start uninstaller", cancel: "Cancel" }
    } else {
        Text { uninstall_title: format!("Gỡ {name}?"), uninstall_detail: format!("Orrery sẽ mở trình gỡ của chính app này bằng lệnh:\n\n{cmd}\n\nTrình gỡ có thể xin quyền quản trị. Không chạy lệnh nào khác."), uninstall_confirm: "Mở trình gỡ", cancel: "Huỷ" }
    }
}

pub fn trash_text(locale: &str, name: &str, path: &str) -> Text {
    if locale == "en" {
        Text { uninstall_title: format!("Move {name} to the Trash?"), uninstall_detail: format!("{path}\n\nApp data in ~/Library stays until you clean leftovers."), uninstall_confirm: "Move to Trash", cancel: "Cancel" }
    } else {
        Text { uninstall_title: format!("Chuyển {name} vào Thùng rác?"), uninstall_detail: format!("{path}\n\nDữ liệu app trong ~/Library vẫn còn cho tới khi bạn dọn sót."), uninstall_confirm: "Chuyển vào Thùng rác", cancel: "Huỷ" }
    }
}

#[derive(Default)]
struct Store {
    apps: Vec<App>,
    seen: Vec<App>,
    leftovers: HashMap<String, Vec<Hit>>,
}

pub struct DiskApps {
    core: Weak<HostCore>,
    data_dir: PathBuf,
    plat: Plat,
    env: HashMap<String, String>,
    reg_fixture: Option<PathBuf>,
    roots: Vec<Root>,
    mac_roots: Vec<String>,
    self_bundle: Option<String>,
    auto_confirm: bool,
    store: Mutex<Store>,
    listing: Mutex<()>,
    busy: AtomicBool,
}

fn e2e_on() -> bool {
    cfg!(debug_assertions) || crate::config::e2e_isolated()
}

fn e2e_var(name: &str) -> Option<String> {
    if !e2e_on() {
        return None;
    }
    std::env::var(format!("CCM_E2E_{name}")).ok().map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

fn json_list(list: &[App]) -> Value {
    json!(list.iter().map(App::to_json).collect::<Vec<_>>())
}

fn delete_fail(permanent: bool, reason: &str) -> Value {
    json!({ "done": [], "failed": [{ "path": "", "reason": reason }], "freed": 0, "permanent": permanent })
}

fn self_bundle() -> Option<String> {
    let exe = std::env::current_exe().ok()?.to_string_lossy().into_owned();
    let i = exe.find(".app/")?;
    (i > 0).then(|| exe[..i + 4].to_owned())
}

fn build(core: &HostCore) -> Arc<DiskApps> {
    let plat = Plat::host();
    let env = reg::env_map();
    let home = crate::disk::map::home_of(core);
    let roots = match (e2e_var("DISKAPPS_ROOTS"), plat) {
        (Some(fake), Plat::Mac) => left::mac_roots(&fake),
        (Some(fake), _) => left::windows_roots(Some(guard::join(&fake, "Roaming", plat)), Some(guard::join(&fake, "Local", plat)), Some(guard::join(&fake, "ProgramData", plat))),
        (None, Plat::Mac) => left::mac_roots(&home),
        (None, Plat::Win) => left::windows_roots(env.get("appdata").cloned(), env.get("localappdata").cloned(), env.get("programdata").cloned()),
        (None, Plat::Linux) => Vec::new(),
    };
    Arc::new(DiskApps {
        core: core.weak(),
        data_dir: core.data_dir.clone(),
        plat,
        reg_fixture: if plat == Plat::Win { e2e_var("DISKAPPS_REG").map(PathBuf::from) } else { None },
        roots,
        mac_roots: vec!["/Applications".into(), format!("{}/Applications", home.trim_end_matches('/'))],
        self_bundle: if plat == Plat::Mac { self_bundle() } else { None },
        auto_confirm: e2e_var("DISKAPPS_CONFIRM").as_deref() == Some("1"),
        env,
        store: Mutex::new(Store::default()),
        listing: Mutex::new(()),
        busy: AtomicBool::new(false),
    })
}

fn service(core: &HostCore) -> Arc<DiskApps> {
    core.disk.apps.get_or_init(|| build(core)).clone()
}

pub fn dispatch(core: &HostCore, channel: &str, args: &[Value]) -> Result<Value, String> {
    if !handles(channel) {
        return Err(format!("not ported: {channel}"));
    }
    let s = service(core);
    let a = args.first().cloned().unwrap_or(Value::Null);
    let id = a.get("id").cloned().unwrap_or(Value::Null);
    Ok(match channel {
        "ccm:diskapps-list" => s.list(),
        "ccm:diskapps-uninstall" => s.uninstall(&id),
        "ccm:diskapps-leftovers" => s.scan_leftovers(&id),
        "ccm:diskapps-delete" => s.delete_leftovers(&a),
        _ => json!(s.open_settings()),
    })
}

#[cfg(test)]
#[path = "apps_tests.rs"]
mod tests;
