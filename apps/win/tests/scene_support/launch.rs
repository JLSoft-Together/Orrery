use super::{Build, Scene, peers_root};
use orrery_win::app::root::Root;
use core_vm::workspace::store::LastProject;
use gpui::{AnyView, App, Window};
use orrery_win::vm::layouts::{SavedGroup, SavedLayout, SavedTab};
use orrery_win::vm::prefs_store;
use std::collections::BTreeSet;

fn switcher(window: &mut Window, cx: &mut App) -> AnyView {
    let root = peers_root(window, cx);
    root.update(cx, |r, cx| r.open_project_switcher(false, window, cx));
    root.into()
}

fn layouts(window: &mut Window, cx: &mut App) -> AnyView {
    let mk = |name: &str, tabs: usize| SavedLayout { name: name.into(), groups: vec![SavedGroup { tabs: (0..tabs).map(|_| SavedTab::Shell { cwd: None, name: None }).collect(), active: 0, ..Default::default() }], focused: 0 };
    prefs_store::update(cx, |p| {
        p.layouts = vec![mk("Review", 2), mk("Release", 3), mk("Debug", 1)];
        p.start_layout = Some("Review".into());
    });
    let root = peers_root(window, cx);
    root.update(cx, |r, cx| r.open_layouts_dialog(window, cx));
    root.into()
}

fn restore(window: &mut Window, cx: &mut App) -> AnyView {
    let projects = vec![
        LastProject { key: "orrery".into(), cwd: Some("/w/orrery".into()), sessions: 3 },
        LastProject { key: "launcher".into(), cwd: Some("/w/launcher".into()), sessions: 2 },
        LastProject { key: "old".into(), cwd: Some("/w/gone".into()), sessions: 1 },
    ];
    let gone = BTreeSet::from(["/w/gone".to_owned()]);
    let root = peers_root(window, cx);
    root.update(cx, |r, cx| {
        r.open_restore_picker(projects, true, &gone, |_, _, _, _| {}, window, cx);
    });
    root.into()
}

fn close_confirm(window: &mut Window, cx: &mut App) -> AnyView {
    let root = peers_root(window, cx);
    root.update(cx, |r, cx| {
        let ws = r.workspace().clone();
        ws.update(cx, |w, cx| {
            w.open_session("t-rail", window, cx);
            w.open_session_split("t-review", window, cx);
        });
    });
    root.into()
}

fn agent_choice(window: &mut Window, cx: &mut App) -> AnyView {
    let root = peers_root(window, cx);
    root.update(cx, |r, cx| {
        let ws = r.workspace().clone();
        ws.update(cx, |w, cx| {
            w.open_session("t-rail", window, cx);
            w.open_session_split("t-review", window, cx);
            w.new_shell(window, cx);
        });
    });
    root.into()
}

fn ask_close(view: &AnyView, window: &mut Window, cx: &mut App) {
    if let Ok(root) = view.clone().downcast::<Root>() {
        root.update(cx, |r, cx| r.request_close_many(&["t-rail".to_owned(), "t-review".to_owned()], window, cx));
    }
}

fn ask_agent(view: &AnyView, window: &mut Window, cx: &mut App) {
    if let Ok(root) = view.clone().downcast::<Root>() {
        root.update(cx, |r, cx| r.choose_agent("Chạy lại test rồi tóm tắt kết quả".into(), window, cx));
    }
}

pub fn scenes() -> Vec<Scene> {
    let table: [(&'static str, Build); 5] = [
        ("win-launch-switcher", switcher),
        ("win-launch-layouts", layouts),
        ("win-launch-restore", restore),
        ("win-launch-close-confirm", close_confirm),
        ("win-launch-agent-choice", agent_choice),
    ];
    table
        .into_iter()
        .map(|(id, build)| match id {
            "win-launch-close-confirm" => Scene::new(id, build).then(ask_close),
            "win-launch-agent-choice" => Scene::new(id, build).then(ask_agent),
            _ => Scene::new(id, build),
        })
        .collect()
}
