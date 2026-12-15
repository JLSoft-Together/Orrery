use core_vm::disk::build_clean::parse_trash;
use core_vm::disk::clean::{days_to_store, folders_to_store, load_days, load_folders};
use core_vm::disk::map::{only_mounts, parse_chart, parse_level, parse_roots};
use core_vm::disk::search::{fast_scan_drive, fast_scan_error, FastScanError, FastVolume};
use core_vm::history::heatmap::weekday_of;
use core_vm::resources::dev_tools::{base64_bytes, stamp_views, uuid_count, UUID_MAX};
use core_vm::resources::dev_url::scan_urls;

#[test]
fn days_and_folders_round_trip_through_storage_strings() {
    assert_eq!(load_days(None), 30.0);
    assert_eq!(load_days(Some("0")), 1.0);
    assert_eq!(load_days(Some("99999")), 3650.0);
    assert_eq!(load_days(Some("abc")), 30.0);
    assert_eq!(days_to_store(12.4), "12");
    assert_eq!(load_folders(Some("[\"a\",\"\",3,\"b\"]")), vec!["a".to_string(), "b".to_string()]);
    assert!(load_folders(Some("{")).is_empty());
    let many: Vec<String> = (0..60).map(|i| i.to_string()).collect();
    assert_eq!(load_folders(Some(&folders_to_store(&many))).len(), 50);
}

#[test]
fn level_chart_roots_and_trash_parse_defaults() {
    assert_eq!(parse_level(Some("max")), "max");
    assert_eq!(parse_level(Some("x")), "balanced");
    assert_eq!(parse_chart(Some("sunburst")), "sunburst");
    assert_eq!(parse_chart(None), "treemap");
    assert_eq!(parse_roots(Some("[\"C:\\\\\",1]")), Some(vec!["C:\\".to_string()]));
    assert_eq!(parse_roots(Some("{}")), None);
    assert_eq!(parse_roots(None), None);
    assert!(parse_trash(Some("1")));
    assert!(!parse_trash(Some("0")));
    let roots = vec!["c:\\".to_string(), "C:/".to_string(), "D:\\".to_string()];
    let mounts = vec!["C:\\".to_string()];
    assert_eq!(only_mounts(&roots, &mounts), vec!["C:\\".to_string()]);
}

#[test]
fn fast_scan_only_for_local_ntfs_drives() {
    let v = |mount: &str, fs: &str, kind: &str, network: bool| FastVolume { mount: mount.into(), fs: fs.into(), kind: kind.into(), network };
    assert_eq!(fast_scan_drive(&v("d:\\", "NTFS", "fixed", false)), Some("D".into()));
    assert_eq!(fast_scan_drive(&v("D:", "NTFS", "removable", false)), Some("D".into()));
    assert_eq!(fast_scan_drive(&v("D:\\", "exFAT", "fixed", false)), None);
    assert_eq!(fast_scan_drive(&v("D:\\", "NTFS", "fixed", true)), None);
    assert_eq!(fast_scan_drive(&v("/", "NTFS", "fixed", false)), None);
    assert_eq!(fast_scan_error(Some("elevation-declined")), FastScanError::Declined);
    assert_eq!(fast_scan_error(Some("unavailable")), FastScanError::Unsupported);
    assert_eq!(fast_scan_error(None), FastScanError::Failed);
}

#[test]
fn weekday_is_monday_first() {
    assert_eq!(weekday_of("2026-12-14"), Some(0));
    assert_eq!(weekday_of("2026-12-20"), Some(6));
    assert_eq!(weekday_of("nope"), None);
    assert_eq!(weekday_of("2026-13-01"), None);
}

#[test]
fn base64_bytes_and_stamp_views() {
    assert_eq!(base64_bytes("/w=="), Some(vec![255]));
    assert_eq!(base64_bytes("Zm=9v"), None);
    assert_eq!(base64_bytes("a$b"), None);
    let v = stamp_views(1_700_000_000_123.0);
    assert_eq!((v.seconds.as_str(), v.millis.as_str(), v.iso.as_str()), ("1700000000", "1700000000123", "2023-11-14T22:13:20.123Z"));
    assert_eq!(stamp_views(-86_400_000.0).iso, "1969-12-31T00:00:00.000Z");
}

#[test]
fn uuid_count_clamps() {
    assert_eq!(uuid_count(0.0), 1);
    assert_eq!(uuid_count(-3.0), 1);
    assert_eq!(uuid_count(f64::NAN), 1);
    assert_eq!(uuid_count(2.9), 2);
    assert_eq!(uuid_count(10_000.0), UUID_MAX);
}

#[test]
fn url_scan_handles_edges() {
    assert_eq!(scan_urls("x http://localhost:12345678/a b"), vec!["http://localhost:12345".to_string()]);
    assert!(scan_urls("xhttp://localhost:3000").is_empty());
    assert_eq!(scan_urls("HTTPS://[::1]:8443/x)y"), vec!["HTTPS://[::1]:8443/x".to_string()]);
    assert!(scan_urls("http://localhost:3").is_empty());
}
