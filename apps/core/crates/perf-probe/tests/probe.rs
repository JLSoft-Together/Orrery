use perf_probe::{header, iso_utc, sample_self, CountingAlloc, CpuTracker, Row, COLUMNS};

#[global_allocator]
static A: CountingAlloc = CountingAlloc;

#[test]
fn header_matches_node_columns() {
    assert_eq!(COLUMNS.len(), 18);
    assert_eq!(header().split(',').count(), 18);
    assert!(header().starts_with("t_s,iso,app_private_mb"));
    assert!(header().ends_with("frames_n,window_state"));
}

#[test]
fn row_has_one_cell_per_column() {
    let r = Row { t_s: Some(5.04), app_private_mb: Some(109.26), threads: Some(12), window_state: Some("hidden".into()), ..Row::default() };
    let csv = r.to_csv();
    assert_eq!(csv.split(',').count(), 18);
    assert!(csv.starts_with("5,,109.3,"));
    assert!(csv.ends_with(",hidden"));
}

#[test]
fn cpu_tracker_percent_of_one_core() {
    let mut t = CpuTracker::new();
    assert_eq!(t.update(1_000_000_000, 10_000_000_000), None);
    let p = t.update(1_500_000_000, 11_000_000_000).unwrap();
    assert!((p - 50.0).abs() < 1e-9);
    assert_eq!(t.update(1_400_000_000, 12_000_000_000), None);
}

#[test]
fn iso_known_values() {
    assert_eq!(iso_utc(0), "1970-01-01T00:00:00.000Z");
    assert_eq!(iso_utc(1_700_000_000_123), "2023-11-14T22:13:20.123Z");
    assert_eq!(iso_utc(951_782_400_000), "2000-02-29T00:00:00.000Z");
}

#[test]
fn allocator_counts_live_bytes() {
    let before = perf_probe::live_bytes();
    let v: Vec<u8> = vec![1u8; 8 * 1024 * 1024];
    let mid = perf_probe::live_bytes();
    assert!(mid + 1024 * 1024 >= before + 8 * 1024 * 1024);
    drop(v);
    let after = perf_probe::live_bytes();
    assert!(after + 4 * 1024 * 1024 < mid);
}

#[cfg(any(target_os = "macos", windows))]
#[test]
fn sample_self_reads_memory_and_cpu() {
    let s = sample_self().expect("sample");
    assert!(s.private_bytes > 1024 * 1024);
    assert!(s.ws_bytes > 1024 * 1024);
    let burn: u64 = (0..30_000_000u64).fold(0, |a, b| a.wrapping_add(b ^ a));
    assert!(burn > 0);
    let s2 = sample_self().expect("sample");
    assert!(s2.cpu_ns >= s.cpu_ns);
}

#[cfg(target_os = "macos")]
#[test]
fn sample_self_reads_threads_and_fds_on_mac() {
    let s = sample_self().expect("sample");
    assert!(s.threads.unwrap_or(0) >= 1);
    assert!(s.fds.unwrap_or(0) >= 3);
}

#[test]
fn sample_missing_pid_is_none() {
    assert!(perf_probe::sample_pid(u32::MAX - 1).is_none());
    let _ = sample_self();
}
