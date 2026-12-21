use gpui::TestAppContext;
use orrery_win::boot::args::StartOpts;
use orrery_win::features::settings::{AboutInfo, SettingsPage, SettingsView, apply_custom, custom_current, reset_custom, use_custom};
use orrery_win::ui::theme::{ThemeId, set_theme, theme};
use orrery_win::vm::channels::{ChannelHub, FakeChannels};
use orrery_win::vm::custom_theme as ct;
use orrery_win::vm::prefs_store;
use orrery_win::window::main_win::install_globals;
use std::sync::Arc;

fn open(cx: &mut TestAppContext) -> (gpui::Entity<SettingsView>, &mut gpui::VisualTestContext) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(Arc::new(FakeChannels::default())));
    });
    let (v, vcx) = cx.add_window_view(|_, cx| SettingsView::new(SettingsPage::Appearance, Vec::new(), AboutInfo::default(), cx));
    vcx.run_until_parked();
    (v, vcx)
}

#[gpui::test]
fn custom_accent_reaches_the_theme_tokens_without_naming_a_theme_id(cx: &mut TestAppContext) {
    let (_v, cx) = open(cx);
    cx.update(|_, cx| {
        use_custom(cx);
        assert_eq!(theme(cx).id.source().0, "custom");
        let before = theme(cx).accent;
        let next = ct::with_accent(&custom_current(cx), "#cc3366").unwrap();
        apply_custom(&next, cx);
        let after = theme(cx).accent;
        assert_ne!(before, after);
        assert!(prefs_store::get(cx).custom_theme.as_deref().is_some_and(|s| s.contains("#cc3366")));
        reset_custom(cx);
        assert!(prefs_store::get(cx).custom_theme.is_none());
        assert_eq!(theme(cx).accent, before);
        set_theme(ThemeId::OrreryDark, cx);
    });
}

#[gpui::test]
fn appearance_page_renders_the_custom_group_and_survives_edits(cx: &mut TestAppContext) {
    let (_v, cx) = open(cx);
    cx.update(|_, cx| {
        let next = ct::with_auto_glow(&ct::with_clarity(&custom_current(cx), 75), false);
        apply_custom(&next, cx);
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        let cfg = custom_current(cx);
        assert_eq!((cfg.auto_glow, ct::clarity_step(&cfg)), (false, 75));
        reset_custom(cx);
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("set-column").is_some());
}
