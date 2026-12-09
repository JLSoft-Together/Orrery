use core_desk::{Desk, DeskEnv};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use ui_api::{ChannelState, Registry};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

fn shim_channels() -> BTreeSet<String> {
    let text = std::fs::read_to_string(root().join("apps/shell/shim/preload.ts")).unwrap();
    let mut out = BTreeSet::new();
    let mut rest = text.as_str();
    while let Some(i) = rest.find("invoke('") {
        rest = &rest[i + "invoke('".len()..];
        if let Some(end) = rest.find('\'') {
            if rest[..end].starts_with("ccm:") {
                out.insert(rest[..end].to_string());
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
    assert_eq!(shim.len(), 404);
    let missing: Vec<_> = shim.iter().filter(|c| !reg.contains(c)).collect();
    let extra: Vec<_> = reg.channels().map(|(c, _)| c).filter(|c| !shim.contains(*c)).collect();
    assert!(missing.is_empty(), "shim channels missing from channels.tsv: {missing:?}");
    assert!(extra.is_empty(), "channels.tsv has channels the shim never calls: {extra:?}");
    assert_eq!(reg.len(), 404);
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
    let declared: BTreeSet<&str> = [ui_api::cmdhist::CHANNELS, ui_api::agent_status::CHANNELS, ui_api::bridge::CHANNELS, ui_api::claude_hooks::CHANNELS]
        .into_iter()
        .flatten()
        .copied()
        .collect();
    assert_eq!(typed, declared);
    let env = DeskEnv { data_dir: std::env::temp_dir().join(format!("ui-api-typed-{}", std::process::id())), ..DeskEnv::default() };
    let mut desk = Desk::new();
    ui_api::cmdhist::register(&mut desk, &env);
    ui_api::agent_status::register(&mut desk, &env);
    ui_api::bridge::register(&mut desk, &env);
    ui_api::claude_hooks::register(&mut desk, &env);
    let registered: BTreeSet<String> = desk.channels().into_iter().collect();
    assert_eq!(registered, declared.iter().map(|c| c.to_string()).collect());
}
