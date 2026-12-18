use std::path::PathBuf;

use serde_json::json;

use super::*;
    #[test]
    fn kinds_follow_the_electron_rules() {
        assert_eq!(env_value(false, true, false)["kind"], "nsis");
        assert_eq!(env_value(false, false, false)["kind"], "mac");
        let dev = env_value(true, true, false);
        assert_eq!(dev["kind"], "dev");
        assert_eq!(dev["assetKind"], "nsis");
        assert_eq!(dev["canDownload"], false);
        assert_eq!(env_value(true, false, true)["canDownload"], true);
        assert_eq!(env_value(true, false, true)["assetKind"], "mac");
        assert_eq!(env_value(false, true, false)["canDownload"], true);
    }

    #[test]
    fn the_mac_bundle_and_script_match_the_electron_installer() {
        assert_eq!(mac_bundle_of("/Applications/Orrery.app/Contents/MacOS/Orrery").as_deref(), Some("/Applications/Orrery.app"));
        assert!(mac_bundle_of("/usr/bin/x").is_none());
        let s = mac_script(42, "/tmp/m", "/tmp/m/Orrery.app", "/Applications/O'rrery.app");
        assert!(s.starts_with("#!/bin/sh\nwhile kill -0 42"));
        assert!(s.contains("ditto '/tmp/m/Orrery.app' '/Applications/O'\\''rrery.app.ccm-new'"));
        assert!(s.contains("open '/Applications/O'\\''rrery.app'"));
        assert!(s.ends_with("rm -f \"$0\"\n"));
    }

    fn scratch(name: &str) -> PathBuf {
        let d = crate::config::test_temp_dir().join(format!("orrery-uh-test-{name}-{}-{}", std::process::id(), crate::config::random_hex(4)));
        std::fs::create_dir_all(d.join("updates")).unwrap();
        std::fs::canonicalize(&d).unwrap()
    }

    #[test]
    fn a_missing_file_is_not_prepared() {
        let d = scratch("missing");
        assert_eq!(prepare_channel(&d, &json!({ "file": "/definitely/missing.dmg" }), Channel::Stable, "5.0.0"), Err("install"));
        assert_eq!(prepare_channel(&d, &json!({}), Channel::Stable, "5.0.0"), Err("install"));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn update_names_follow_the_release_assets() {
        assert!(update_name_ok("Orrery-Setup-2.5.0.exe", true));
        assert!(update_name_ok("orrery-setup-2.5.0.EXE", true));
        assert!(!update_name_ok("Orrery-Setup-.exe", true));
        assert!(!update_name_ok("Orrery-2.5.0-arm64.dmg", true));
        assert!(update_name_ok("Orrery-2.5.0-arm64.dmg", false));
        assert!(!update_name_ok("Orrery-Setup-2.5.0.exe", false));
        assert!(!update_name_ok("Orrery-evil name.dmg", false));
        assert!(!update_name_ok("evil.dmg", false));
        assert!(update_name_ok("Orrery_Setup_5.0.0.exe", true));
        assert!(update_name_ok("Orrery_5.0.0_arm64.dmg", false));
        assert!(update_name_ok("Orrery_5.0.0_x64.dmg", false));
        assert!(!update_name_ok("Orrery_Setup_5.0.0.exe", false));
        assert!(!update_name_ok("Orrery_5.0.0_arm64.dmg", true));
        assert!(!update_name_ok("Orrery_Preview_Setup_5.0.0.exe", true));
        assert!(!update_name_ok("Orrery_Preview_5.0.0_arm64.dmg", false));
        assert!(!update_name_ok("Orrery_Setup_.exe", true));
        assert!(!update_name_ok("Orrery_Setup_x.exe", true));
        assert!(!update_name_ok("Orrery_5.0.0 evil_arm64.dmg", false));
        assert!(!update_name_ok("Orrery_.dmg", false));
        assert!(!update_name_ok("Orrery_../x.dmg", false));
    }

    #[test]
    fn only_a_named_file_inside_the_updates_folder_is_accepted() {
        let d = scratch("accept");
        let good = d.join("updates").join("Orrery-Setup-2.5.0.exe");
        std::fs::write(&good, b"x").unwrap();
        assert_eq!(accept_update_file(&good.to_string_lossy(), &d, true), Some(good.clone()));
        let wrong_name = d.join("updates").join("evil.exe");
        std::fs::write(&wrong_name, b"x").unwrap();
        assert!(accept_update_file(&wrong_name.to_string_lossy(), &d, true).is_none());
        let outside = d.join("Orrery-Setup-2.5.0.exe");
        std::fs::write(&outside, b"x").unwrap();
        assert!(accept_update_file(&outside.to_string_lossy(), &d, true).is_none());
        let nested = d.join("updates").join("sub");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(nested.join("Orrery-Setup-2.5.0.exe"), b"x").unwrap();
        assert!(accept_update_file(&nested.join("Orrery-Setup-2.5.0.exe").to_string_lossy(), &d, true).is_none());
        let dotted = format!("{}/updates/../Orrery-Setup-2.5.0.exe", d.display());
        assert!(accept_update_file(&dotted, &d, true).is_none());
        assert!(accept_update_file("", &d, true).is_none());
        #[cfg(unix)]
        {
            let link = d.join("updates").join("Orrery-Setup-9.9.9.exe");
            std::os::unix::fs::symlink(&outside, &link).unwrap();
            assert!(accept_update_file(&link.to_string_lossy(), &d, true).is_none());
        }
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn the_pending_file_must_stay_inside_the_data_dir() {
        let d = scratch("pending");
        let ok = d.join("updates").join("pending.json");
        assert_eq!(inside_data_dir(&ok.to_string_lossy(), &d), Some(ok));
        assert!(inside_data_dir("/etc/passwd", &d).is_none());
        let dotted = format!("{}/../escape.json", d.display());
        assert!(inside_data_dir(&dotted, &d).is_none());
        #[cfg(unix)]
        {
            let target = std::env::temp_dir().join(format!("orrery-uh-victim-{}", std::process::id()));
            std::fs::write(&target, b"x").unwrap();
            let link = d.join("updates").join("link.json");
            std::os::unix::fs::symlink(&target, &link).unwrap();
            assert!(inside_data_dir(&link.to_string_lossy(), &d).is_none());
            let dir_link = d.join("dl");
            std::os::unix::fs::symlink(std::env::temp_dir(), &dir_link).unwrap();
            assert!(inside_data_dir(&dir_link.join("x.json").to_string_lossy(), &d).is_none());
            let _ = std::fs::remove_file(target);
        }
        let _ = std::fs::remove_dir_all(d);
    }

    #[cfg(unix)]
    #[test]
    fn the_install_script_is_private_and_never_overwritten() {
        use std::os::unix::fs::PermissionsExt;
        let d = scratch("script");
        let sh = d.join("updates").join("install-1.sh");
        write_private_new(&sh, "#!/bin/sh\n").unwrap();
        assert_eq!(std::fs::metadata(&sh).unwrap().permissions().mode() & 0o777, 0o600);
        assert!(write_private_new(&sh, "x").is_err());
        let m = d.join("updates").join("mnt-1");
        make_private_dir(&m).unwrap();
        assert_eq!(std::fs::metadata(&m).unwrap().permissions().mode() & 0o777, 0o700);
        assert!(make_private_dir(&m).is_err());
        let _ = std::fs::remove_dir_all(d);
    }
