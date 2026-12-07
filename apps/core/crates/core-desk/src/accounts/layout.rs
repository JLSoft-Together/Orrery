use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use super::Provider;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Private,
    ShareDir,
    ShareHardlink,
    ShareImport,
    Sync,
    Skip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On {
    Any,
    Dir,
    File,
}

pub type Rule = (&'static str, On, Kind);

pub const SKIP: &[Rule] = &[
    ("*.bak*", On::Any, Kind::Skip),
    ("*.ccm-backup", On::Any, Kind::Skip),
    ("*.orrery-bak", On::Any, Kind::Skip),
    ("*.tmp*", On::Any, Kind::Skip),
];

pub const CLAUDE: &[Rule] = &[
    ("settings.json", On::File, Kind::Sync),
    ("settings.local.json", On::File, Kind::Sync),
    ("keybindings.json", On::File, Kind::Sync),
    (".claude.json", On::File, Kind::Sync),
    (".credentials.json", On::Any, Kind::Private),
    ("statsig", On::Any, Kind::Private),
    ("cache", On::Any, Kind::Private),
    ("daemon", On::Any, Kind::Private),
    ("daemon.lock", On::Any, Kind::Private),
    ("daemon.status.json", On::Any, Kind::Private),
    ("channels", On::Any, Kind::Private),
    ("chrome", On::Any, Kind::Private),
    ("ide", On::Any, Kind::Private),
    ("debug", On::Any, Kind::Private),
    ("telemetry", On::Any, Kind::Private),
    ("backups", On::Any, Kind::Private),
    ("policy-limits.json*", On::Any, Kind::Private),
    ("remote-settings.json*", On::Any, Kind::Private),
    ("mcp-needs-auth-cache.json", On::Any, Kind::Private),
    ("mcp-health-cache.json", On::Any, Kind::Private),
    ("paste-cache", On::Any, Kind::Private),
    ("CLAUDE.md", On::File, Kind::ShareImport),
    ("history.jsonl", On::File, Kind::ShareHardlink),
    ("*.md", On::File, Kind::ShareHardlink),
];

pub const CODEX: &[Rule] = &[
    ("config.toml", On::File, Kind::Sync),
    ("hooks.json", On::File, Kind::Sync),
    ("auth.json", On::Any, Kind::Private),
    ("auth.json.lock", On::Any, Kind::Private),
    ("auth.lock", On::Any, Kind::Private),
    ("cap_sid", On::Any, Kind::Private),
    ("installation_id", On::Any, Kind::Private),
    ("app-server-*", On::Any, Kind::Private),
    ("*-locks", On::Any, Kind::Private),
    ("log", On::Any, Kind::Private),
    ("*.db", On::Any, Kind::Private),
    ("*.db-wal", On::Any, Kind::Private),
    ("*.db-shm", On::Any, Kind::Private),
    ("sqlite", On::Any, Kind::Private),
    ("chrome-native-hosts-v2.json", On::Any, Kind::Private),
    ("sandbox.*.log", On::Any, Kind::Private),
    ("secrets", On::Any, Kind::Private),
    ("process_manager", On::Any, Kind::Private),
    ("node_repl", On::Any, Kind::Private),
    ("browser", On::Any, Kind::Private),
    ("computer-use", On::Any, Kind::Private),
    ("tui-thread-reference-capabilities", On::Any, Kind::Private),
    ("rollout-migrations", On::Any, Kind::Private),
    ("ambient-suggestions", On::Any, Kind::Private),
    ("packages", On::Any, Kind::Private),
    ("vendor_imports", On::Any, Kind::Private),
    ("visualizations", On::Any, Kind::Private),
    ("pets", On::Any, Kind::Private),
    ("code-review-plugin", On::Any, Kind::Private),
    ("cache", On::Any, Kind::Private),
    ("*.sqlite*", On::Any, Kind::Private),
    ("models_cache.json", On::Any, Kind::Private),
    ("version.json", On::Any, Kind::Private),
    ("tmp", On::Any, Kind::Private),
    ("history.jsonl", On::File, Kind::ShareHardlink),
    ("session_index.jsonl", On::File, Kind::ShareHardlink),
    ("*.md", On::File, Kind::ShareHardlink),
];

pub fn rules(p: Provider) -> &'static [Rule] {
    match p {
        Provider::Claude => CLAUDE,
        Provider::Codex => CODEX,
    }
}

pub fn hardlink_required(p: Provider) -> &'static [&'static str] {
    match p {
        Provider::Claude => &["history.jsonl"],
        Provider::Codex => &["history.jsonl", "session_index.jsonl"],
    }
}

fn fold(s: &str) -> String {
    if cfg!(windows) { s.to_lowercase() } else { s.to_string() }
}

pub fn glob(pat: &str, name: &str) -> bool {
    let (pat, name) = (fold(pat), fold(name));
    let parts: Vec<&str> = pat.split('*').collect();
    if parts.len() == 1 {
        return pat == name;
    }
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    if !name.starts_with(first) || name.len() < first.len() + last.len() || !name.ends_with(last) {
        return false;
    }
    let mut rest = &name[first.len()..name.len() - last.len()];
    for mid in &parts[1..parts.len() - 1] {
        match rest.find(mid) {
            Some(i) => rest = &rest[i + mid.len()..],
            None => return false,
        }
    }
    true
}

fn applies(on: On, is_dir: bool) -> bool {
    match on {
        On::Any => true,
        On::Dir => is_dir,
        On::File => !is_dir,
    }
}

fn find(table: &[Rule], name: &str, is_dir: bool) -> Option<Kind> {
    table.iter().find(|(pat, on, _)| applies(*on, is_dir) && glob(pat, name)).map(|r| r.2)
}

pub fn classify(p: Provider, name: &str, is_dir: bool) -> Kind {
    if let Some(k) = find(SKIP, name, is_dir) {
        return k;
    }
    if let Some(k) = find(rules(p), name, is_dir) {
        return k;
    }
    if name.starts_with('.') {
        return Kind::Private;
    }
    if is_dir {
        return Kind::ShareDir;
    }
    note_unknown(p, name);
    Kind::Private
}

fn note_unknown(p: Provider, name: &str) {
    static SEEN: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    let key = format!("{}:{name}", p.as_str());
    let fresh = SEEN.get_or_init(Default::default).lock().map(|mut s| s.insert(key)).unwrap_or(false);
    if fresh {
        eprintln!("[accounts] {} unknown file kept private: {name}", p.as_str());
    }
}
