use super::orca_parity_support;
use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Entity, TestAppContext, VisualTestContext};
use orca_parity_support::{Sheet, Want, find, gap, h, w};
use orrery_win::app::app_rail::STOPS;
use orrery_win::app::commands::{Command, PaletteKind};
use orrery_win::app::root::{Page, Root};
use orrery_win::features::rail::rows::RowKind;
use orrery_win::ui::theme::ThemeId;
use rail_orca4_support::{key_of, rail_of, stage};

fn open(root: &Entity<Root>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            r.show_page(Page::Workspace, window, cx);
            let ws = r.workspace().clone();
            ws.update(cx, |w, cx| {
                w.open_session("t-rail", window, cx);
                w.open_session("t-log", window, cx);
                w.open_session_split("t-review", window, cx);
            });
        })
    });
    cx.run_until_parked();
}

fn tree_row(root: &Entity<Root>, cx: &mut VisualTestContext, pick: fn(&RowKind) -> bool) -> Option<f32> {
    let rail = rail_of(root, cx);
    let key = key_of(&rail, cx, pick);
    h(cx, &format!("rail.row.{key}"))
}

fn frame(theme: ThemeId, cx: &mut TestAppContext) {
    let (root, cx) = stage(theme, Mode::Off, cx);
    let mut s = Sheet::default();
    let win = cx.update(|w, _| w.viewport_size());
    s.check("titlebar.h", h(cx, "titlebar"), Want::Eq(36.0), "main.css:2629-2647");
    for id in ["titlebar.minimize", "titlebar.maximize", "titlebar.close"] {
        s.check(id, w(cx, id), Want::Eq(46.0), "main.css:2692-2726");
        s.check(id, h(cx, id), Want::Eq(36.0), "main.css:2692-2726");
    }
    s.check("app-rail.w", w(cx, "app-rail"), Want::Eq(40.0), "app-rail-layout.ts:8");
    s.check("app-rail.button", w(cx, STOPS[0].id), Want::Eq(28.0), "AppRail.tsx:350-419");
    s.check("app-rail.button.h", h(cx, STOPS[0].id), Want::Eq(28.0), "AppRail.tsx:350-419");
    s.check("status-bar.h", h(cx, "status-bar"), Want::Eq(24.0), "StatusBarSurface.tsx:92");
    s.check("status-bar.pad", gap(find(cx, "status-bar"), find(cx, "status-bar.usage"), |b, u| u.left() - b.left()), Want::Eq(14.0), "StatusBarSurface.tsx:92");
    s.check("shell-card.right", find(cx, "shell-card").map(|c| f32::from(win.width - c.right())), Want::Eq(6.0), "main.css:1843-1960");
    s.check("rail.w", w(cx, "rail"), Want::Eq(280.0), "orca-profiles/constants.ts:128");
    s.check("rail.nav", h(cx, "rail-search"), Want::Eq(32.0), "SidebarNav.tsx:129-300");
    s.check("rail.group", h(cx, "rail-tree.group"), Want::Eq(32.0), "SidebarSectionHeader.tsx:66-113");
    s.check("rail.machine", tree_row(&root, cx, |k| matches!(k, RowKind::Machine { .. })), Want::Eq(32.0), "HostSectionHeader.tsx:108-166");
    s.check("rail.project", tree_row(&root, cx, |k| matches!(k, RowKind::Project { .. })), Want::Eq(28.0), "rows/SectionHeader.tsx:243-349");
    s.check("rail.agent", tree_row(&root, cx, |k| matches!(k, RowKind::Agent { .. })), Want::Eq(24.0), "worktree-card-compact-agent-row.tsx:324-332");
    root.update_in(cx, |r, window, cx| r.run(Command::SideRight, window, cx));
    cx.run_until_parked();
    s.check("side-right.w", w(cx, "side-right"), Want::Eq(350.0), "right-sidebar-width.ts:4-9");
    s.check("side-right.title", h(cx, "side-right.title"), Want::Eq(36.0), "right-sidebar-top-activity-bar.tsx:95 h-(--app-header-height)");
    s.check("side-right.top", find(cx, "side-right").map(|b| f32::from(b.top())), Want::Eq(0.0), "AppWorkspaceShell.tsx:196 titlebar left of the sidebar");
    s.check("side-right.head", h(cx, "side-right.head"), Want::Eq(40.0), "right-sidebar-titlebar-drag-regions.ts:12 h-10");
    s.check("side-right.tab", h(cx, "side-right.tab.changes"), Want::Eq(28.0), "activity-bar-buttons.tsx:240 h-7");
    s.check("side-right.card-gap", gap(find(cx, "shell-card"), find(cx, "side-right"), |c, b| b.left() - c.right()), Want::Eq(0.0), "main.css:2063 margin-right -inset");
    s.check("side-right.edge", find(cx, "side-right").map(|b| f32::from(win.width - b.right())), Want::Eq(0.0), "main.css:2063");
    s.finish(theme.as_str());
}

#[gpui::test]
#[cfg_attr(not(windows), ignore = "own titlebar and caption buttons exist only on Windows")]
fn frame_rail_tree_and_status_bar_match_orca_dark(cx: &mut TestAppContext) {
    frame(ThemeId::NeutralDark, cx);
}

#[gpui::test]
#[cfg_attr(not(windows), ignore = "own titlebar and caption buttons exist only on Windows")]
fn frame_rail_tree_and_status_bar_match_orca_light(cx: &mut TestAppContext) {
    frame(ThemeId::NeutralLight, cx);
}

#[gpui::test]
fn shell_rail_tree_and_status_bar_match_orca_on_every_os(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let mut s = Sheet::default();
    let win = cx.update(|w, _| w.viewport_size());
    s.check("app-rail.w", w(cx, "app-rail"), Want::Eq(40.0), "app-rail-layout.ts:8");
    s.check("app-rail.button", w(cx, STOPS[0].id), Want::Eq(28.0), "AppRail.tsx:350-419");
    s.check("status-bar.h", h(cx, "status-bar"), Want::Eq(24.0), "StatusBarSurface.tsx:92");
    s.check("status-bar.pad", gap(find(cx, "status-bar"), find(cx, "status-bar.usage"), |b, u| u.left() - b.left()), Want::Eq(14.0), "StatusBarSurface.tsx:92");
    s.check("shell-card.right", find(cx, "shell-card").map(|c| f32::from(win.width - c.right())), Want::Eq(6.0), "main.css:1843-1960");
    s.check("rail.w", w(cx, "rail"), Want::Eq(280.0), "orca-profiles/constants.ts:128");
    s.check("rail.nav", h(cx, "rail-search"), Want::Eq(32.0), "SidebarNav.tsx:129-300");
    s.check("rail.group", h(cx, "rail-tree.group"), Want::Eq(32.0), "SidebarSectionHeader.tsx:66-113");
    s.check("rail.machine", tree_row(&root, cx, |k| matches!(k, RowKind::Machine { .. })), Want::Eq(32.0), "HostSectionHeader.tsx:108-166");
    s.check("rail.project", tree_row(&root, cx, |k| matches!(k, RowKind::Project { .. })), Want::Eq(28.0), "rows/SectionHeader.tsx:243-349");
    s.check("rail.agent", tree_row(&root, cx, |k| matches!(k, RowKind::Agent { .. })), Want::Eq(24.0), "worktree-card-compact-agent-row.tsx:324-332");
    root.update_in(cx, |r, window, cx| r.run(Command::SideRight, window, cx));
    cx.run_until_parked();
    s.check("side-right.w", w(cx, "side-right"), Want::Eq(350.0), "right-sidebar-width.ts:4-9");
    s.check("side-right.tab", h(cx, "side-right.tab.changes"), Want::Eq(28.0), "activity-bar-buttons.tsx:240 h-7");
    s.check("side-right.edge", find(cx, "side-right").map(|b| f32::from(win.width - b.right())), Want::Eq(0.0), "main.css:2063");
    s.finish("shell-any-os");
}

#[gpui::test]
fn workspace_tabs_header_and_chat_match_orca(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    open(&root, cx);
    let mut s = Sheet::default();
    s.check("ws.strip.h", h(cx, "ws.strip.0"), Want::Eq(36.0), "TabGroupPanel.tsx:259");
    s.check("ws.tab.h", h(cx, "ws.tab.0.0"), Want::Eq(26.0), "tab-width-rules.ts:2-13");
    s.check("ws.tab.w", w(cx, "ws.tab.0.0"), Want::Within(88.0, 220.0), "tab-width-rules.ts:2-13");
    s.check("ws.tab.pad", gap(find(cx, "ws.strip.0"), find(cx, "ws.tab.0.0"), |a, t| t.left() - a.left()), Want::Eq(6.0), "TabGroupPanel.tsx:259");
    s.check("ws.tab.gap", gap(find(cx, "ws.tab.0.0"), find(cx, "ws.tab.0.1"), |a, b| b.left() - a.right()), Want::Eq(6.0), "TabGroupPanel.tsx:259");
    s.check("ws.tab.close", w(cx, "ws.tab.0.1.close"), Want::Eq(16.0), "EditorFileTabCloseButton.tsx:20");
    s.check("ws.add", w(cx, "ws.add.0"), Want::Eq(26.0), "tab-bar-surface.tsx:223");
    s.check("ws.head.h", h(cx, "ws.head.0"), Want::Eq(24.0), "terminal.css:312-470");
    s.check("ws.seam.w", w(cx, "ws.seam.0"), Want::Eq(1.0), "main.css:290-345");
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            let ws = r.workspace().clone();
            ws.update(cx, |w, cx| w.toggle_view(window, cx));
        })
    });
    cx.run_until_parked();
    s.check("chat.column", w(cx, "chat-column"), Want::AtMost(736.0), "main.css:359, 564");
    let col = w(cx, "chat-column").unwrap_or(0.0);
    s.check("chat.user", w(cx, "chat-user"), Want::AtMost(col * 0.8), "NativeChatUserBubble.tsx:13");
    s.finish("workspace");
}

#[gpui::test]
#[cfg_attr(not(windows), ignore = "own titlebar and caption buttons exist only on Windows")]
fn a_single_group_puts_its_tabs_in_the_titlebar(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralLight, Mode::Off, cx);
    cx.update(|window, cx| {
        root.update(cx, |r, cx| {
            let ws = r.workspace().clone();
            ws.update(cx, |w, cx| w.open_session("t-rail", window, cx));
        })
    });
    cx.run_until_parked();
    let mut s = Sheet::default();
    s.check(
        "ws.strip.in-titlebar",
        gap(find(cx, "titlebar"), find(cx, "ws.strip.0"), |t, b| b.top() - t.top()),
        Want::Eq(0.0),
        "TerminalTitlebarTabs.tsx:71-75, main.css:2629-2640",
    );
    s.finish("single group");
}

#[gpui::test]
fn palette_toast_and_settings_page_match_orca(cx: &mut TestAppContext) {
    let (root, cx) = stage(ThemeId::NeutralLight, Mode::Off, cx);
    let win = cx.update(|w, _| w.viewport_size());
    let mut s = Sheet::default();
    root.update_in(cx, |r, window, cx| r.open_palette(PaletteKind::Commands, window, cx));
    cx.run_until_parked();
    s.check("palette.w", w(cx, "pal-frame"), Want::Eq(660.0), "ui/command.tsx:114-117");
    s.check("palette.top", find(cx, "pal-frame").map(|b| f32::from(b.top())), Want::Eq(f32::from(win.height) * 0.2), "ui/command.tsx:114-117");
    s.check("palette.field", h(cx, "pal-field"), Want::Eq(48.0), "ui/command.tsx:138");
    s.check("palette.row", h(cx, "pal-row"), Want::Eq(44.0), "ui/command.tsx:138");
    s.check("palette.list", h(cx, "pal-list"), Want::AtMost(600.0), "worktree-jump-palette-surface.tsx:238");
    s.check(
        "palette.foot",
        gap(find(cx, "pal-list"), find(cx, "pal-frame"), |l, f| f.bottom() - l.bottom()),
        Want::Eq(37.0),
        "worktree-jump-palette-surface.tsx:300 (chân py10 + chữ 10/15 + viền 1, cộng viền đáy khung 1)",
    );
    root.update_in(cx, |r, window, cx| r.open_palette(PaletteKind::Commands, window, cx));
    root.update_in(cx, |r, window, cx| r.open_palette(PaletteKind::Jump, window, cx));
    cx.run_until_parked();
    s.check(
        "palette.jump.foot",
        gap(find(cx, "pal-list"), find(cx, "pal-frame"), |l, f| f.bottom() - l.bottom()),
        Want::Eq(37.0),
        "worktree-jump-palette-surface.tsx:300 (chân py10 + chữ 10/15 + viền 1, cộng viền đáy khung 1)",
    );
    root.update_in(cx, |r, window, cx| r.open_palette(PaletteKind::Jump, window, cx));
    root.update(cx, |r, cx| r.note_toast("Đã lưu bố cục".to_owned(), cx));
    cx.run_until_parked();
    let toast = find(cx, "app-toast.0");
    s.check("toast.w", toast.map(|b| f32::from(b.size.width)), Want::Eq(416.0), "sonner.tsx:62");
    s.check("toast.right", toast.map(|b| f32::from(win.width - b.right())), Want::Eq(16.0), "sonner.tsx:54");
    s.check("toast.bottom", toast.map(|b| f32::from(win.height - b.bottom())), Want::Eq(40.0), "notification-card-stack-height.ts:2");
    root.update_in(cx, |r, w, cx| r.run(Command::Settings, w, cx));
    cx.run_until_parked();
    s.check("settings.nav", w(cx, "set-nav-head"), Want::Eq(256.0), "SettingsSidebar.tsx (w-64)");
    s.check("settings.nav-head", h(cx, "set-nav-head"), Want::Eq(48.0), "SettingsSidebar.tsx:226");
    s.check("settings.back", h(cx, "set-back"), Want::Eq(32.0), "SettingsSidebar.tsx:226");
    s.check("settings.nav-row", h(cx, "set-nav-active"), Want::AtLeast(32.0), "SettingsSidebar.tsx:203-206");
    s.check("settings.crumb", h(cx, "set-crumb"), Want::Eq(48.0), "SettingsHeader.tsx:45-95");
    s.check("settings.column", w(cx, "set-column"), Want::AtMost(720.0), "main.css:4297-4381");
    s.check("settings.row", h(cx, "set-cell"), Want::AtLeast(44.0), "main.css:4297-4381");
    s.finish("overlays");
}
