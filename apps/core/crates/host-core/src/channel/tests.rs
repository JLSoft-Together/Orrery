use super::*;

#[test]
fn channel_never_changes_shared_identity() {
    let first = shared_identity(ALL[0]);
    for c in ALL {
        assert_eq!(shared_identity(c), first, "{c:?}");
    }
    assert_eq!(first.data_dir_name, "ccm");
    assert_eq!(first.legacy_app_id, "dev.ccm.monitor");
    assert_eq!(first.keyring_service, "Orrery");
    assert_eq!(first.link_scheme, "agent-monitor");
    assert_eq!(first.autostart_name, "Orrery");
}

#[test]
fn shared_identity_matches_the_places_that_really_use_it() {
    let dir = core_store::persist::datadir::default_data_dir(Some("C:\\L"), core_store::persist::datadir::Platform::Win32, "C:\\U");
    assert!(dir.ends_with(&format!("\\{DATA_DIR_NAME}")), "{dir}");
    let dir = core_store::persist::datadir::default_data_dir(None, core_store::persist::datadir::Platform::Darwin, "/Users/a");
    assert!(dir.ends_with(&format!("/{DATA_DIR_NAME}")), "{dir}");
    assert_eq!(crate::config::LINK_SCHEME, shared_identity(Channel::Preview).link_scheme);
    assert_eq!(core_instance::compat::RELEASE_ID, shared_identity(Channel::Stable).legacy_app_id);
    for c in ALL {
        assert!(c.app_id().starts_with(RELEASE_ID), "{c:?}");
    }
    assert_eq!(crate::autostart::entry_name(), AUTOSTART_NAME);
}

#[test]
fn only_preview_has_its_own_app_id_aumid_and_bundle() {
    assert_eq!(Channel::Tauri.app_id(), "dev.ccm.monitor");
    assert_eq!(Channel::Stable.app_id(), "dev.ccm.monitor");
    assert_eq!(Channel::Preview.app_id(), "dev.ccm.monitor.preview");
    assert_eq!(Channel::Preview.aumid(), "dev.ccm.monitor.preview");
    assert_eq!(Channel::Stable.aumid(), Channel::Tauri.aumid());
    assert_eq!(Channel::Preview.bundle_dir(), "Orrery Preview.app");
    assert_eq!(Channel::Stable.bundle_dir(), "Orrery.app");
    assert_eq!(Channel::Preview.display_name(), "Orrery Preview");
    assert_eq!(Channel::Stable.display_name(), "Orrery");
}

#[test]
fn debug_builds_use_the_dev_id_for_every_channel() {
    for c in ALL {
        assert_eq!(app_id_for(c, true), "dev.ccm.orrery.shell.dev");
        assert_eq!(app_id_for(c, false), c.app_id());
    }
}

#[test]
fn build_value_picks_the_channel() {
    assert_eq!(from_build(Some("preview")), Channel::Preview);
    assert_eq!(from_build(Some(" Stable ")), Channel::Stable);
    assert_eq!(from_build(Some("tauri")), Channel::Tauri);
    assert_eq!(from_build(Some("qa")), Channel::Stable);
    assert_eq!(from_build(None), Channel::Stable);
    for c in ALL {
        assert_eq!(Channel::parse(c.id()), Some(c));
    }
}

#[test]
fn version_json_names_a_channel_used_when_the_build_sets_none() {
    assert_eq!(channel_of(r#"{"channel":"preview"}"#).as_deref(), Some("preview"));
    assert_eq!(channel_of("{}"), None);
    let shipped = channel_of(VERSION_JSON).expect("channel in version.json");
    assert!(Channel::parse(&shipped).is_some(), "{shipped}");
}

#[test]
fn feeds_follow_the_channel() {
    assert_eq!(Channel::Tauri.feed(), None);
    assert_eq!(Channel::Preview.feed(), Some("feed-preview"));
    assert_eq!(Channel::Stable.feed(), Some("feed-stable"));
    assert!(!Channel::Tauri.is_native());
}

#[test]
fn version_comes_from_the_shared_version_json() {
    assert_eq!(version_of(r#"{"version":"5.0.0-preview.2"}"#).as_deref(), Some("5.0.0-preview.2"));
    assert_eq!(version_of(r#"{"version":""}"#), None);
    assert_eq!(version_of("nope"), None);
    assert_eq!(Some(version().to_owned()), version_of(VERSION_JSON));
    assert!(version().split('.').count() >= 3, "{}", version());
}
