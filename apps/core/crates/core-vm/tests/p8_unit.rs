use core_vm::deepseek::gate::{auto_sync_after_login, deepseek_blocker, launch_blocker, DeepSeekBlocker, DeepSeekStatus, SyncState};
use core_vm::deepseek::status_cache::{RefreshLevel, RefreshPlan, StatusCache, STATUS_TTL_MS};
use core_vm::secret::{group_hits, scan_notice_due, SecretHit, SCAN_NOTICE_MS};

fn ready() -> DeepSeekStatus {
    DeepSeekStatus { installed: true, logged_in: Some(true), sync: SyncState::Current, ..Default::default() }
}

#[test]
fn status_cache_asks_once_a_minute_unless_a_level_is_given() {
    let mut c = StatusCache::default();
    assert_eq!(c.plan(RefreshLevel::Cache, 1_000), RefreshPlan::Ask { fresh: false });
    c.settle(Some(ready()), 1_000);
    assert_eq!(c.plan(RefreshLevel::Cache, 1_000 + STATUS_TTL_MS - 1), RefreshPlan::Cached);
    assert_eq!(c.plan(RefreshLevel::Cache, 1_000 + STATUS_TTL_MS + 1), RefreshPlan::Ask { fresh: false });
    c.settle(Some(ready()), 70_000);
    assert_eq!(c.plan(RefreshLevel::Cli, 70_001), RefreshPlan::Ask { fresh: true });
    c.settle(Some(ready()), 70_001);
    assert_eq!(c.plan(RefreshLevel::Page, 70_002), RefreshPlan::Ask { fresh: false });
}

#[test]
fn status_cache_joins_the_inflight_ask_and_keeps_the_old_status_on_failure() {
    let mut c = StatusCache::default();
    assert_eq!(c.plan(RefreshLevel::Cache, 0), RefreshPlan::Ask { fresh: false });
    assert_eq!(c.plan(RefreshLevel::Cache, 1), RefreshPlan::Join);
    assert_eq!(c.plan(RefreshLevel::Cli, 2), RefreshPlan::Ask { fresh: true });
    c.settle(Some(ready()), 5);
    c.plan(RefreshLevel::Cli, 6);
    c.fail();
    assert!(c.status().is_some());
    c.settle(None, 9);
    assert!(c.status().is_some());
    assert_eq!(c.plan(RefreshLevel::Cache, 10), RefreshPlan::Cached);
}

#[test]
fn only_a_deepseek_pane_is_gated_and_an_unknown_status_goes_through() {
    let logged_out = DeepSeekStatus { logged_in: Some(false), ..ready() };
    assert_eq!(launch_blocker("deepseek", Some(&logged_out)), Some(DeepSeekBlocker::Login));
    assert_eq!(launch_blocker("claude", Some(&logged_out)), None);
    assert_eq!(launch_blocker("deepseek", None), None);
    assert_eq!(deepseek_blocker(Some(&ready())), None);
    assert!(!auto_sync_after_login(None));
}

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
