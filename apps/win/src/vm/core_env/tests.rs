use super::*;

const NONE: fn(&str) -> Option<String> = |_| None;

fn vars(list: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
    move |k| list.iter().find(|(n, _)| *n == k).map(|(_, v)| (*v).to_owned())
}

#[test]
fn own_data_dir_and_port_never_the_owner_app() {
    let base = Path::new("/as");
    let none = defaults(Identity::Dev, &NONE, base);
    assert_eq!(none[0], ("CCM_DATA_DIR", base.join("ccm-native-win-dev").to_string_lossy().into_owned()));
    assert_eq!(none[1], ("CCM_PORT", "4437".to_owned()));
    assert_eq!(none[2], ("CCM_KEYRING_SERVICE", "Orrery Win Dev".to_owned()));
    for port in RESERVED {
        let got = defaults(Identity::Dev, &|k| (k == "CCM_PORT").then(|| port.to_owned()), base);
        assert!(got.contains(&("CCM_PORT", PORT.to_owned())), "{port}");
    }
    for id in [Identity::Dev, Identity::Real] {
        let custom = defaults(id, &|k| matches!(k, "CCM_PORT" | "CCM_DATA_DIR" | "CCM_KEYRING_SERVICE").then(|| "4999".to_owned()), base);
        assert!(custom.is_empty(), "{id:?}");
    }
}

#[test]
fn only_a_release_build_without_e2e_is_the_real_app() {
    assert_eq!(identity_for(true, false), Identity::Real);
    assert_eq!(identity_for(true, true), Identity::Dev);
    assert_eq!(identity_for(false, false), Identity::Dev);
    assert_eq!(identity_for(false, true), Identity::Dev);
}

#[cfg(windows)]
#[test]
fn the_real_app_uses_the_folder_port_and_keyring_of_the_installed_one() {
    let get = vars(&[("LOCALAPPDATA", "C:\\Users\\a\\AppData\\Local"), ("USERPROFILE", "C:\\Users\\a")]);
    let got = defaults(Identity::Real, &get, Path::new("C:\\Users\\a\\AppData\\Roaming"));
    assert_eq!(
        got,
        [("CCM_DATA_DIR", "C:\\Users\\a\\AppData\\Local\\ccm".to_owned()), ("CCM_PORT", "4317".to_owned()), ("CCM_KEYRING_SERVICE", "Orrery".to_owned())]
    );
    for blank in [vars(&[("USERPROFILE", "C:\\Users\\a")]), vars(&[("LOCALAPPDATA", ""), ("USERPROFILE", "C:\\Users\\a")])] {
        assert_eq!(real_data_dir(&blank), PathBuf::from("C:\\Users\\a\\AppData\\Local\\ccm"));
    }
}

#[cfg(feature = "host")]
#[test]
fn the_real_names_match_the_shared_identity() {
    use host_core::channel::{Channel, shared_identity};
    let shared = shared_identity(Channel::Stable);
    assert_eq!((REAL_DATA_FOLDER, REAL_KEYRING), (shared.data_dir_name, shared.keyring_service));
}

#[test]
fn the_environment_wins_over_the_real_defaults() {
    let get = vars(&[("CCM_DATA_DIR", "/mine"), ("CCM_PORT", "4555"), ("CCM_KEYRING_SERVICE", "Mine"), ("LOCALAPPDATA", "/local")]);
    let at = |k: &str| resolve(Identity::Real, &get, Path::new("/as"), k);
    assert_eq!((at("CCM_DATA_DIR").as_deref(), at("CCM_PORT").as_deref(), at("CCM_KEYRING_SERVICE").as_deref()), (Some("/mine"), Some("4555"), Some("Mine")));
    assert_eq!(at("CCM_CODEX"), None);
}

#[test]
fn a_test_process_is_never_the_real_app() {
    assert_eq!(current(), Identity::Dev);
    let real = real_data_dir(&|k| std::env::var(k).ok());
    assert_ne!(data_dir(), real);
    assert_ne!(lookup("CCM_PORT").as_deref(), Some(REAL_PORT));
    assert_ne!(lookup("CCM_KEYRING_SERVICE").as_deref(), Some(REAL_KEYRING));
}

#[test]
fn a_release_test_or_e2e_run_is_shielded_from_the_real_defaults_of_the_core() {
    let base = Path::new("/as");
    let dev = |k: &str| shield(Identity::Dev, true, &NONE, base, k);
    assert_eq!(dev("CCM_DATA_DIR"), Some(base.join(DATA_FOLDER).to_string_lossy().into_owned()));
    assert_eq!(dev("CCM_PORT").as_deref(), Some(PORT));
    let real_port = vars(&[("CCM_PORT", "4317"), ("CCM_KEYRING_SERVICE", "Orrery")]);
    assert_eq!(shield(Identity::Dev, true, &real_port, base, "CCM_PORT").as_deref(), Some(PORT));
    assert_eq!(shield_keyring(Identity::Dev, true, &NONE).as_deref(), Some(KEYRING));
    assert_eq!(shield_keyring(Identity::Dev, true, &real_port).as_deref(), Some(KEYRING));
    assert_eq!(shield_keyring(Identity::Dev, true, &vars(&[("CCM_KEYRING_SERVICE", "Orrery Win Test")])).as_deref(), Some("Orrery Win Test"));
    for (id, release) in [(Identity::Real, true), (Identity::Dev, false)] {
        assert_eq!(shield(id, release, &NONE, base, "CCM_DATA_DIR"), None, "{id:?} {release}");
        assert_eq!(shield_keyring(id, release, &NONE), None, "{id:?} {release}");
    }
}

#[test]
fn the_registry_is_left_alone_by_release_runs_that_are_not_the_installed_app() {
    let moved = vars(&[("CCM_DATA_DIR", "/mine")]);
    assert!(may_register(Identity::Real, true, &NONE));
    assert!(!may_register(Identity::Real, true, &moved));
    assert!(!may_register(Identity::Dev, true, &NONE));
    assert!(may_register(Identity::Dev, false, &moved));
}
