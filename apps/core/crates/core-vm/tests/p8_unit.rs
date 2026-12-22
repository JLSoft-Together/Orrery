use core_vm::secret::{group_hits, scan_notice_due, SecretHit, SCAN_NOTICE_MS};

#[test]
fn scan_notice_waits_for_300_ms() {
    assert_eq!(SCAN_NOTICE_MS, 300);
    assert!(!scan_notice_due(299));
    assert!(scan_notice_due(300));
}

#[test]
fn secret_hit_debug_never_prints_the_masked_text() {
    let h = SecretHit { path: "a.ts".into(), line: 3, kind: "github".into(), masked: "ghp_REAL_LOOKING".into(), commit: None };
    let shown = format!("{h:?} {:?}", group_hits(std::slice::from_ref(&h)));
    assert!(!shown.contains("REAL_LOOKING"));
    assert!(shown.contains("a.ts:3"));
}
