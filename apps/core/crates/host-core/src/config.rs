use std::collections::HashMap;
use std::path::{Path, PathBuf};

use core_serve::config::{parse_port, ServeConfig};

pub const DEV_PORT: u16 = 4419;
pub const LINK_SCHEME: &str = "agent-monitor";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BootOptions {
    pub desk: bool,
    pub mcp: bool,
}

impl Default for BootOptions {
    fn default() -> Self {
        BootOptions { desk: true, mcp: true }
    }
}

impl BootOptions {
    pub fn headless() -> BootOptions {
        BootOptions { desk: false, mcp: false }
    }
}

pub struct ShellConfig {
    pub serve: ServeConfig,
    pub port: u16,
    pub key: String,
    pub data_dir: PathBuf,
    pub webview_dir: PathBuf,
    pub core_bin: PathBuf,
    pub hidden: bool,
}

pub fn try_random_hex(bytes: usize) -> Result<String, String> {
    let mut buf = vec![0u8; bytes];
    getrandom::fill(&mut buf).map_err(|e| format!("system random source failed: {e}"))?;
    Ok(buf.iter().map(|b| format!("{b:02x}")).collect())
}

pub fn random_hex(bytes: usize) -> String {
    try_random_hex(bytes).unwrap_or_else(|e| {
        eprintln!("orrery: {e}");
        std::process::exit(1)
    })
}

#[cfg(test)]
pub fn test_temp_dir() -> PathBuf {
    if cfg!(target_os = "macos") {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("target").join("test-tmp")
    } else {
        std::env::temp_dir()
    }
}

pub fn uuid() -> String {
    let h = random_hex(16);
    let v = format!("4{}", &h[13..16]);
    let variant = ["8", "9", "a", "b"][usize::from(h.as_bytes()[16] % 4)];
    format!("{}-{}-{}-{}{}-{}", &h[0..8], &h[8..12], v, variant, &h[17..20], &h[20..32])
}

pub fn devtools_gate(debug: bool, get: &dyn Fn(&str) -> Option<String>) -> bool {
    if debug {
        return true;
    }
    let set = |k: &str| get(k).is_some_and(|v| !v.is_empty());
    get("CCM_E2E_DEVTOOLS").is_some_and(|v| v == "1")
        && get("CCM_PORT").and_then(|v| v.parse::<u16>().ok()).is_some_and(|p| p != 0)
        && set("CCM_SHELL_WEBVIEW_DIR")
        && set("CCM_DATA_DIR")
        && set("CCM_KEYRING_SERVICE")
        && get("CCM_KEYRING_SERVICE").is_some_and(|v| v != "Orrery")
}

pub fn e2e_isolated() -> bool {
    devtools_gate(false, &|k| std::env::var(k).ok())
}

pub fn devtools_allowed() -> bool {
    devtools_gate(cfg!(debug_assertions), &|k| std::env::var(k).ok())
}

pub fn store_id_of(dir: &str, born: u128) -> [u8; 16] {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let half = |salt: u8| {
        let mut h = DefaultHasher::new();
        (salt, dir, born).hash(&mut h);
        h.finish().to_le_bytes()
    };
    let mut out = [0u8; 16];
    out[..8].copy_from_slice(&half(1));
    out[8..].copy_from_slice(&half(2));
    out
}

pub fn webview_store_id() -> Option<[u8; 16]> {
    static ID: std::sync::OnceLock<Option<[u8; 16]>> = std::sync::OnceLock::new();
    *ID.get_or_init(|| {
        let dir = std::env::var("CCM_SHELL_WEBVIEW_DIR").ok().filter(|d| !d.is_empty())?;
        let _ = std::fs::create_dir_all(&dir);
        let meta = std::fs::metadata(&dir).ok()?;
        let born = meta.created().or_else(|_| meta.modified()).ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos();
        Some(store_id_of(&dir, born))
    })
}

fn free_port() -> u16 {
    std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).map_or(DEV_PORT, |a| a.port())
}

fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe().ok()?.parent().map(Path::to_path_buf)
}

pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..").join("..")
}

fn core_name() -> &'static str {
    if cfg!(windows) {
        "orrery-core.exe"
    } else {
        "orrery-core"
    }
}

pub fn newest_repo_core(repo: &Path) -> Option<PathBuf> {
    let target = repo.join("apps").join("core").join("target");
    ["debug", "release"]
        .iter()
        .map(|p| target.join(p).join(core_name()))
        .filter_map(|p| std::fs::metadata(&p).ok().filter(|m| m.is_file()).and_then(|m| m.modified().ok()).map(|t| (t, p)))
        .max_by_key(|(t, _)| *t)
        .map(|(_, p)| p)
}

pub fn pick_core_bin_for(env: Option<String>, exe: Option<&Path>, repo: &Path, debug: bool) -> PathBuf {
    if let Some(p) = env.filter(|p| !p.trim().is_empty()) {
        return PathBuf::from(p.trim());
    }
    if let Some(next) = exe.map(|d| d.join(core_name())).filter(|p| p.is_file()) {
        return next;
    }
    if debug {
        if let Some(p) = newest_repo_core(repo) {
            return p;
        }
    }
    repo.join("apps").join("core").join("target").join("release").join(core_name())
}

pub fn pick_core_bin(env: Option<String>, exe: Option<&Path>, repo: &Path) -> PathBuf {
    pick_core_bin_for(env, exe, repo, cfg!(debug_assertions))
}

pub fn pick_web_dist(env: Option<String>, exe: Option<&Path>, repo: &Path) -> PathBuf {
    if let Some(p) = env.filter(|p| !p.trim().is_empty()) {
        return PathBuf::from(p);
    }
    if let Some(web) = crate::resources::find_resource(exe, "web/index.html").and_then(|p| p.parent().map(Path::to_path_buf)) {
        return web;
    }
    repo.join("apps").join("web").join("dist")
}

impl ShellConfig {
    pub fn from_env(args: &[String]) -> Result<ShellConfig, String> {
        let cfg = ShellConfig::from_lookup(args, &|k| std::env::var(k).ok())?;
        crate::resources::apply_layout_env(&cfg.data_dir, exe_dir().as_deref(), &repo_root());
        Ok(cfg)
    }

    pub fn from_lookup(args: &[String], lookup: &dyn Fn(&str) -> Option<String>) -> Result<ShellConfig, String> {
        let var = |k: &str| lookup(k).filter(|v| !v.is_empty());
        let dev = cfg!(debug_assertions);
        let port = match var("CCM_PORT") {
            None if dev => DEV_PORT,
            raw => parse_port(raw.as_deref()).map_err(|e| e.to_string())?,
        };
        let port = if port == 0 { free_port() } else { port };
        let key = try_random_hex(32)?;
        let exe = exe_dir();
        let repo = repo_root();
        let mut over: HashMap<&str, String> = HashMap::new();
        over.insert("CCM_APP_KEY", key.clone());
        over.insert("CCM_PORT", port.to_string());
        over.insert("CCM_WEB_DIST", pick_web_dist(var("CCM_WEB_DIST"), exe.as_deref(), &repo).to_string_lossy().into_owned());
        if dev && var("CCM_DATA_DIR").is_none() {
            over.insert("CCM_DATA_DIR", std::env::temp_dir().join("orrery-shell-dev").to_string_lossy().into_owned());
        }
        if cfg!(windows) && var("CCM_TOAST_LINK").is_none() {
            over.insert("CCM_TOAST_LINK", format!("{LINK_SCHEME}://"));
        }
        if cfg!(target_os = "macos") && var("CCM_TOAST_BACKEND").is_none() {
            over.insert("CCM_TOAST_BACKEND", "electron".into());
        }
        if var("CCM_STATUSLINE_COMMAND").is_none() {
            over.insert("CCM_STATUSLINE_COMMAND", String::new());
        }
        let get = |k: &str| match k {
            "CCM_HOST_RPC" => None,
            _ => over.get(k).cloned().or_else(|| var(k)),
        };
        let serve = ServeConfig::from_vars(&get, false).map_err(|e| e.to_string())?;
        let data_dir = serve.monitor.data_dir.clone();
        let webview_dir = var("CCM_SHELL_WEBVIEW_DIR").map_or_else(|| data_dir.join("shell-webview"), PathBuf::from);
        Ok(ShellConfig {
            serve,
            port,
            key,
            data_dir,
            webview_dir,
            core_bin: pick_core_bin(var("CCM_CORE_BIN"), exe.as_deref(), &repo),
            hidden: args.iter().any(|a| a == "--hidden"),
        })
    }

    pub fn origin(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuid_has_the_v4_shape() {
        let id = uuid();
        assert_eq!(id.len(), 36);
        let parts: Vec<&str> = id.split('-').collect();
        assert_eq!(parts.iter().map(|p| p.len()).collect::<Vec<_>>(), [8, 4, 4, 4, 12]);
        assert!(parts[2].starts_with('4'));
        assert!(matches!(&parts[3][..1], "8" | "9" | "a" | "b"));
        assert_ne!(uuid(), id);
    }

    #[test]
    fn a_new_webview_folder_gets_a_new_store_and_the_same_folder_keeps_it() {
        let a = store_id_of("/tmp/ccm-e2e/run/ud", 1);
        assert_eq!(a, store_id_of("/tmp/ccm-e2e/run/ud", 1));
        assert_ne!(a, store_id_of("/tmp/ccm-e2e/run/ud", 2));
        assert_ne!(a, store_id_of("/tmp/other/ud", 1));
        assert_ne!(a[..8], a[8..]);
    }

    #[test]
    fn a_debug_build_takes_the_newest_repo_core_and_release_keeps_the_release_path() {
        let repo = test_temp_dir().join(format!("core-bin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&repo);
        let target = repo.join("apps").join("core").join("target");
        for p in ["debug", "release"] {
            std::fs::create_dir_all(target.join(p)).unwrap();
        }
        let release = target.join("release").join(core_name());
        let debug = target.join("debug").join(core_name());
        std::fs::write(&release, b"r").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(&debug, b"d").unwrap();
        assert_eq!(pick_core_bin_for(None, None, &repo, true), debug);
        assert_eq!(pick_core_bin_for(None, None, &repo, false), release);
        let _ = std::fs::remove_dir_all(repo);
    }

    #[test]
    fn a_lookup_builds_the_config_without_the_process_env() {
        let data = test_temp_dir().join(format!("cfg-lookup-{}", std::process::id()));
        let d = data.to_string_lossy().into_owned();
        let get = |k: &str| match k {
            "CCM_PORT" => Some("4555".to_owned()),
            "CCM_DATA_DIR" => Some(d.clone()),
            "CCM_CORE_BIN" => Some("/x/orrery-core".to_owned()),
            _ => None,
        };
        let cfg = ShellConfig::from_lookup(&["--hidden".to_owned()], &get).unwrap();
        assert_eq!(cfg.port, 4555);
        assert_eq!(cfg.data_dir, data);
        assert_eq!(cfg.core_bin, PathBuf::from("/x/orrery-core"));
        assert!(cfg.hidden);
        assert_eq!(cfg.key.len(), 64);
        assert!(ShellConfig::from_lookup(&[], &|k| if k == "CCM_PORT" { Some("nope".into()) } else { None }).is_err());
    }

    #[test]
    fn the_monitor_sources_come_from_the_lookup_not_the_process_env() {
        let get = |k: &str| match k {
            "CCM_PORT" => Some("4556".to_owned()),
            "CCM_DATA_DIR" => Some("/lk/data".to_owned()),
            "HOME" | "USERPROFILE" => Some("/lk/home".to_owned()),
            "CLAUDE_CONFIG_DIR" => Some("/lk/claude".to_owned()),
            "CCM_CODEX" | "CCM_DEEPSEEK" | "CCM_VERIFY_PROCESSES" => Some("0".to_owned()),
            _ => None,
        };
        let cfg = ShellConfig::from_lookup(&[], &get).unwrap();
        assert_eq!(cfg.serve.monitor.claude_root, PathBuf::from("/lk/claude"));
        assert_eq!(cfg.serve.monitor.codex_home, None);
        assert_eq!(cfg.serve.monitor.codewhale_home, None);
        assert!(!cfg.serve.monitor.verify_processes);
        let home_only = |k: &str| if k == "HOME" || k == "USERPROFILE" { Some("/lk/home".to_owned()) } else { get(k) };
        let on = |k: &str| if matches!(k, "CCM_CODEX" | "CLAUDE_CONFIG_DIR") { None } else { home_only(k) };
        let cfg = ShellConfig::from_lookup(&[], &on).unwrap();
        assert_eq!(cfg.serve.monitor.claude_root, PathBuf::from("/lk/home").join(".claude"));
        assert_eq!(cfg.serve.monitor.codex_home, Some(PathBuf::from("/lk/home").join(".codex")));
    }

    #[test]
    fn release_devtools_need_the_whole_e2e_environment() {
        let full = |k: &str| match k {
            "CCM_E2E_DEVTOOLS" => Some("1".to_owned()),
            "CCM_PORT" => Some("4399".to_owned()),
            "CCM_SHELL_WEBVIEW_DIR" => Some("/tmp/ud".to_owned()),
            "CCM_DATA_DIR" => Some("/tmp/data".to_owned()),
            "CCM_KEYRING_SERVICE" => Some("Orrery E2E".to_owned()),
            _ => None,
        };
        assert!(devtools_gate(false, &full));
        assert!(devtools_gate(true, &|_| None));
        assert!(!devtools_gate(false, &|_| None));
        for missing in ["CCM_E2E_DEVTOOLS", "CCM_PORT", "CCM_SHELL_WEBVIEW_DIR", "CCM_DATA_DIR", "CCM_KEYRING_SERVICE"] {
            assert!(!devtools_gate(false, &|k| if k == missing { None } else { full(k) }), "{missing}");
        }
        assert!(!devtools_gate(false, &|k| if k == "CCM_KEYRING_SERVICE" { Some("Orrery".into()) } else { full(k) }));
        assert!(!devtools_gate(false, &|k| if k == "CCM_E2E_DEVTOOLS" { Some("0".into()) } else { full(k) }));
    }

    #[test]
    fn random_hex_is_long_and_fresh() {
        let a = random_hex(32);
        assert_eq!(a.len(), 64);
        assert!(a.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_ne!(a, random_hex(32));
    }

    #[test]
    fn the_core_binary_comes_from_env_then_next_to_the_exe_then_the_repo() {
        let repo = PathBuf::from("/repo");
        assert_eq!(pick_core_bin(Some(" /x/core ".into()), None, &repo), PathBuf::from("/x/core"));
        let fallback = pick_core_bin_for(None, Some(Path::new("/definitely/missing")), &repo, true);
        assert_eq!(fallback, repo.join("apps").join("core").join("target").join("release").join(core_name()));
        assert_eq!(pick_web_dist(None, None, &repo), repo.join("apps").join("web").join("dist"));
        assert_eq!(pick_web_dist(Some("/w".into()), None, &repo), PathBuf::from("/w"));
    }
}
