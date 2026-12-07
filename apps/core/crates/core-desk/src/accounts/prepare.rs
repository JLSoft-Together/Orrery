use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::store::Store;
use super::sync::{sync_file, SyncKind, SyncRules};
use super::{default_root, provision, user_home, var, Provider};

#[cfg(test)]
mod tests;

struct Item {
    name: &'static str,
    kind: SyncKind,
    rules: fn() -> SyncRules,
}

const CLAUDE_ITEMS: [Item; 4] = [
    Item { name: "settings.json", kind: SyncKind::Json, rules: SyncRules::claude_settings },
    Item { name: "settings.local.json", kind: SyncKind::Json, rules: SyncRules::claude_settings },
    Item { name: "keybindings.json", kind: SyncKind::Json, rules: SyncRules::default },
    Item { name: ".claude.json", kind: SyncKind::Json, rules: SyncRules::claude_json },
];

const CODEX_ITEMS: [Item; 2] = [
    Item { name: "config.toml", kind: SyncKind::Toml, rules: SyncRules::codex_toml },
    Item { name: "hooks.json", kind: SyncKind::Json, rules: SyncRules::default },
];

fn items(provider: Provider) -> &'static [Item] {
    match provider {
        Provider::Claude => &CLAUDE_ITEMS,
        Provider::Codex => &CODEX_ITEMS,
    }
}

pub fn claude_json_source(shared_root: &Path, config_dir_env: Option<&str>, user_home: &Path) -> PathBuf {
    match config_dir_env.map(str::trim).filter(|v| !v.is_empty()) {
        Some(_) => shared_root.join(".claude.json"),
        None => user_home.join(".claude.json"),
    }
}

pub fn has_account(accounts_dir: &Path, provider: Provider, id: &str) -> bool {
    super::valid_id(id) && Store::new(accounts_dir).load().accounts.group(provider).has(id)
}

fn log_skip(provider: Provider, id: &str, file: &str, why: &str) {
    eprintln!("[accounts] sync {} {id} {file}: {why}", provider.as_str());
}

fn sync_items(accounts_dir: &Path, provider: Provider, id: &str, shared_root: &Path, home: &Path, claude_json_src: &Path) {
    let base_dir = super::account_dir(accounts_dir, provider, id).map(|d| d.join("base"));
    let Some(base_dir) = base_dir else { return };
    if let Err(e) = fs::create_dir_all(&base_dir) {
        return log_skip(provider, id, "base", &e.to_string());
    }
    for item in items(provider) {
        let d = if provider == Provider::Claude && item.name == ".claude.json" { claude_json_src.to_path_buf() } else { shared_root.join(item.name) };
        match sync_file(item.kind, &d, &home.join(item.name), &base_dir.join(item.name), &(item.rules)()) {
            Ok(out) => {
                for why in &out.guarded {
                    log_skip(provider, id, item.name, why);
                }
                if let Some(why) = out.skipped_reason {
                    log_skip(provider, id, item.name, &why);
                }
            }
            Err(e) => log_skip(provider, id, item.name, &e.kind().to_string()),
        }
    }
}

pub fn prepare_in(accounts_dir: &Path, provider: Provider, id: &str, shared_root: &Path, claude_json_src: &Path) -> io::Result<Option<PathBuf>> {
    if !has_account(accounts_dir, provider, id) {
        return Ok(None);
    }
    let home = super::home_path(accounts_dir, provider, id).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "account id"))?;
    let report = provision::prepare(provider, shared_root, &home)?;
    for w in &report.warnings {
        eprintln!("[accounts] prepare {} {id}: {w}", provider.as_str());
    }
    sync_items(accounts_dir, provider, id, shared_root, &home, claude_json_src);
    Ok(Some(home))
}

pub fn prepare_for_spawn(accounts_dir: &Path, provider: Provider, id: &str) -> io::Result<Option<PathBuf>> {
    let shared_root = default_root(provider);
    let src = claude_json_source(&shared_root, var("CLAUDE_CONFIG_DIR").as_deref(), &user_home());
    prepare_in(accounts_dir, provider, id, &shared_root, &src)
}
