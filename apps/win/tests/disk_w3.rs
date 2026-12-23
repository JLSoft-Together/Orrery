use gpui::{TestAppContext, VisualTestContext};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::disk::{AgentDataView, DiskView};
use orrery_win::vm::channels::{ChannelHub, FakeChannels, install_bus, publish};
use orrery_win::vm::disk_fmt::count_text;
use orrery_win::vm::disk_organize::parse_plan;
use orrery_win::window::main_win::install_globals;
use serde_json::{Value, json};
use std::sync::Arc;

fn boot(cx: &mut TestAppContext, fake: Arc<FakeChannels>) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(fake));
        install_bus(cx);
    });
}

fn busy_state() -> Value {
    json!({ "places": [{ "agent": "claude", "root": "F:\\a\\.claude", "exists": true, "linkTarget": null, "move": null }], "claudeApp": null, "busy": "scan", "recovered": [] })
}

#[gpui::test]
fn agent_data_drops_the_measuring_state_once_the_scan_returns(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:agentdata-state", busy_state()).with("ccm:agentdata-scan", json!([{ "agent": "codex", "root": "F:\\a\\.codex", "exists": true, "files": 0, "bytes": 0, "groups": [] }])));
    boot(cx, fake.clone());
    let (v, cx): (_, &mut VisualTestContext) = cx.add_window_view(|_, cx| AgentDataView::new(cx));
    cx.run_until_parked();
    assert!(fake.called("ccm:agentdata-state") >= 2, "state is read again after the scan");
    assert!(v.read_with(cx, |v, _| v.running().is_none()));
}

#[gpui::test]
fn the_disk_status_is_read_again_when_a_scan_ends(cx: &mut TestAppContext) {
    let fake = Arc::new(FakeChannels::default().with("ccm:diskmap-volumes", json!([])).with("ccm:diskmap-status", json!({ "scanning": false, "paused": false, "indexed": true, "roots": [], "entries": 3 })));
    boot(cx, fake.clone());
    let (_v, cx): (_, &mut VisualTestContext) = cx.add_window_view(|_, cx| DiskView::new(cx));
    cx.run_until_parked();
    let before = fake.called("ccm:diskmap-status");
    cx.update(|_, cx| publish("ccm:diskmap-done", json!({ "ok": true }), cx));
    cx.run_until_parked();
    assert_eq!(fake.called("ccm:diskmap-status"), before + 1);
}

#[test]
fn counts_never_show_a_negative_zero() {
    assert_eq!(count_text(-0.0), "0");
    assert_eq!(count_text(0.0), "0");
    assert_eq!(count_text(-3.0), "0");
    assert_eq!(count_text(f64::NAN), "0");
    assert_eq!(count_text(f64::INFINITY), "0");
    assert_eq!(count_text(11.0), "11");
    assert_eq!(count_text(2.6), "3");
}

#[test]
fn an_empty_plan_still_reports_how_many_files_were_skipped() {
    let plan = parse_plan(&json!({ "id": "p", "source": "F:\\src", "items": [], "skipped": [{ "name": "a", "reason": "recent" }, { "name": "b", "reason": "hidden" }] }));
    assert!(plan.items.is_empty());
    assert_eq!(plan.skipped, 2);
}

#[test]
fn the_skipped_plan_text_exists_in_both_languages() {
    for lang in ["en", "vi"] {
        let raw = std::fs::read_to_string(format!("{}/i18n/w7/{lang}.json", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default();
        let map: serde_json::Value = serde_json::from_str(&raw).unwrap_or_default();
        let text = map["disk.organize.emptyPlanSkipped"].as_str().unwrap_or_default();
        assert!(text.contains("{skipped}"), "{lang}");
        assert!(!text.contains('\u{2014}') && !text.contains('\u{b7}'), "{lang}");
    }
}
