use gpui::TestAppContext;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::onboarding::{OnboardingView, TourStep, WhatsNewView};
use orrery_win::ui::kit::Dismiss;
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::vm::prefs_store;
use orrery_win::window::main_win::install_globals;
use serde_json::json;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

fn fake() -> Arc<FakeChannels> {
    Arc::new(
        FakeChannels::default()
            .with("ccm:statusline-state", json!("none"))
            .with("ccm:hooks-state", json!("partial"))
            .with("ccm:statusline-enable", json!("ok"))
            .with("ccm:hooks-set", json!("failed")),
    )
}

fn boot(cx: &mut TestAppContext, f: Arc<FakeChannels>) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(f));
    });
}

#[gpui::test]
fn tour_walks_three_steps_then_setup_and_clamps_at_both_ends(cx: &mut TestAppContext) {
    boot(cx, fake());
    let (v, cx) = cx.add_window_view(|_, cx| OnboardingView::new(cx));
    cx.run_until_parked();
    assert_eq!(v.read_with(cx, |s, _| (s.step(), s.total())), (TourStep::Intro(0), 4));
    v.update(cx, |s, cx| s.go(-1, cx));
    assert_eq!(v.read_with(cx, |s, _| s.step()), TourStep::Intro(0));
    for _ in 0..10 {
        v.update(cx, |s, cx| s.go(1, cx));
    }
    assert_eq!(v.read_with(cx, |s, _| s.step()), TourStep::Setup);
    assert!(cx.debug_bounds("onboarding-modal").is_some());
}

#[gpui::test]
fn setup_lists_pending_items_and_enabling_writes_the_right_thing(cx: &mut TestAppContext) {
    let f = fake();
    boot(cx, f.clone());
    let (v, cx) = cx.add_window_view(|_, cx| OnboardingView::new(cx));
    cx.run_until_parked();
    let left = v.read_with(cx, |s, cx| s.pending(cx));
    assert_eq!(left, ["statusLine", "hooks"]);
    cx.update(|_, cx| prefs_store::update(cx, |p| p.set_flag("toast", false)));
    assert_eq!(v.read_with(cx, |s, cx| s.pending(cx)), ["toast", "statusLine", "hooks"]);
    v.update(cx, |s, cx| s.enable("toast", cx));
    cx.update(|_, cx| assert!(prefs_store::get(cx).flag("toast")));
    v.update(cx, |s, cx| s.enable("statusLine", cx));
    cx.run_until_parked();
    assert_eq!(f.called("ccm:statusline-enable"), 1);
    assert!(f.called("ccm:statusline-state") >= 2);
    v.update(cx, |s, cx| s.enable("hooks", cx));
    cx.run_until_parked();
    let hooks = f.calls().into_iter().find(|(c, _)| c == "ccm:hooks-set").unwrap();
    assert_eq!(hooks.1, vec![json!(true)]);
    v.update(cx, |s, cx| s.enable("nope", cx));
    assert_eq!(f.called("ccm:hooks-set"), 1);
}

#[gpui::test]
fn finishing_marks_the_tour_done_and_skips_the_first_whats_new(cx: &mut TestAppContext) {
    boot(cx, fake());
    let (v, cx) = cx.add_window_view(|_, cx| OnboardingView::new(cx));
    cx.run_until_parked();
    let closed = Rc::new(Cell::new(false));
    let flag = closed.clone();
    cx.update(|window, cx| {
        let _ = window;
        cx.subscribe(&v, move |_, _: &Dismiss, _| flag.set(true)).detach();
    });
    v.update(cx, |s, cx| s.finish(cx));
    assert!(closed.get());
    cx.update(|_, cx| {
        let p = prefs_store::get(cx);
        assert!(p.onboarding.tour_done);
        assert_eq!(p.onboarding.whats_new_seen.as_deref(), Some(orrery_win::boot::single::version()));
        assert!(!p.onboarding.setup_done);
        assert_eq!(orrery_win::vm::onboarding::decide(&p.onboarding, orrery_win::boot::single::version()), orrery_win::vm::onboarding::Intro::Nothing);
    });
}

#[gpui::test]
fn whats_new_shows_recent_releases_and_close_marks_the_version_seen(cx: &mut TestAppContext) {
    boot(cx, fake());
    let (v, cx) = cx.add_window_view(|_, cx| WhatsNewView::new(cx));
    cx.run_until_parked();
    assert_eq!(v.read_with(cx, |s, _| s.releases().len()), 3);
    assert!(cx.debug_bounds("whats-new-modal").is_some());
    let closed = Rc::new(Cell::new(false));
    let flag = closed.clone();
    cx.update(|_, cx| cx.subscribe(&v, move |_, _: &Dismiss, _| flag.set(true)).detach());
    v.update(cx, |s, cx| s.close(cx));
    assert!(closed.get());
    cx.update(|_, cx| assert_eq!(prefs_store::get(cx).onboarding.whats_new_seen.as_deref(), Some(orrery_win::boot::single::version())));
}

#[gpui::test]
fn core_cancel_is_silent_and_a_real_failure_shows_the_banner(cx: &mut TestAppContext) {
    let f = fake();
    f.set("ccm:statusline-enable", json!("cancelled"));
    boot(cx, f.clone());
    let (v, cx) = cx.add_window_view(|_, cx| OnboardingView::new(cx));
    cx.run_until_parked();
    v.update(cx, |s, cx| s.enable("statusLine", cx));
    cx.run_until_parked();
    assert!(!v.read_with(cx, |s, _| s.setup_failed()));
    f.set("ccm:statusline-enable", json!("failed"));
    v.update(cx, |s, cx| s.enable("statusLine", cx));
    cx.run_until_parked();
    assert!(v.read_with(cx, |s, _| s.setup_failed()));
}
