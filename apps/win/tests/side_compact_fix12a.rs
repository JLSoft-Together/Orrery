#![cfg(windows)]

use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{AnyView, Entity, Modifiers, TestAppContext, VisualTestContext};
use orrery_win::app::root::{Page, Root};
use orrery_win::features::changes::ChangesView;
use orrery_win::features::gitlog::LogView;
use orrery_win::features::gitlog::wanted::wants_push;
use orrery_win::features::workspace::SideTab;
use orrery_win::features::workspace::layout::{TabKind, ToolTab};
use orrery_win::ui::theme::ThemeId;
use rail_orca4_support::{bounds, stage};

const ORRERY: &str = "/Users/dev/work/orrery";

fn open(root: &Entity<Root>, tab: SideTab, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            r.show_page(Page::Workspace, window, cx);
            let ws = r.workspace().clone();
            ws.update(cx, |w, cx| w.open_session("t-rail", window, cx));
            r.show_side_right(tab, window, cx);
        })
    });
    cx.run_until_parked();
}

fn side_view(root: &Entity<Root>, tab: SideTab, cx: &mut VisualTestContext) -> AnyView {
    root.read_with(cx, |r, cx| r.side_right().read(cx).view(tab)).expect("sidebar view")
}

fn active_tool(root: &Entity<Root>, cx: &mut VisualTestContext) -> (Option<TabKind>, Option<AnyView>) {
    root.read_with(cx, |r, cx| {
        let w = r.workspace().read(cx);
        (w.layout().active_tab().map(|t| t.kind.clone()), w.active_tool())
    })
}

fn click(cx: &mut VisualTestContext, selector: &str) {
    let at = bounds(cx, selector).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

#[gpui::test]
fn sidebar_changes_lists_files_only_and_a_click_opens_the_diff_as_a_tool_tab(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, SideTab::Changes, cx);
    let side = side_view(&root, SideTab::Changes, cx).downcast::<ChangesView>().expect("changes");
    assert!(side.read_with(cx, |v, _| v.is_compact()));
    let (list, body) = (bounds(cx, "chg-file-0"), bounds(cx, "side-right.body"));
    assert!(list.right() >= body.right() - gpui::px(1.0), "the file list fills the sidebar: {list:?} in {body:?}");
    assert!(cx.debug_bounds("chg-side-u").is_none(), "no diff controls in the compact header");
    assert_eq!(side.read_with(cx, |v, _| v.state().selected.clone()), None, "the compact list loads no diff by itself");
    let path = side.read_with(cx, |v, _| v.state().files[1].path.clone());
    click(cx, "chg-file-1");
    let (kind, view) = active_tool(&root, cx);
    assert_eq!(kind, Some(TabKind::Tool(ToolTab::Changes { repo: ORRERY.into() })));
    let tab = view.expect("tool view").downcast::<ChangesView>().expect("changes tab");
    assert!(!tab.read_with(cx, |v, _| v.is_compact()), "the tab keeps the full view");
    assert_eq!(tab.read_with(cx, |v, _| v.state().selected.clone()), Some(path.clone()), "the tab shows the clicked file");
    assert_eq!(side.read_with(cx, |v, _| v.state().selected.clone()), Some(path), "the sidebar marks the open file");
    assert!(tab.read_with(cx, |v, _| !v.state().diff.rows.is_empty()), "the tab loaded the diff");
    assert!(side.read_with(cx, |v, _| v.state().diff.rows.is_empty()), "the sidebar still holds no diff");
}

#[gpui::test]
fn sidebar_git_log_lists_commits_only_and_a_click_opens_the_commit_in_a_tool_tab(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralLight, Mode::Off, cx);
    open(&root, SideTab::Log, cx);
    let side = side_view(&root, SideTab::Log, cx).downcast::<LogView>().expect("log");
    assert!(side.read_with(cx, |v, _| v.is_compact()));
    let (compact, row) = (bounds(cx, "gitlog-compact"), bounds(cx, "log-row-0"));
    assert!(f32::from(row.top() - compact.top()) <= 48.0, "rows sit right under the header, no filter bar: {}", f32::from(row.top() - compact.top()));
    let hash = side.read_with(cx, |v, _| v.state().commits[1].hash.clone());
    assert!(side.read_with(cx, |v, _| v.commit_info().is_none()), "the sidebar loads no commit detail on start");
    click(cx, "log-row-1");
    assert_eq!(side.read_with(cx, |v, _| v.state().selected.clone()), Some(hash.clone()), "the sidebar marks the opened commit");
    assert!(side.read_with(cx, |v, _| v.commit_info().is_none()), "the sidebar still loads no commit detail");
    let (kind, view) = active_tool(&root, cx);
    assert_eq!(kind, Some(TabKind::Tool(ToolTab::Log { repo: ORRERY.into() })));
    let tab = view.expect("tool view").downcast::<LogView>().expect("log tab");
    assert!(!tab.read_with(cx, |v, _| v.is_compact()));
    assert_eq!(tab.read_with(cx, |v, _| v.state().selected.clone()), Some(hash.clone()), "the tab selects the clicked commit");
    assert_eq!(tab.read_with(cx, |v, _| v.commit_info().map(|i| i.hash.clone())), Some(hash), "the tab shows its detail");
}

#[gpui::test]
fn a_push_request_goes_to_the_new_log_tab_not_to_the_sidebar(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, SideTab::Changes, cx);
    root.update_in(cx, |r, window, cx| {
        r.show_side_right(SideTab::Log, window, cx);
        r.open_log_push(ORRERY, window, cx);
    });
    cx.run_until_parked();
    let side = side_view(&root, SideTab::Log, cx).downcast::<LogView>().expect("sidebar log built in the same frame");
    let tab = active_tool(&root, cx).1.expect("tool view").downcast::<LogView>().expect("log tab");
    assert!(side.read_with(cx, |v, _| v.is_compact() && v.push_form().is_none()), "the sidebar never takes the push");
    assert!(tab.read_with(cx, |v, _| v.push_form().is_some()), "the new tab opens the push form");
    assert!(!cx.update(|_, cx| wants_push(ORRERY, cx)), "the request is used up");
}

#[gpui::test]
fn changes_rows_show_line_counts_only_with_data_and_staged_files_sit_under_their_own_header(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            r.show_page(Page::Workspace, window, cx);
            let ws = r.workspace().clone();
            ws.update(cx, |w, cx| w.open_tool(ToolTab::Changes { repo: ORRERY.into() }, window, cx));
        })
    });
    cx.run_until_parked();
    let tab = active_tool(&root, cx).1.expect("tool view").downcast::<ChangesView>().expect("changes tab");
    let (files, selected, added, removed) = tab.read_with(cx, |v, _| (v.state().files.clone(), v.state().selected.clone(), v.state().added, v.state().removed));
    assert_eq!(selected.as_deref(), Some(files[0].path.as_str()));
    assert!(added + removed > 0);
    let (row, counts, name, letter) = (bounds(cx, "chg-file-0"), bounds(cx, "chg-counts-0"), bounds(cx, "chg-name-0"), bounds(cx, "chg-actions-0"));
    assert!(counts.left() >= name.right() - gpui::px(0.5) && counts.right() <= letter.left(), "counts sit right of the name, before the actions: {counts:?}");
    assert!(counts.right() <= row.right());
    assert!(cx.debug_bounds("chg-counts-1").is_none(), "no numbers without data");
    let (head_u, head_s, staged_row) = (bounds(cx, "chg-sec-u"), bounds(cx, "chg-sec-s"), bounds(cx, "chg-file-s2"));
    assert!(head_u.bottom() <= row.top() && row.bottom() <= head_s.top() && head_s.bottom() <= staged_row.top(), "Changes header, its files, Staged header, staged file in that order");
    assert!(cx.debug_bounds("chg-counts-s2").is_some(), "the staged row carries its own numbers");
    for ix in 0..files.len() {
        let sel: &'static str = Box::leak(format!("chg-staged-{ix}").into_boxed_str());
        assert!(cx.debug_bounds(sel).is_none(), "the dot is gone, the section says it");
    }
}
