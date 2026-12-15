use std::sync::Arc;

use super::*;
use crate::bug_report::{crash_candidates, Roots};
use crate::testing::{temp_core, FakeEffects, FakeUi};

fn item(name: &str, bytes: u64) -> Item {
    Item { name: name.into(), bytes }
}

fn set(keys: &[&str]) -> BTreeSet<String> {
    keys.iter().map(|k| (*k).to_owned()).collect()
}

#[test]
fn the_first_look_records_everything_and_nudges_nothing() {
    let d = diff_crashes(&[item("crashes/a.ips", 5), item(EVENTS_NAME, 90)], None);
    assert!(d.first && d.fresh.is_empty());
    assert_eq!(d.next, set(&["crashes/a.ips", "crashes/events.txt#90"]));
}

#[test]
fn a_new_report_or_a_grown_events_file_is_fresh_and_an_old_one_is_not() {
    let seen = set(&["crashes/a.ips", "crashes/events.txt#90"]);
    let same = diff_crashes(&[item("crashes/a.ips", 5), item(EVENTS_NAME, 90)], Some(&seen));
    assert!(same.fresh.is_empty() && !same.first);
    let more = diff_crashes(&[item("crashes/a.ips", 5), item("crashes/b.ips", 7), item(EVENTS_NAME, 120)], Some(&seen));
    assert_eq!(more.fresh, vec!["crashes/b.ips".to_owned(), EVENTS_NAME.to_owned()]);
    assert_eq!(more.next, set(&["crashes/a.ips", "crashes/b.ips", "crashes/events.txt#120"]));
}

#[test]
fn the_seen_file_round_trips_and_keeps_the_newest_200() {
    let (_core, dir) = temp_core("nudge-seen");
    std::fs::create_dir_all(&dir).unwrap();
    assert!(read_seen(&dir).is_none());
    let all: BTreeSet<String> = (0..250).map(|i| format!("crashes/{i:03}.ips")).collect();
    write_seen(&dir, &all).unwrap();
    let back = read_seen(&dir).unwrap();
    assert_eq!(back.len(), 200);
    assert!(back.contains("crashes/249.ips") && !back.contains("crashes/049.ips"));
    std::fs::write(dir.join(SEEN_FILE), "not json").unwrap();
    assert!(read_seen(&dir).is_none());
    let _ = std::fs::remove_dir_all(dir);
}

fn rig(tag: &str) -> (Arc<HostCore>, Arc<FakeUi>, Arc<FakeEffects>, std::path::PathBuf) {
    let (core, dir) = temp_core(tag);
    std::fs::create_dir_all(&dir).unwrap();
    let ui = Arc::new(FakeUi::new());
    let fx = Arc::new(FakeEffects::new());
    core.attach(ui.clone(), crate::ShellKind::Native(fx.clone()));
    (core, ui, fx, dir)
}

fn roots_of(dir: &std::path::Path) -> Roots {
    Roots { logs: dir.to_path_buf(), home: dir.to_path_buf(), local_app_data: None, platform: "linux".into() }
}

#[test]
fn a_panic_file_from_last_run_shows_one_toast_the_next_time_and_not_again() {
    let (core, _ui, _fx, dir) = rig("nudge-run");
    let first = crash_candidates(&roots_of(&dir), None, SystemTime::now());
    assert!(!check_with(&core, &first));
    crate::crash::write(&dir, &crate::crash::file_name(100, 0), "Orrery 9\nboom").unwrap();
    let again = crash_candidates(&roots_of(&dir), None, SystemTime::now());
    assert!(again.iter().any(|c| c.name == "crashes/panic-100-0.txt" && c.kind == "crash"));
    assert!(check_with(&core, &again));
    assert_eq!(core.services().toasts.len(), 1);
    assert!(!check_with(&core, &again));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_pref_turns_the_nudge_off_but_the_crash_is_still_marked_seen() {
    let (core, _ui, _fx, dir) = rig("nudge-off");
    let prefs = Arc::new(core_prefs::Prefs::open(&dir).unwrap());
    core.use_prefs(prefs.clone());
    check_with(&core, &[]);
    crate::crash::write(&dir, &crate::crash::file_name(5, 0), "x").unwrap();
    prefs.apply(&[core_prefs::PrefOp::Set { key: KEY_NUDGE.into(), value: "0".into() }]).unwrap();
    let c = crash_candidates(&roots_of(&dir), None, SystemTime::now());
    assert!(!check_with(&core, &c));
    assert_eq!(core.services().toasts.len(), 0);
    prefs.apply(&[core_prefs::PrefOp::Set { key: KEY_NUDGE.into(), value: "1".into() }]).unwrap();
    assert!(!check_with(&core, &c));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn tapping_the_toast_opens_the_about_settings_page() {
    let (core, _ui, fx, dir) = rig("nudge-act");
    assert!(!on_act(&core, TOAST_ID, "other"));
    assert!(!on_act(&core, "x", ACTION_OPEN));
    core.services().toasts.push(&core, crate::services::toast::bug_report_input(&core));
    core.services().toasts.act(&core, TOAST_ID, ACTION_OPEN);
    let dialogs = crate::sync::lock(&fx.dialogs).clone();
    assert!(matches!(dialogs.as_slice(), [crate::effects::NativeDialog::Settings { page: Some(p) }] if p == "about"));
    let _ = std::fs::remove_dir_all(dir);
}
