use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};

use serde_json::{json, Value};
use crate::core::HostCore;

use crate::disk::clean_text::{ask_buttons, format_ram, kill_box};
use crate::disk::guard::Plat;
use crate::sync::lock;

mod svc;
pub use svc::*;
mod os;
pub use os::*;

pub const CHANNELS: [&str; 2] = ["ccm:diskram-snapshot", "ccm:diskram-kill"];
pub const KILL_MAX: usize = 64;

pub fn handles(channel: &str) -> bool {
    CHANNELS.contains(&channel)
}

#[derive(Clone, Debug, PartialEq)]
pub struct RawProc {
    pub pid: u32,
    pub ppid: u32,
    pub name: String,
    pub start: Option<String>,
    pub ram: Option<u64>,
    pub cpu_ms: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub pid: u32,
    pub start: String,
    pub name: String,
    pub ram: Option<u64>,
    pub lock: Option<&'static str>,
    pub view: Value,
}

pub trait RamDeps: Send + Sync {
    fn read(&self) -> Option<Vec<RawProc>>;
    fn self_pid(&self) -> u32;
    fn plat(&self) -> Plat;
    fn cpus(&self) -> usize;
    fn total_mem(&self) -> u64;
    fn free_mem(&self) -> u64;
    fn now(&self) -> f64;
    fn live_starts(&self, pids: &[u32]) -> HashMap<u32, String>;
    fn kill_tree(&self, pid: u32) -> bool;
    fn confirm(&self, lines: &[String], n: usize, first_name: &str) -> bool;
}

const AGENT: [&str; 7] = ["claude", "codex", "codewhale", "deepseek", "gemini", "aider", "cursor-agent"];
const DEV: [&str; 43] = [
    "node", "java", "javaw", "gradle", "gradlew", "kotlin-daemon", "adb", "emulator", "docker", "dockerd", "com.docker.backend", "com.docker.build", "docker desktop", "vmmemwsl", "vmmem", "dart", "dartaotruntime", "flutter", "python", "python3", "pythonw", "cargo", "rustc",
    "rust-analyzer", "go", "gopls", "deno", "bun", "code", "studio64", "studio", "idea64", "idea", "xcode", "simulator", "tsserver", "esbuild", "vite", "npm", "pnpm", "yarn", "git", "qemu-system",
];
const SYSTEM_WIN: [&str; 26] = [
    "system", "registry", "smss", "csrss", "wininit", "winlogon", "services", "lsass", "lsaiso", "svchost", "fontdrvhost", "dwm", "memory compression", "secure system", "system idle process", "idle", "explorer", "sihost", "ctfmon", "audiodg", "spoolsv", "searchindexer", "msmpeng",
    "securityhealthservice", "wudfhost", "taskhostw",
];
const SYSTEM_MAC: [&str; 16] = ["kernel_task", "launchd", "windowserver", "loginwindow", "logd", "opendirectoryd", "coreaudiod", "systemstats", "securityd", "configd", "mds", "mds_stores", "fseventsd", "dock", "finder", "systemuiserver"];

pub type RamService = Service<AppDeps>;

fn service(core: &HostCore) -> Arc<RamService> {
    core.disk.ram.get_or_init(|| Arc::new(Service::new(AppDeps { core: core.weak() }))).clone()
}

pub fn dispatch(core: &HostCore, channel: &str, args: &[Value]) -> Result<Value, String> {
    if !handles(channel) {
        return Err(format!("not ported: {channel}"));
    }
    let a = args.first().cloned().unwrap_or(Value::Null);
    Ok(service(core).handle(channel, &a))
}

#[cfg(test)]
#[path = "ram_tests.rs"]
mod tests;
