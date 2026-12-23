use super::super::pages::AboutInfo;
use super::*;
use crate::boot::args::StartOpts;
use crate::vm::channels::ChannelHub;
use crate::vm::fixture_channels::sample;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use std::cell::RefCell;
use std::sync::Arc;

fn open(cx: &mut TestAppContext, page: SettingsPage) -> (Entity<SettingsView>, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::window::main_win::install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(ChannelHub(Arc::new(sample())));
    });
    let (view, vcx) = cx.add_window_view(|_, cx| SettingsView::new(page, Vec::new(), AboutInfo::default(), cx));
    vcx.simulate_resize(gpui::size(S::COLUMN * 1.7, S::COLUMN * 1.2));
    vcx.run_until_parked();
    (view, vcx)
}

fn click(cx: &mut VisualTestContext, id: &'static str) {
    let at = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is not drawn")).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

#[gpui::test]
fn a_click_opens_one_section_at_the_top_and_a_new_page_starts_on_its_first_tab(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, SettingsPage::Remote);
    assert_eq!(view.read_with(cx, |s, _| s.tab_id()), "phones");
    view.update(cx, |s, _| s.scroll.set_offset(gpui::point(gpui::Pixels::ZERO, -S::CRUMB_H)));
    click(cx, "set-tab-security");
    assert_eq!(view.read_with(cx, |s, _| (s.tab_id(), s.scroll.offset().y)), ("security", gpui::Pixels::ZERO));
    view.update(cx, |s, cx| s.set_page(SettingsPage::Remote, cx));
    assert_eq!(view.read_with(cx, |s, _| s.tab_id()), "security");
    view.update(cx, |s, cx| s.set_page(SettingsPage::Notify, cx));
    assert_eq!(view.read_with(cx, |s, _| s.tab_id()), "events");
    view.update(cx, |s, cx| s.set_tab("security", cx));
    assert_eq!(view.read_with(cx, |s, _| s.tab_id()), "events");
    view.update(cx, |s, cx| s.set_page(SettingsPage::General, cx));
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |s, _| s.tab_id()), "");
    assert!(cx.debug_bounds("set-tabs").is_none());
}

#[gpui::test]
fn the_tab_row_stays_put_while_a_long_section_scrolls(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, SettingsPage::Notify);
    cx.simulate_resize(gpui::size(S::COLUMN * 1.7, S::CRUMB_H * 7.0));
    cx.run_until_parked();
    let before = cx.debug_bounds("set-tabs").expect("tabs");
    view.update(cx, |s, cx| {
        s.scroll.set_offset(gpui::point(gpui::Pixels::ZERO, -S::CRUMB_H * 2.0));
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("set-tabs").expect("tabs"), before);
    assert!(cx.debug_bounds("set-body").expect("body").top() >= before.bottom());
}

#[gpui::test]
fn every_tab_draws_inside_a_narrow_window(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, SettingsPage::General);
    let width = S::COLUMN * 1.1;
    cx.simulate_resize(gpui::size(width, S::COLUMN));
    for p in SettingsPage::ALL {
        view.update(cx, |s, cx| s.set_page(p, cx));
        for tb in p.tabs() {
            view.update(cx, |s, cx| s.set_tab(tb.id, cx));
            cx.run_until_parked();
            assert_eq!(view.read_with(cx, |s, _| s.tab_id()), tb.id);
            let bar = cx.debug_bounds("set-tabs").expect("tabs");
            assert!(bar.right() <= width, "{} {}", p.id(), tb.id);
            assert!(cx.debug_bounds("set-column").expect("column").right() <= width, "{} {}", p.id(), tb.id);
        }
    }
}

#[gpui::test]
fn a_search_hit_opens_the_tab_that_holds_it(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, SettingsPage::General);
    for (id, page, tab) in [("remoteLog", SettingsPage::Remote, "security"), ("remoteAwake", SettingsPage::Remote, "away"), ("tgBrief", SettingsPage::Telegram, "times"), ("autoSave", SettingsPage::Workspace, "editor"), ("phone", SettingsPage::Notify, "push")] {
        let hit = crate::vm::settings_reg::entries().iter().find(|e| e.id == id).map(|e| SettingsHit { page: e.page.clone(), id: e.id.clone(), label: String::new() }).expect("entry");
        view.update(cx, |s, cx| s.jump(&hit, cx));
        cx.run_until_parked();
        assert_eq!(view.read_with(cx, |s, _| (s.page(), s.tab_id())), (page, tab), "{id}");
    }
}

#[gpui::test]
fn the_integrations_tab_is_passed_to_the_extensions_view(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, SettingsPage::Integrations);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = seen.clone();
    let inner = cx.update(|_, cx| cx.new(|_| gpui::Empty));
    let host = ExtHost { view: inner.into(), select: Rc::new(move |id, _| log.borrow_mut().push(id.to_owned())), count: Rc::new(|id, _| (id == "hooks").then_some(46)) };
    view.update(cx, |s, cx| s.set_integrations_extra(host, cx));
    click(cx, "set-tab-mcp");
    view.update(cx, |s, cx| s.set_page(SettingsPage::Data, cx));
    view.update(cx, |s, cx| s.set_page(SettingsPage::Integrations, cx));
    assert_eq!(*seen.borrow(), ["github", "mcp", "github"]);
    view.read_with(cx, |s, cx| assert_eq!((s.tab_count("hooks", cx), s.tab_count("mcp", cx)), (Some(46), None)));
}
