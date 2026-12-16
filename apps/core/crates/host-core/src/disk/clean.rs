use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use serde::Serialize;
use serde_json::{json, Map, Value};
use crate::core::HostCore;
use crate::ui::UserDir;

use crate::disk::clean_dev::{self as dev, DockerDeps, JunkHit, SdkDeps};
use crate::disk::clean_sys::{self as sys, SysDeps};
use crate::disk::clean_text::{bin_box, command_box, one_tap_box, BoxN};
use crate::disk::guard::{self as guard, GuardContext, Plat, RealIo};
use crate::text::disk::{delete_box, Ask};
use crate::sync::lock;

mod util;
pub use util::*;
mod service;
pub use service::*;
mod scan;
mod remove;
mod command;
pub use command::*;
mod app_deps;
pub use app_deps::*;

pub const PROGRESS: &str = "ccm:diskclean-progress";

pub const CHANNELS: [&str; 6] = [
    "ccm:diskclean-categories",
    "ccm:diskclean-scan",
    "ccm:diskclean-cancel",
    "ccm:diskclean-delete",
    "ccm:diskclean-empty-bin",
    "ccm:diskclean-command",
];

pub const PERMANENT_OK: [&str; 2] = ["temp", "browser"];
pub const ONE_TAP: [&str; 6] = ["temp", "browser", "crash", "logs", "node_modules", "build"];
const ROOTS_MAX: usize = 200;
const OPEN_MAX: usize = 500;
const DELETE_MAX: usize = 5000;
const IDS_MAX: usize = 32;
const PRUNE_TIMEOUT: Duration = Duration::from_secs(30 * 60);

pub fn handles(channel: &str) -> bool {
    CHANNELS.contains(&channel)
}

fn no(b: &bool) -> bool {
    !*b
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub path: String,
    pub size: u64,
    pub group: &'static str,
    pub category: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_touched: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restore: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locked: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<&'static str>,
    #[serde(skip_serializing_if = "no")]
    pub file: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "no")]
    pub unknown: bool,
    #[serde(skip_serializing_if = "no")]
    pub hold: bool,
    #[serde(skip_serializing_if = "no")]
    pub warn: bool,
}

impl Item {
    pub fn new(path: &str, size: u64, group: &'static str, category: &str) -> Item {
        Item { path: path.to_owned(), size, group, category: category.to_owned(), ..Default::default() }
    }

    pub fn kind(mut self, k: &str) -> Item {
        self.kind = Some(k.to_owned());
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub path: String,
    pub size: u64,
    pub mtime: f64,
    pub file: bool,
}

#[derive(Clone, Debug)]
pub struct Holder {
    pub cwd: String,
    pub lock: &'static str,
}

pub struct Ctx<'a> {
    pub roots: Vec<String>,
    pub home: String,
    pub plat: Plat,
    pub env: &'a dyn Fn(&str) -> Option<String>,
    pub abort: &'a AtomicBool,
    pub keep: Vec<String>,
    pub now: f64,
    pub system: Option<&'a SysDeps>,
    pub sdk: Option<&'a SdkDeps>,
    pub docker: Option<&'a DockerDeps>,
    pub note: RefCell<Option<&'static str>>,
    pub attached: RefCell<Vec<(String, Vec<Member>)>>,
    junk: OnceCell<Vec<JunkHit>>,
    sizer: &'a dyn Fn(&str) -> Option<u64>,
    emitter: &'a dyn Fn(Item),
    keeper: &'a dyn Fn(&str) -> bool,
    tracked: &'a dyn Fn(&str, &str) -> Option<bool>,
}

impl Ctx<'_> {
    pub fn aborted(&self) -> bool {
        self.abort.load(Ordering::SeqCst)
    }

    pub fn size(&self, p: &str) -> u64 {
        (self.sizer)(p).unwrap_or(0)
    }

    pub fn emit(&self, item: Item) {
        (self.emitter)(item)
    }

    pub fn keep_member(&self, p: &str) -> bool {
        (self.keeper)(p)
    }

    pub fn set_note(&self, n: &'static str) {
        *self.note.borrow_mut() = Some(n);
    }

    pub fn attach(&self, p: &str, list: Vec<Member>) {
        self.attached.borrow_mut().push((p.to_owned(), list));
    }

    pub fn junk(&self) -> &[JunkHit] {
        self.junk.get_or_init(|| {
            let mut out = Vec::new();
            for r in &self.roots {
                match dev::find_junk(r, self.abort, dev::WALK_DEPTH, self.tracked) {
                    Some(hits) => out.extend(hits),
                    None => break,
                }
            }
            out
        })
    }
}

pub struct Provider {
    pub id: &'static str,
    pub group: &'static str,
    pub preselect: bool,
    pub platforms: &'static [Plat],
    pub scan: fn(&Ctx),
}

const ALL: &[Plat] = &[Plat::Win, Plat::Mac, Plat::Linux];
const MAC: &[Plat] = &[Plat::Mac];
const WIN: &[Plat] = &[Plat::Win];
const WIN_MAC: &[Plat] = &[Plat::Win, Plat::Mac];

pub fn dev_providers() -> Vec<Provider> {
    vec![
        Provider { id: "node_modules", group: "dev", preselect: true, platforms: ALL, scan: dev::scan_node_modules },
        Provider { id: "build", group: "dev", preselect: true, platforms: ALL, scan: dev::scan_build },
        Provider { id: "xcode", group: "dev", preselect: true, platforms: MAC, scan: dev::scan_xcode },
        Provider { id: "cache", group: "dev", preselect: false, platforms: ALL, scan: dev::scan_cache },
    ]
}

pub fn sdk_providers() -> Vec<Provider> {
    vec![
        Provider { id: "sdk", group: "dev", preselect: true, platforms: ALL, scan: dev::scan_sdk },
        Provider { id: "avd", group: "dev", preselect: false, platforms: ALL, scan: dev::scan_avd },
        Provider { id: "gradle_dists", group: "dev", preselect: true, platforms: ALL, scan: dev::scan_gradle_dists },
        Provider { id: "ios", group: "dev", preselect: true, platforms: MAC, scan: dev::scan_ios },
    ]
}

pub fn docker_provider() -> Provider {
    Provider { id: "docker", group: "dev", preselect: false, platforms: ALL, scan: dev::scan_docker }
}

pub fn system_providers() -> Vec<Provider> {
    vec![
        Provider { id: "temp", group: "system", preselect: true, platforms: WIN_MAC, scan: sys::scan_temp },
        Provider { id: "browser", group: "system", preselect: true, platforms: WIN_MAC, scan: sys::scan_browser },
        Provider { id: "crash", group: "system", preselect: true, platforms: WIN_MAC, scan: sys::scan_crash },
        Provider { id: "logs", group: "system", preselect: true, platforms: WIN_MAC, scan: sys::scan_logs },
        Provider { id: "thumbs", group: "system", preselect: false, platforms: WIN, scan: sys::scan_thumbs },
        Provider { id: "installers", group: "system", preselect: false, platforms: WIN_MAC, scan: sys::scan_installers },
        Provider { id: "bin", group: "system", preselect: false, platforms: WIN_MAC, scan: sys::scan_bin },
        Provider { id: "update", group: "system", preselect: false, platforms: WIN, scan: sys::scan_update },
        Provider { id: "appcache", group: "system", preselect: false, platforms: MAC, scan: sys::scan_appcache },
    ]
}

pub enum OneTap {
    Clean,
    Trash,
    Cancel,
}

pub struct OneTapAsk {
    pub bytes: u64,
    pub perm_bytes: u64,
    pub perm_count: usize,
    pub trash_bytes: u64,
    pub trash_count: usize,
}

pub struct CommandAsk {
    pub kind: String,
    pub bytes: u64,
    pub count: u64,
    pub command: String,
    pub warn: bool,
}

pub trait Deps: Send + Sync {
    fn plat(&self) -> Plat;
    fn home(&self) -> String;
    fn env(&self, k: &str) -> Option<String>;
    fn keep(&self) -> Vec<String>;
    fn self_dirs(&self) -> Vec<String>;
    fn running(&self) -> Vec<Holder>;
    fn open_now(&self) -> Vec<String> {
        Vec::new()
    }
    fn emit(&self, p: Value);
    fn confirm(&self, ask: &Ask, second: bool) -> bool;
    fn ask_one_tap(&self, ask: &OneTapAsk) -> OneTap;
    fn ask_bin(&self, bytes: u64, count: u64) -> bool;
    fn ask_command(&self, ask: &CommandAsk) -> bool;
    fn trash(&self, p: &str) -> Result<(), String>;
    fn remove(&self, p: &str) -> Result<(), String>;
    fn measure(&self, p: &str) -> Option<u64>;
    fn record(&self, e: Value);
    fn forget(&self, _paths: &[String]) {}
    fn index_size(&self, _p: &str) -> Option<u64> {
        None
    }
    fn tracked(&self, dir: &str, name: &str) -> Option<bool> {
        dev::git_tracked(dir, name)
    }
    fn now(&self) -> f64;
}

pub struct ScanReq {
    pub ids: Vec<String>,
    pub roots: Vec<String>,
    pub open: Vec<String>,
}

pub struct DeleteReq {
    pub paths: Vec<String>,
    pub permanent: bool,
    pub open: Vec<String>,
    pub one_tap: bool,
}

impl<D: Deps> Service<D> {

}

pub type CleanService = Service<AppDeps>;

fn build(core: &HostCore) -> CleanService {
    let plat = Plat::host();
    let home = crate::disk::map::home_of(core);
    let env = |k: &str| std::env::var(k).ok();
    let download = core.ui().user_dir(UserDir::Download).map(|d| d.to_string_lossy().into_owned());
    let system = sys::system_deps(plat, &home, &env, download, e2e_env("CCM_E2E_DISKCLEAN_SYS"));
    let sdk = dev::sdk_deps(plat, &home, &env, e2e_env("CCM_E2E_DISKCLEAN_SDK"));
    let docker = dev::docker_deps(e2e_env("CCM_E2E_DOCKER"));
    Service::new(AppDeps { core: core.weak() }, Some(system), Some(sdk), Some(docker))
}

pub fn service(core: &HostCore) -> Arc<CleanService> {
    core.disk.clean.get_or_init(|| Arc::new(build(core))).clone()
}

pub fn known_plain(core: &HostCore, p: &str) -> Option<String> {
    let s = core.disk.clean.get()?;
    let it = s.known(p)?;
    (it.action.is_none() && !it.file).then_some(it.path)
}

pub fn stop(core: &HostCore) {
    if let Some(s) = core.disk.clean.get() {
        s.cancel();
    }
}

pub fn dispatch(core: &HostCore, channel: &str, args: &[Value]) -> Result<Value, String> {
    if !handles(channel) {
        return Err(format!("not ported: {channel}"));
    }
    let a = args.first().cloned().unwrap_or(Value::Null);
    Ok(service(core).handle(channel, &a))
}

#[cfg(test)]
#[path = "clean_tests.rs"]
mod tests;
