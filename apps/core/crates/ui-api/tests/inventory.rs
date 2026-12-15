use core_desk::{Desk, DeskEnv};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use ui_api::{ChannelState, Registry};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

fn shim_channels() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let dir = root().join("apps/shell/shim");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "ts"))
        .collect();
    files.sort();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let consts = const_channels(&text);
        let mut rest = text.as_str();
        while let Some(i) = rest.find("invoke(") {
            rest = &rest[i + "invoke(".len()..];
            if let Some(lit) = rest.strip_prefix('\'') {
                if let Some(end) = lit.find('\'') {
                    if lit[..end].starts_with("ccm:") {
                        out.insert(lit[..end].to_string());
                    }
                }
            } else {
                let ident: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                if let Some(channel) = consts.get(&ident) {
                    out.insert(channel.clone());
                }
            }
        }
    }
    out
}

fn const_channels(text: &str) -> std::collections::BTreeMap<String, String> {
    let mut out = std::collections::BTreeMap::new();
    for line in text.lines() {
        let Some(rest) = line.trim_start().strip_prefix("const ") else { continue };
        let Some((name, value)) = rest.split_once(" = '") else { continue };
        if let Some(end) = value.find('\'') {
            if value[..end].starts_with("ccm:") {
                out.insert(name.trim().to_string(), value[..end].to_string());
            }
        }
    }
    out
}

fn lock_max() -> usize {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/inventory.lock")).unwrap();
    text.trim().strip_prefix("legacy=").unwrap().parse().unwrap()
}

#[test]
fn registry_has_exactly_the_shim_channels() {
    let reg = Registry::standard();
    let shim = shim_channels();
    assert_eq!(shim.len(), 452);
    let missing: Vec<_> = shim.iter().filter(|c| !reg.contains(c)).collect();
    let extra: Vec<_> = reg.channels().map(|(c, _)| c).filter(|c| !shim.contains(*c)).collect();
    assert!(missing.is_empty(), "shim channels missing from channels.tsv: {missing:?}");
    assert!(extra.is_empty(), "channels.tsv has channels the shim never calls: {extra:?}");
    assert_eq!(reg.len(), 452);
}

#[test]
fn legacy_count_only_goes_down() {
    let legacy = Registry::standard().count(ChannelState::Legacy);
    let max = lock_max();
    assert!(legacy <= max, "legacy grew to {legacy}, lock allows {max}");
    assert_eq!(legacy, max, "legacy fell to {legacy}: lower tests/inventory.lock to legacy={legacy}");
}

#[test]
fn every_desk_channel_is_in_the_registry() {
    let reg = Registry::standard();
    let env = DeskEnv { data_dir: std::env::temp_dir().join(format!("ui-api-inv-{}", std::process::id())), ..DeskEnv::default() };
    let desk = Desk::standard(&env);
    let unknown: Vec<_> = desk.channels().into_iter().filter(|c| c.starts_with("ccm:") && !reg.contains(c)).collect();
    assert!(unknown.is_empty(), "desk channels not in the registry: {unknown:?}");
    desk.close();
}

#[test]
fn typed_channels_match_the_modules_that_register_them() {
    let reg = Registry::standard();
    let typed: BTreeSet<&str> = reg.channels().filter(|(_, s)| *s == ChannelState::Typed).map(|(c, _)| c).collect();
    let mut declared: BTreeSet<&str> = [ui_api::cmdhist::CHANNELS, ui_api::agent_status::CHANNELS, ui_api::bridge::CHANNELS, ui_api::claude_hooks::CHANNELS, ui_api::files::CHANNELS, ui_api::tools::CHANNELS]
        .into_iter()
        .flatten()
        .copied()
        .collect();
    declared.extend(ui_api::git::channels());
    declared.extend(ui_api::worktree::channels());
    declared.extend(ui_api::run::channels());
    declared.extend(ui_api::devices::channels());
    declared.extend(ui_api::preview::channels());
    declared.extend(ui_api::telegram::channels());
    declared.extend(ui_api::accounts::channels());
    declared.extend(ui_api::update::channels());
    declared.extend(ui_api::disk::channels());
    declared.extend(ui_api::agent_data::channels());
    declared.extend(ui_api::extensions::channels());
    declared.extend(ui_api::deepseek::channels());
    declared.extend(ui_api::backup::channels());
    declared.extend(ui_api::release::channels());
    declared.extend(ui_api::release_board::channels());
    declared.extend(ui_api::build_clean::channels());
    declared.extend(ui_api::libs::channels());
    declared.extend(ui_api::power::channels());
    declared.extend(ui_api::prompts::channels());
    declared.extend(ui_api::restore::channels());
    declared.extend(ui_api::local::channels().into_iter().filter(|c| reg.contains(c)));
    assert_eq!(typed, declared);
    let env = DeskEnv { data_dir: std::env::temp_dir().join(format!("ui-api-typed-{}", std::process::id())), ..DeskEnv::default() };
    let mut desk = Desk::new();
    ui_api::cmdhist::register(&mut desk, &env);
    ui_api::agent_status::register(&mut desk, &env);
    ui_api::bridge::register(&mut desk, &env);
    ui_api::claude_hooks::register(&mut desk, &env);
    ui_api::files::register(&mut desk, &env);
    ui_api::tools::register(&mut desk, &env);
    ui_api::git::register(&mut desk, &env);
    ui_api::worktree::register(&mut desk, &env);
    ui_api::run::register(&mut desk, &env);
    ui_api::devices::register(&mut desk, &env);
    ui_api::preview::register(&mut desk, &env);
    ui_api::telegram::register(&mut desk, &env);
    ui_api::accounts::register(&mut desk, &env);
    ui_api::update::register(&mut desk, &env);
    ui_api::disk::register(&mut desk, &env);
    ui_api::agent_data::register(&mut desk, &env);
    ui_api::extensions::register(&mut desk, &env);
    ui_api::deepseek::register(&mut desk, &env);
    ui_api::backup::register(&mut desk, &env);
    ui_api::release::register(&mut desk, &env);
    ui_api::release_board::register(&mut desk, &env);
    ui_api::build_clean::register(&mut desk, &env);
    ui_api::libs::register(&mut desk, &env);
    ui_api::power::register(&mut desk, &env);
    ui_api::prompts::register(&mut desk, &env);
    ui_api::restore::register(&mut desk, &env);
    let registered: BTreeSet<String> = desk.channels().into_iter().collect();
    let desk_declared: BTreeSet<String> = declared.iter().filter(|c| !ui_api::local::CHANNELS.contains(c)).map(|c| c.to_string()).collect();
    assert_eq!(registered, desk_declared);
}
