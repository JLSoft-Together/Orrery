use super::{Build, Scene, fixture_root, peers_root, root_with};
use gpui::{AnyView, App, AppContext, Window, point, px};
use orrery_win::app::commands::{PaletteKind, ToolCmd};
use orrery_win::app::root::{Page, Root};
use orrery_win::app::settings_win::{about_info, shortcut_items};
use orrery_win::features::changes::{ChangesDeps, ChangesView};
use orrery_win::features::settings::{SettingsPage, SettingsView};
use orrery_win::vm::git_sample::SampleGitSource;
use orrery_win::vm::machines::SessionRef;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::notes::MemoryNoteStore;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::watch::ManualWatcher;
use std::rc::Rc;
use std::sync::Arc;

const DIFF_FILE: &str = "apps/win/src/features/rail/rows.rs";

fn empty(window: &mut Window, cx: &mut App) -> AnyView {
    let vm = cx.new(|_| VmModel::empty());
    root_with(vm, window, cx).into()
}

fn page(p: Page, window: &mut Window, cx: &mut App) -> AnyView {
    let root = peers_root(window, cx);
    root.update(cx, |r, cx| r.show_page(p, window, cx));
    root.into()
}

fn monitor(window: &mut Window, cx: &mut App) -> AnyView {
    let root = fixture_root(window, cx);
    root.update(cx, |r, cx| r.show_page(Page::Orbit, window, cx));
    root.into()
}

fn orbit_grid(window: &mut Window, cx: &mut App) -> AnyView {
    page(Page::Orbit, window, cx)
}

fn orbit_board(window: &mut Window, cx: &mut App) -> AnyView {
    let root = peers_root(window, cx);
    root.update(cx, |r, cx| {
        r.show_page(Page::Orbit, window, cx);
        if let Some(o) = r.orbit().cloned() {
            o.update(cx, |o, cx| o.set_board_mode(true, cx));
        }
    });
    root.into()
}

fn board_menu(window: &mut Window, cx: &mut App) -> AnyView {
    let root = orbit_board_root(window, cx);
    root.update(cx, |r, cx| {
        if let Some(o) = r.orbit().cloned() {
            let sref = o.read(cx).data().sessions.first().map(|s| SessionRef::new(&s.machine, &s.id));
            if let Some(sref) = sref {
                o.update(cx, |o, cx| o.open_menu_mouse(sref, point(px(420.0), px(260.0)), cx));
            }
        }
    });
    root.into()
}

fn board_note(window: &mut Window, cx: &mut App) -> AnyView {
    orbit_board_root(window, cx).into()
}

fn note_open(view: &AnyView, _: &mut Window, cx: &mut App) {
    let Ok(root) = view.clone().downcast::<Root>() else { return };
    let Some(o) = root.read(cx).orbit().cloned() else { return };
    let id = o.read(cx).data().sessions.iter().find(|s| s.machine == "local").map(|s| s.id.clone());
    if let Some(id) = id {
        o.update(cx, |o, cx| o.start_note(SessionRef::new("local", &id), cx));
    }
}

fn diff_step(view: &AnyView, _: &mut Window, cx: &mut App) {
    if let Ok(v) = view.clone().downcast::<ChangesView>() {
        v.update(cx, |v, cx| v.step_block(1, cx));
    }
}

fn orbit_board_root(window: &mut Window, cx: &mut App) -> gpui::Entity<Root> {
    let root = peers_root(window, cx);
    root.update(cx, |r, cx| {
        r.show_page(Page::Orbit, window, cx);
        if let Some(o) = r.orbit().cloned() {
            o.update(cx, |o, cx| o.set_board_mode(true, cx));
        }
    });
    root
}

fn orbit_compact(window: &mut Window, cx: &mut App) -> AnyView {
    let root = peers_root(window, cx);
    root.update(cx, |r, cx| r.set_compact(true, window, cx));
    root.into()
}

fn workspace(window: &mut Window, cx: &mut App) -> AnyView {
    let root = fixture_root(window, cx);
    root.update(cx, |r, cx| {
        let ws = r.workspace().clone();
        ws.update(cx, |w, cx| {
            w.open_session("t-rail", window, cx);
            w.open_session_split("t-review", window, cx);
        });
    });
    root.into()
}

fn files(window: &mut Window, cx: &mut App) -> AnyView {
    let dir = std::env::temp_dir().join("orrery-scene-shots");
    let _ = std::fs::create_dir_all(&dir);
    let file = dir.join("sample.rs");
    let body: String = (1..=40).map(|i| format!("pub fn item_{i}(x: u32) -> u32 {{ x + {i} }}\n")).collect();
    let _ = std::fs::write(&file, body);
    let root = fixture_root(window, cx);
    root.update(cx, |r, cx| {
        let ws = r.workspace().clone();
        let path = file.to_string_lossy().into_owned();
        ws.update(cx, |w, cx| w.open_file_link(&path, Some(6), None, window, cx));
    });
    root.into()
}

fn palette(kind: PaletteKind, window: &mut Window, cx: &mut App) -> AnyView {
    let root = fixture_root(window, cx);
    root.update(cx, |r, cx| r.open_palette(kind, window, cx));
    root.into()
}

fn palette_commands(window: &mut Window, cx: &mut App) -> AnyView {
    palette(PaletteKind::Commands, window, cx)
}

fn palette_jump(window: &mut Window, cx: &mut App) -> AnyView {
    palette(PaletteKind::Jump, window, cx)
}

fn tool(t: ToolCmd, window: &mut Window, cx: &mut App) -> AnyView {
    let root = peers_root(window, cx);
    root.update(cx, |r, cx| r.run_tool(t, window, cx));
    root.into()
}

fn devices(window: &mut Window, cx: &mut App) -> AnyView {
    tool(ToolCmd::Devices, window, cx)
}

fn disk(window: &mut Window, cx: &mut App) -> AnyView {
    tool(ToolCmd::Disk, window, cx)
}

fn prompts(window: &mut Window, cx: &mut App) -> AnyView {
    tool(ToolCmd::Prompts, window, cx)
}

fn settings(p: SettingsPage, cx: &mut App) -> AnyView {
    cx.new(|cx| SettingsView::new(p, shortcut_items(), about_info(), cx)).into()
}

fn settings_general(_: &mut Window, cx: &mut App) -> AnyView {
    settings(SettingsPage::General, cx)
}

fn settings_remote(_: &mut Window, cx: &mut App) -> AnyView {
    settings(SettingsPage::Remote, cx)
}

fn rail(window: &mut Window, cx: &mut App) -> AnyView {
    let root = peers_root(window, cx);
    root.into()
}

fn rail_filter(window: &mut Window, cx: &mut App) -> AnyView {
    let root = peers_root(window, cx);
    root.update(cx, |r, cx| r.rail().clone().update(cx, |rv, cx| rv.set_query("rail", cx)));
    root.into()
}

fn rail_no_match(window: &mut Window, cx: &mut App) -> AnyView {
    let root = peers_root(window, cx);
    root.update(cx, |r, cx| r.rail().clone().update(cx, |rv, cx| rv.set_query("zzzz-none", cx)));
    root.into()
}

fn rail_project_menu(window: &mut Window, cx: &mut App) -> AnyView {
    use orrery_win::features::rail::rows::RowKind;
    let root = peers_root(window, cx);
    root.update(cx, |r, cx| {
        r.rail().clone().update(cx, |rv, cx| {
            let key = rv.rows().iter().find(|x| matches!(x.kind, RowKind::Project { .. })).map(|x| x.key.clone());
            if let Some(key) = key {
                rv.open_project_menu(&key, point(px(150.0), px(120.0)), cx);
            }
        });
    });
    root.into()
}

fn inbox(window: &mut Window, cx: &mut App) -> AnyView {
    page(Page::Inbox, window, cx)
}

fn inbox_reply(window: &mut Window, cx: &mut App) -> AnyView {
    let root = peers_root(window, cx);
    root.update(cx, |r, cx| {
        r.show_page(Page::Inbox, window, cx);
        if let Some(i) = r.inbox().cloned() {
            i.update(cx, |i, cx| {
                i.select_next_waiting(cx);
            });
        }
    });
    root.into()
}

fn changes(cx: &mut App) -> AnyView {
    let deps = ChangesDeps { git: Arc::new(SampleGitSource::default()), watcher: Arc::new(ManualWatcher::default()), input: Arc::new(DevPaneInput::default()), notes: Arc::new(MemoryNoteStore::default()), targets: Rc::new(|_| vec![]) };
    let view = cx.new(|cx| {
        let mut v = ChangesView::new("/r/orrery".into(), deps, cx);
        v.select(DIFF_FILE, false, cx);
        v
    });
    view.into()
}

fn git_diff(_: &mut Window, cx: &mut App) -> AnyView {
    changes(cx)
}

fn diff_inline(_: &mut Window, cx: &mut App) -> AnyView {
    changes(cx)
}

pub fn scenes() -> Vec<Scene> {
    let table: [(&'static str, Build); 24] = [
        ("shell-empty", empty),
        ("shell-monitor", monitor),
        ("shell-workspace", workspace),
        ("shell-files", files),
        ("dialog-palette", palette_commands),
        ("dialog-jump", palette_jump),
        ("settings-general", settings_general),
        ("settings-remote", settings_remote),
        ("devices", devices),
        ("disk", disk),
        ("prompts", prompts),
        ("git-diff", git_diff),
        ("rail", rail),
        ("inbox", inbox),
        ("orbit-grid", orbit_grid),
        ("orbit-board", orbit_board),
        ("win-rail-filter", rail_filter),
        ("win-rail-nomatch", rail_no_match),
        ("win-rail-project-menu", rail_project_menu),
        ("win-board-menu", board_menu),
        ("win-board-note", board_note),
        ("win-orbit-compact", orbit_compact),
        ("win-inbox-reply", inbox_reply),
        ("win-diff-inline", diff_inline),
    ];
    let mut v: Vec<Scene> = table.into_iter().map(|(id, build)| Scene::new(id, build)).collect();
    for s in &mut v {
        match s.id {
            "win-diff-inline" => s.after = Some(diff_step),
            "win-board-note" => s.after = Some(note_open),
            _ => {}
        }
    }
    v
}
