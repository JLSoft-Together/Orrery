use super::*;
use crate::testing::temp_core;

const RAW: &str = r#"{"/w/app":"waiting","/w/mute":"off"}"#;

#[test]
fn waiting_level_keeps_waiting_and_drops_done() {
    assert!(decide(Some(RAW), Some("/w/app/x"), "waiting", false));
    assert!(!decide(Some(RAW), Some("/w/app/x"), "done", false));
    assert!(!decide(Some(RAW), Some("/w/app"), "error", false));
    assert!(decide(Some(RAW), Some("/w/other"), "done", false));
    assert!(decide(None, Some("/w/app"), "done", false));
}

#[test]
fn security_always_passes_even_when_off() {
    assert!(!decide(Some(RAW), Some("/w/mute"), "waiting", false));
    assert!(decide(Some(RAW), Some("/w/mute"), "waiting", true));
    assert!(!decide(Some(RAW), Some("/w/mute"), "done", true));
}

#[test]
fn push_kind_maps_attention_to_waiting() {
    assert_eq!(push_kind("attention"), "waiting");
    assert_eq!(push_kind("done"), "done");
}

#[test]
fn prefs_round_trip_is_the_single_source() {
    let (core, dir) = temp_core("level-gate");
    assert!(!crate::facade::notify_levels_set(&core, RAW));
    assert_eq!(crate::facade::notify_levels_get(&core), None);
    assert!(terminal_allowed(&core, "nope", "done"));
    core.use_prefs(std::sync::Arc::new(core_prefs::Prefs::open(&dir).expect("prefs")));
    assert_eq!(crate::facade::notify_levels_get(&core), Some(None));
    assert!(crate::facade::notify_levels_set(&core, RAW));
    assert_eq!(crate::facade::notify_levels_get(&core), Some(Some(RAW.to_owned())));
    assert!(terminal_allowed(&core, "nope", "done"));
    let _ = std::fs::remove_dir_all(dir);
}

#[cfg(unix)]
#[test]
fn symlinked_cwd_resolves_to_the_canonical_key() {
    let base = crate::config::test_temp_dir().join(format!("orrery-lg-{}-{}", std::process::id(), crate::config::random_hex(4)));
    let real = base.join("real");
    std::fs::create_dir_all(real.join("sub")).unwrap();
    let link = base.join("link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let canon_real = canon(&real.to_string_lossy());
    let raw = format!(r#"{{"{}":"off"}}"#, canon_real.to_lowercase());
    let via_link = canon(&link.join("sub").to_string_lossy());
    assert!(!decide(Some(&raw), Some(&via_link), "done", false));
    assert!(decide(Some(&raw), Some(&link.join("sub").to_string_lossy()), "done", false));
    assert_eq!(canon("/no/such/dir/"), "/no/such/dir/");
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn worktree_key_beats_main_root_and_siblings_follow_main() {
    let raw = r#"{"/w/app":"waiting","/w/app-wt":"off"}"#;
    assert!(!decide(Some(raw), Some("/w/app-wt/src"), "waiting", false));
    assert!(decide(Some(raw), Some("/w/app/src"), "waiting", false));
    assert!(!decide(Some(raw), Some("/w/app/src"), "done", false));
    assert!(decide(Some(raw), Some("/w/app-other"), "done", false));
}
