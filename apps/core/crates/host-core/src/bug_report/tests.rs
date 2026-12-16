use super::*;

fn text(name: &str, body: &str) -> Candidate {
    Candidate { name: name.into(), kind: "log", body: Body::Text(body.into()) }
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("orrery-bug-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn everything_fits_under_the_budget() {
    let sel = select(vec![text("report.txt", "abcd"), text("logs/a.log", "xyz")], 100);
    assert_eq!(sel.total, 7);
    assert!(sel.cut.is_empty() && sel.skipped.is_empty());
    assert!(manifest(&sel, 100).contains("logs/a.log\t3\n"));
}

#[test]
fn a_text_that_does_not_fit_keeps_its_last_bytes_and_later_ones_are_skipped() {
    let sel = select(vec![text("report.txt", "abcd"), text("logs/a.log", "0123456789"), text("logs/b.log", "zz")], 10);
    assert_eq!(sel.cut, vec!["logs/a.log"]);
    assert_eq!(sel.skipped, vec!["logs/b.log"]);
    let Chosen::Text(t) = &sel.entries[1].chosen else { panic!() };
    assert_eq!(t, "456789");
    assert_eq!(sel.total, 10);
    let m = manifest(&sel, 10);
    assert!(m.contains("logs/a.log\t6\tcut (kept last 6 of 10 bytes)"), "{m}");
    assert!(m.contains("logs/b.log\t2\tskipped"), "{m}");
}

#[test]
fn a_cut_never_splits_a_character() {
    let sel = select(vec![text("logs/a.log", "aéé")], 3);
    let Chosen::Text(t) = &sel.entries[0].chosen else { panic!() };
    assert_eq!(t, "é");
}

#[test]
fn dumps_that_do_not_fit_are_skipped_whole() {
    let cands = vec![text("report.txt", "abcd"), Candidate { name: "dumps/Orrery.exe.1.dmp".into(), kind: "dump", body: Body::File(PathBuf::from("x"), 50) }];
    let sel = select(cands, 20);
    assert_eq!(sel.skipped, vec!["dumps/Orrery.exe.1.dmp"]);
    assert_eq!(sel.entries.len(), 1);
}

#[test]
fn names_are_filtered() {
    assert!(wer_folder_ok("AppCrash_Orrery.exe_abc") && wer_folder_ok("AppCrash_orrery-core.exe_1") && !wer_folder_ok("AppCrash_chrome.exe_1"));
    assert!(dump_ok("Orrery.exe.1234.dmp") && dump_ok("orrery-core.exe.9.dmp") && !dump_ok("chrome.exe.1.dmp") && !dump_ok("Orrery.txt"));
    assert!(mac_report_ok("Orrery-2026.ips") && mac_report_ok("orrery-core_1.crash") && mac_report_ok("orrery-shell-1.ips") && !mac_report_ok("Safari.ips") && !mac_report_ok("Orrery.txt"));
}

#[test]
fn events_keep_only_orrery_blocks() {
    let raw = "Event[0]:\n  Application: Chrome.exe\n\nEvent[1]:\n  Faulting application name: ORRERY.EXE, version 4\n\nEvent[2]:\n  orrery-core.exe crashed\n";
    let out = filter_events(raw);
    assert!(out.contains("ORRERY.EXE") && out.contains("orrery-core.exe") && !out.contains("Chrome"), "{out}");
    assert_eq!(filter_events("nothing here\n"), "");
}

#[test]
fn utf16_reports_are_decoded() {
    let mut b = vec![0xFF, 0xFE];
    for u in "Sig=ok é".encode_utf16() {
        b.extend_from_slice(&u.to_le_bytes());
    }
    assert_eq!(decode_text(&b), "Sig=ok é");
    assert_eq!(decode_text(b"\xEF\xBB\xBFhi"), "hi");
}

#[test]
fn collection_masks_orders_and_zips() {
    let base = tmp("zip");
    let logs = base.join("logs");
    let local = base.join("local");
    let home = base.join("home");
    let wer = local.join("Microsoft/Windows/WER/ReportArchive/AppCrash_Orrery.exe_1");
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::create_dir_all(&wer).unwrap();
    std::fs::create_dir_all(local.join("CrashDumps")).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(logs.join("shell.log"), format!("start {}/p\nAPI_KEY=abcdef123456\n", home.display())).unwrap();
    std::fs::write(logs.join("notes.txt"), "no").unwrap();
    std::fs::write(wer.join("Report.wer"), "EventType=APPCRASH\n").unwrap();
    std::fs::create_dir_all(local.join("Microsoft/Windows/WER/ReportArchive/AppCrash_Other_2")).unwrap();
    std::fs::write(local.join("Microsoft/Windows/WER/ReportArchive/AppCrash_Other_2/Report.wer"), "other").unwrap();
    std::fs::write(local.join("CrashDumps/Orrery.exe.1234.dmp"), vec![7u8; 64]).unwrap();
    std::fs::write(local.join("CrashDumps/chrome.exe.1.dmp"), vec![7u8; 8]).unwrap();
    let r = Roots { logs, home: home.clone(), local_app_data: Some(local), platform: "win32".into() };
    let crashes = crash_candidates(&r, Some("Event[0]:\n orrery-shell.exe fault\n".into()), SystemTime::now());
    let names: Vec<_> = crashes.iter().map(|c| c.name.clone()).collect();
    assert_eq!(names, vec!["crashes/events.txt", "crashes/AppCrash_Orrery.exe_1/Report.wer"]);
    let all = assemble("REPORT".into(), "err at X", crashes, log_candidates(&r), dump_candidates(&r), &r);
    let order: Vec<_> = all.iter().map(|c| c.name.clone()).collect();
    assert_eq!(order, vec!["report.txt", "page-errors.txt", "crashes/events.txt", "crashes/AppCrash_Orrery.exe_1/Report.wer", "logs/shell.log", "dumps/Orrery.exe.1234.dmp"]);
    let sel = select(all, LIMIT);
    let out = base.join("out.zip");
    let m = manifest(&sel, LIMIT);
    write_zip(&sel, &m, &out).unwrap();
    let mut z = zip::ZipArchive::new(std::fs::File::open(&out).unwrap()).unwrap();
    let mut log = String::new();
    z.by_name("logs/shell.log").unwrap().read_to_string(&mut log).unwrap();
    assert!(log.contains("start ~/p") || log.contains("start ~\\p"), "{log}");
    assert!(!log.contains("abcdef123456"), "{log}");
    let mut dmp = vec![];
    z.by_name("dumps/Orrery.exe.1234.dmp").unwrap().read_to_end(&mut dmp).unwrap();
    assert_eq!(dmp.len(), 64);
    let mut man = String::new();
    z.by_name("manifest.txt").unwrap().read_to_string(&mut man).unwrap();
    assert!(man.contains("report.txt\t6"), "{man}");
    assert_eq!(z.len(), 7);
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn old_wer_reports_are_left_out() {
    let base = tmp("old");
    let local = base.join("local");
    let wer = local.join("Microsoft/Windows/WER/ReportQueue/AppCrash_orrery-core.exe_9");
    std::fs::create_dir_all(&wer).unwrap();
    std::fs::write(wer.join("Report.wer"), "x").unwrap();
    let r = Roots { logs: base.join("none"), home: base.clone(), local_app_data: Some(local), platform: "win32".into() };
    let future = SystemTime::now() + Duration::from_secs(40 * 86_400);
    assert!(crash_candidates(&r, None, future).is_empty());
    assert_eq!(crash_candidates(&r, None, SystemTime::now()).len(), 1);
    let _ = std::fs::remove_dir_all(base);
}
