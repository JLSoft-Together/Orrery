use super::*;

fn dir(tag: &str) -> PathBuf {
    let d = crate::config::test_temp_dir().join(format!("crash-{tag}-{}-{}", std::process::id(), crate::config::random_hex(4)));
    let _ = std::fs::remove_dir_all(&d);
    d
}

#[test]
fn crash_file_names_are_recognised_and_others_are_not() {
    assert_eq!(file_name(1_700_000_000, 3), "panic-1700000000-3.txt");
    assert!(is_crash_file("panic-1-0.txt"));
    assert!(!is_crash_file("panic-.txt"));
    assert!(!is_crash_file("panic-1.log"));
    assert!(!is_crash_file("shell.log"));
}

#[test]
fn the_report_carries_version_thread_location_message_and_a_capped_trace() {
    let long = "x".repeat(20_000);
    let r = render("1.2.3", 42, "main", "src/a.rs:9", "boom", &long);
    assert!(r.starts_with("Orrery 1.2.3\npanic at 42\nthread main\nsrc/a.rs:9\nboom\n"));
    assert!(r.len() < 9_000);
}

#[test]
fn writing_keeps_only_the_newest_files() {
    let d = dir("prune");
    for i in 0..13 {
        write(&d, &file_name(1_000 + i, 0), "body").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let names: Vec<String> = list(&d).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(names.len(), KEEP);
    assert_eq!(names[0], file_name(1_003, 0));
    assert_eq!(names[KEEP - 1], file_name(1_012, 0));
    std::fs::write(d.join(DIR).join("notes.txt"), "keep").unwrap();
    prune(&d.join(DIR), 1);
    assert!(d.join(DIR).join("notes.txt").exists());
    assert_eq!(list(&d).len(), 1);
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn a_panic_writes_a_crash_file_into_the_data_dir_and_flushes_prefs() {
    let (core, data) = crate::testing::temp_core("crash-hook");
    std::fs::create_dir_all(&data).unwrap();
    let prefs = Arc::new(core_prefs::Prefs::open(&data).unwrap());
    prefs.apply(&[core_prefs::PrefOp::Set { key: "ccm.crashProbe".into(), value: "1".into() }]).unwrap();
    core.use_prefs(prefs);
    let armed = Armed { dir: data.clone(), version: "9.9.9".into(), prefs: core.prefs() };
    let path = record(&armed, "probe", "src/x.rs:1", "probe panic").unwrap();
    assert_eq!(path.parent().unwrap(), data.join(DIR));
    let files = list(&data);
    assert_eq!(files.len(), 1);
    let body = std::fs::read_to_string(&files[0]).unwrap();
    assert!(body.contains("Orrery 9.9.9") && body.contains("thread probe") && body.contains("probe panic"), "{body}");
    assert!(std::fs::read_to_string(data.join(core_prefs::FILE)).unwrap().contains("ccm.crashProbe"));
    let _ = std::fs::remove_dir_all(data);
}

#[test]
fn installing_twice_arms_only_once() {
    let (core, data) = crate::testing::temp_core("crash-install");
    let first = install(&core);
    assert!(!install(&core) || !first);
    let _ = std::fs::remove_dir_all(data);
}
