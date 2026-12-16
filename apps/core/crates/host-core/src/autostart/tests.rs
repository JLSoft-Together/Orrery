use super::*;
use core_instance::testdir::TempDir;

const EXE: &str = "/Applications/Orrery.app/Contents/MacOS/Orrery";

#[test]
fn entry_name_is_one_shared_name_for_every_channel() {
    assert_eq!(entry_name(), "Orrery");
    assert_eq!(launch_agent_file(Path::new("/h/Library/LaunchAgents")), PathBuf::from("/h/Library/LaunchAgents/Orrery.plist"));
    assert_eq!(launch_agent_dir(Path::new("/Users/a")), PathBuf::from("/Users/a/Library/LaunchAgents"));
}

#[test]
fn plist_matches_the_tauri_plugin_layout_and_passes_hidden() {
    let want = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n  <dict>\n  <key>Label</key>\n  <string>Orrery</string>\n  <key>AssociatedBundleIdentifiers</key>\n  <array></array>\n  <key>ProgramArguments</key>\n  <array><string>{EXE}</string><string>--hidden</string></array>\n  <key>RunAtLoad</key>\n  <true/>\n  </dict>\n</plist>"
    );
    assert_eq!(launch_agent_hidden(EXE), want);
    assert_eq!(launch_agent_arguments(&want), [EXE, "--hidden"]);
}

#[test]
fn plist_escapes_and_reads_back_special_paths() {
    let exe = "/Volumes/A & B/Orrery <x>.app/Contents/MacOS/Orrery";
    let text = launch_agent_hidden(exe);
    assert!(text.contains("A &amp; B") && text.contains("&lt;x&gt;"));
    assert_eq!(launch_agent_arguments(&text)[0], exe);
    assert!(launch_agent_arguments("<plist></plist>").is_empty());
}

#[test]
fn enable_state_disable_use_only_the_given_directory() {
    let t = TempDir::new("autostart");
    let dir = launch_agent_dir(t.path());
    assert_eq!(launch_agent_state(&dir, EXE), State::Off);
    launch_agent_enable(&dir, EXE).unwrap();
    assert!(dir.join("Orrery.plist").is_file());
    assert_eq!(std::fs::read_to_string(dir.join("Orrery.plist")).unwrap(), launch_agent_hidden(EXE));
    assert_eq!(launch_agent_state(&dir, EXE), State::On);
    let other = "/Applications/Orrery Preview.app/Contents/MacOS/Orrery Preview";
    assert_eq!(launch_agent_state(&dir, other), State::OnOther(EXE.into()));
    launch_agent_disable(&dir).unwrap();
    launch_agent_disable(&dir).unwrap();
    assert_eq!(launch_agent_state(&dir, EXE), State::Off);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
}

#[test]
fn enable_rejects_relative_or_control_paths() {
    let t = TempDir::new("autostart-bad");
    let dir = launch_agent_dir(t.path());
    assert!(launch_agent_enable(&dir, "Orrery").is_err());
    assert!(launch_agent_enable(&dir, "").is_err());
    assert!(launch_agent_enable(&dir, "/a\nb").is_err());
    assert!(!dir.exists());
}

#[test]
fn rewrite_only_when_the_entry_points_at_this_channels_own_old_exe() {
    let t = TempDir::new("autostart-own");
    let dir = launch_agent_dir(t.path());
    let preview = "/Applications/Orrery Preview.app/Contents/MacOS/Orrery Preview";
    launch_agent_enable(&dir, preview).unwrap();
    assert!(!launch_agent_rewrite_if_own(&dir, EXE, &[EXE]).unwrap());
    assert_eq!(launch_agent_state(&dir, preview), State::On);
    let old = "/Users/a/Applications/Orrery.app/Contents/MacOS/Orrery";
    launch_agent_enable(&dir, old).unwrap();
    assert!(launch_agent_rewrite_if_own(&dir, EXE, &[old, EXE]).unwrap());
    assert_eq!(launch_agent_state(&dir, EXE), State::On);
    assert!(!launch_agent_rewrite_if_own(&dir, EXE, &[old, EXE]).unwrap());
    let off = TempDir::new("autostart-off");
    assert!(!launch_agent_rewrite_if_own(&launch_agent_dir(off.path()), EXE, &[EXE]).unwrap());
}

#[test]
fn bundle_exe_path() {
    assert_eq!(mac_exe_in_bundle("/Applications/Orrery.app/", "Orrery"), EXE);
}

#[test]
fn run_value_quotes_the_exe_and_passes_hidden() {
    assert_eq!(run_value(r"C:\Program Files\Orrery\Orrery.exe").as_deref(), Some("\"C:\\Program Files\\Orrery\\Orrery.exe\" --hidden"));
    assert_eq!(run_value("  "), None);
    assert_eq!(run_value("C:\\a\"b.exe"), None);
    assert_eq!(run_value("C:\\a\nb.exe"), None);
    assert_eq!(RUN_KEY, r"Software\Microsoft\Windows\CurrentVersion\Run");
    assert!(APPROVED_KEY.ends_with(r"StartupApproved\Run"));
}

#[test]
fn run_value_round_trips_and_reads_nsis_and_legacy_forms() {
    let exe = r"C:\Users\a\AppData\Local\Orrery\Orrery.exe";
    let v = run_value(exe).unwrap();
    assert_eq!(parse_run_value(&v), Some((exe.into(), vec!["--hidden".into()])));
    assert_eq!(parse_run_value(&format!("\"{exe}\"")), Some((exe.into(), vec![])));
    assert_eq!(parse_run_value(r"C:\x\o.exe --hidden"), Some((r"C:\x\o.exe".into(), vec!["--hidden".into()])));
    assert_eq!(parse_run_value(""), None);
    assert_eq!(parse_run_value("\"unterminated"), None);
}

#[test]
fn startup_approved_bit_decides_disabled() {
    assert_eq!(approved_state(None), Approval::Unset);
    assert_eq!(approved_state(Some(&[])), Approval::Unset);
    for on in [2u8, 6] {
        assert_eq!(approved_state(Some(&[on, 0, 0, 0])), Approval::Enabled);
    }
    for off in [3u8, 7] {
        assert_eq!(approved_state(Some(&[off, 0, 0, 0])), Approval::Disabled);
    }
    assert_eq!(approved_bytes(true, 9), [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let off = approved_bytes(false, 0x0102);
    assert_eq!((off[0], off[4], off[5], off.len()), (3, 2, 1, 12));
    assert_eq!(approved_state(Some(&off)), Approval::Disabled);
}

#[test]
fn registry_state_respects_the_task_manager_switch() {
    let exe = r"C:\Orrery\Orrery.exe";
    let v = run_value(exe).unwrap();
    assert_eq!(state_from_registry(None, None, exe), State::Off);
    assert_eq!(state_from_registry(Some(&v), None, exe), State::On);
    assert_eq!(state_from_registry(Some(&v.to_uppercase()), Some(&[2, 0, 0, 0]), &exe.to_uppercase()), State::On);
    assert_eq!(state_from_registry(Some(&v), Some(&[3, 0, 0, 0]), exe), State::Off);
    assert_eq!(state_from_registry(Some(&v), None, r"C:\Orrery Preview\Orrery Preview.exe"), State::OnOther(exe.into()));
}

#[test]
fn installer_rewrites_only_its_own_dir_and_never_a_disabled_entry() {
    let own = [r"C:\Users\a\AppData\Local\Orrery"];
    let mine = run_value(r"C:\Users\a\AppData\Local\Orrery\Orrery.exe").unwrap();
    let preview = run_value(r"C:\Users\a\AppData\Local\Orrery Preview\Orrery Preview.exe").unwrap();
    assert!(installer_may_rewrite(Some(&mine), None, &own));
    assert!(installer_may_rewrite(Some(&mine.to_lowercase()), Some(&[2, 0, 0, 0]), &own));
    assert!(!installer_may_rewrite(Some(&preview), None, &own));
    assert!(!installer_may_rewrite(Some(&mine), Some(&[3, 0, 0, 0]), &own));
    assert!(!installer_may_rewrite(None, None, &own));
    assert!(!installer_may_rewrite(Some("garbage\""), None, &own));
    assert!(installer_may_rewrite(Some(&preview), None, &[r"C:\Users\a\AppData\Local\Orrery Preview\"]));
}

#[test]
fn run_value_name_and_keys_are_shared_across_channels() {
    assert_eq!(entry_name(), "Orrery");
    assert_eq!(RUN_KEY, r"Software\Microsoft\Windows\CurrentVersion\Run");
    assert_eq!(APPROVED_KEY, r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run");
}

#[test]
fn explicit_task_manager_off_stays_off_for_every_exe() {
    let exe = r"C:\Orrery\Orrery.exe";
    let v = run_value(exe).unwrap();
    for other in [exe, r"C:\Other\Orrery.exe"] {
        assert_eq!(state_from_registry(Some(&v), Some(&approved_bytes(false, 5)), other), State::Off);
    }
    assert_eq!(state_from_registry(Some(&v), Some(&approved_bytes(true, 0)), exe), State::On);
}

#[test]
fn aumid_follows_channel_and_debug() {
    use crate::channel::{app_id_for, Channel, DEV_APP_ID, PREVIEW_APP_ID};
    assert_eq!(app_id_for(Channel::Preview, false), PREVIEW_APP_ID);
    assert_eq!(app_id_for(Channel::Stable, false), "dev.ccm.monitor");
    assert_eq!(Channel::Preview.aumid(), PREVIEW_APP_ID);
    assert_ne!(Channel::Preview.aumid(), Channel::Stable.aumid());
    assert_eq!(app_id_for(Channel::Preview, true), DEV_APP_ID);
}
