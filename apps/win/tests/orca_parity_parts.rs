use super::orca_parity_support;

use gpui::{Entity, IntoElement, TestAppContext, VisualTestContext, div, point, prelude::*, px, size};
use orca_parity_support::{Sheet, Want, find, gap, h, stage, w};
use orrery_win::boot::args::StartOpts;
use orrery_win::features::changes::{ChangesDeps, ChangesView};
use orrery_win::features::files::FilesView;
use orrery_win::features::gitlog::{LogDeps, LogView};
use orrery_win::features::quickopen::QuickOpenView;
use orrery_win::ui::icons::Icon;
use orrery_win::ui::kit::{self, ButtonKind, ButtonSize, DialogSize, Menu, MenuEntry};
use orrery_win::ui::theme::{Theme, ThemeId};
use orrery_win::ui::tokens::parts::CodeView;
use orrery_win::vm::files::SampleFileSource;
use orrery_win::vm::find_sample::SampleFindSource;
use orrery_win::vm::git_log_sample::SampleGitLogSource;
use orrery_win::vm::git_sample::SampleGitSource;
use orrery_win::vm::notes::MemoryNoteStore;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::prefs::Prefs;
use orrery_win::vm::prefs_store::PrefsStore;
use orrery_win::vm::watch::ManualWatcher;
use orrery_win::window::main_win::install_globals;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

fn globals(cx: &mut TestAppContext, theme: ThemeId) {
    cx.update(|cx| {
        install_globals(&StartOpts { prefs: false, ..Default::default() }, false, cx);
        cx.set_global(PrefsStore::memory(Prefs::default()));
        cx.set_global(Theme::load(theme));
    });
}

fn paint<V: Render>(view: &Entity<V>, cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.run_until_parked();
        let v = view.clone();
        cx.draw(point(px(0.0), px(0.0)), size(px(1100.0), px(760.0)), move |_, _| v.into_any_element());
    }
}

fn kit_parts(theme: ThemeId, cx: &mut TestAppContext) {
    let vcx = stage(theme, cx, |_, cx| {
        let buttons = ButtonSize::ALL
            .map(|s| div().debug_selector(move || format!("btn-{s:?}")).child(kit::button_sized(("b", s as usize), Some(Icon::Plus), "Thêm", ButtonKind::Secondary, s, true, cx)));
        let icons = ButtonSize::ALL.map(|s| div().debug_selector(move || format!("ico-{s:?}")).child(kit::icon_button_sized(("i", s as usize), Icon::Close, s, cx)));
        let dialogs = [DialogSize::Sm, DialogSize::Md, DialogSize::Lg, DialogSize::Xl]
            .map(|s| div().child(kit::dialog_sized(s, Icon::Folder, "Đổi tên", div().child("x"), div().child("y"), cx).debug_selector(move || format!("dlg-{s:?}"))));
        let foot = div().debug_selector(|| "dlg-foot".into()).flex().gap(px(8.0)).child(kit::button("no", None, "Hủy", ButtonKind::Secondary, true, cx)).child(kit::button(
            "yes",
            None,
            "Lưu",
            ButtonKind::Primary,
            true,
            cx,
        ));
        let free = kit::dialog_sized(DialogSize::Sm, Icon::Folder, "Stash", div().child("x"), foot, cx).debug_selector(|| "dlg-free".into());
        let g = [Some(1), Some(1)];
        let diff = kit::diff_code_line("dl", kit::CodeLine::plain(&g, "let x = 1;", kit::LineTone::Added), kit::LineExt::default(), cx).debug_selector(|| "diff-line".into());
        div().flex().flex_col().items_start().child(div().child(free)).child(div().w(px(600.0)).child(diff)).child(div().flex().items_start().children(buttons).children(icons)).children(dialogs).into_any_element()
    });
    let mut s = Sheet::default();
    for (id, ico, want) in [("btn-Lg", "ico-Lg", 36.0), ("btn-Md", "ico-Md", 32.0), ("btn-Sm", "ico-Sm", 28.0), ("btn-Xs", "ico-Xs", 24.0)] {
        let label: &'static str = Box::leak(format!("button.{want}").into_boxed_str());
        let icon: &'static str = Box::leak(format!("icon-button.{want}").into_boxed_str());
        s.check(label, h(vcx, id), Want::Eq(want), "ui/button.tsx:26-206");
        s.check(icon, w(vcx, ico), Want::Eq(want), "ui/button.tsx:26-206");
    }
    s.check("diff.line", h(vcx, "diff-line"), Want::Eq(19.0), "DiffViewer.tsx (Monaco DiffEditor, cùng typography editor)");
    for (id, want) in [("dlg-Sm", 420.0), ("dlg-Md", 480.0), ("dlg-Lg", 520.0), ("dlg-Xl", 680.0)] {
        let label: &'static str = Box::leak(format!("dialog.{want}").into_boxed_str());
        s.check(label, w(vcx, id), Want::Eq(want), "ui/dialog.tsx:69, 115");
    }
    s.check(
        "dialog.foot-right",
        gap(find(vcx, "dlg-free"), find(vcx, "dlg-foot"), |d, f| d.right() - f.right()),
        Want::Eq(21.0),
        "ui/dialog.tsx:351 (sm:justify-end, p-5 + viền 1)",
    );
    s.finish(theme.as_str());
}

#[gpui::test]
fn kit_buttons_and_dialogs_match_orca_dark(cx: &mut TestAppContext) {
    kit_parts(ThemeId::NeutralDark, cx);
}

#[gpui::test]
fn kit_buttons_and_dialogs_match_orca_light(cx: &mut TestAppContext) {
    kit_parts(ThemeId::NeutralLight, cx);
}

#[gpui::test]
fn menus_match_orca(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_global(Theme::load(ThemeId::NeutralDark)));
    let (_, vcx) = cx.add_window_view(|_, cx| Menu::new("m", vec![MenuEntry::item("a", "Sao chép đường dẫn").with_keys("Ctrl+C"), MenuEntry::item("b", "Đổi tên")], cx));
    vcx.run_until_parked();
    let mut s = Sheet::default();
    s.check("menu.min-w", w(vcx, "kit.menu.m.level0"), Want::AtLeast(176.0), "ui/menu-item.ts:21-121");
    s.check("menu.row", h(vcx, "kit.menu.m.a"), Want::Eq(26.0), "ui/menu-item.ts:21-121");
    s.check("menu.pad", gap(find(vcx, "kit.menu.m.level0"), find(vcx, "kit.menu.m.a"), |m, r| r.top() - m.top()), Want::Eq(7.0), "ui/menu-item.ts:21-121 (p6 + viền 1)");
    s.finish("menu");
}

#[gpui::test]
fn files_quick_open_changes_and_log_match_orca(cx: &mut TestAppContext) {
    let mut s = Sheet::default();
    globals(cx, ThemeId::NeutralDark);
    let (files, vcx) = cx.add_window_view(|_, cx| FilesView::new("/r".into(), Arc::new(SampleFileSource), cx));
    paint(&files, vcx);
    s.check("files.row", h(vcx, "ft-row-0"), Want::Eq(26.0), "FileExplorerRow.tsx:149-230");
    s.check("files.row-step", gap(find(vcx, "ft-row-0"), find(vcx, "ft-row-1"), |a, b| b.top() - a.top()), Want::Eq(26.0), "FileExplorerRow.tsx:149-230");
    s.check("files.toolbar", h(vcx, "files-toolbar"), Want::Eq(28.0), "FileExplorerToolbar.tsx:91");
    s.check("files.head", h(vcx, "files-head"), Want::AtLeast(32.0), "main.css:2898-2943");
    globals(cx, ThemeId::NeutralLight);
    let (quick, vcx) = cx.add_window_view(|_, cx| QuickOpenView::new(Some("/r".into()), Arc::new(SampleFindSource::default()), Vec::new(), cx));
    paint(&quick, vcx);
    s.check("quick-open.w", w(vcx, "quick-open"), Want::Eq(660.0), "ui/command.tsx:114-117");
    s.check("quick-open.field", h(vcx, "quick-field"), Want::Eq(36.0), "QuickOpen.tsx:267 (!h-9)");
    s.check("quick-open.row", h(vcx, "qo-row-0"), Want::Eq(28.0), "QuickOpen.tsx:329 (px-3 py-1, 14/20)");
    globals(cx, ThemeId::NeutralDark);
    let deps = ChangesDeps {
        git: Arc::new(SampleGitSource::default()),
        watcher: Arc::new(ManualWatcher::default()),
        input: Arc::new(DevPaneInput::default()),
        notes: Arc::new(MemoryNoteStore::default()),
        targets: Rc::new(|_| vec![]),
    };
    let (changes, vcx) = cx.add_window_view(|_, cx| ChangesView::new("/r/orrery".into(), deps, cx));
    paint(&changes, vcx);
    s.check("changes.row", h(vcx, "chg-file-0"), Want::Eq(24.0), "uncommitted-entry-row.tsx:126-215");
    let deps = LogDeps { src: Arc::new(SampleGitLogSource::with_total(40)), watcher: Arc::new(ManualWatcher::default()) };
    let (log, vcx) = cx.add_window_view(move |_, cx| LogView::new("/r/app".into(), deps, cx));
    vcx.run_until_parked();
    vcx.executor().advance_clock(Duration::from_millis(400));
    paint(&log, vcx);
    s.check("gitlog.row", h(vcx, "log-row-0"), Want::Eq(24.0), "git-history-graph-svg.tsx:9-14");
    s.px("code-view.line", CodeView::ROW, Want::Eq(19.0), "Monaco 14px, lineHeight 0 = round(14 * 1.35)");

    s.finish("files");
}

#[test]
fn every_status_has_an_icon_and_words() {
    use orrery_win::vm::status::Status;
    let read = |l: &str| std::fs::read_to_string(format!("{}/i18n/{l}.json", env!("CARGO_MANIFEST_DIR"))).expect("i18n");
    let langs: Vec<(&str, serde_json::Value)> = ["en", "vi"].into_iter().map(|l| (l, serde_json::from_str(&read(l)).expect("json"))).collect();
    for s in [Status::Waiting, Status::Error, Status::Working, Status::Idle, Status::Done, Status::Stale, Status::Unknown] {
        assert!(!s.icon().name().is_empty(), "{s:?} icon");
        for (l, json) in &langs {
            let words = json.get(s.key()).and_then(|v| v.as_str()).unwrap_or_default();
            assert!(!words.trim().is_empty(), "{s:?} has no words in {l}");
        }
    }
}
