#![allow(dead_code)]

mod fix12c;
mod g5;
mod launch;
mod orca;
mod pages;
mod side;
mod tools;

use gpui::{AnyView, App, AppContext, Window};
use orrery_win::app::root::Root;
use orrery_win::vm::fixture::FixtureSource;
use orrery_win::vm::model::VmModel;
use orrery_win::vm::pane_input::DevPaneInput;
use orrery_win::vm::services::Services;
use std::sync::Arc;

pub type Build = fn(&mut Window, &mut App) -> AnyView;
pub type After = fn(&AnyView, &mut Window, &mut App);

pub struct Scene {
    pub id: &'static str,
    pub build: Build,
    pub after: Option<After>,
}

impl Scene {
    pub fn new(id: &'static str, build: Build) -> Scene {
        Scene { id, build, after: None }
    }

    pub fn then(mut self, after: After) -> Scene {
        self.after = Some(after);
        self
    }
}

pub fn services() -> Services {
    Services::with_input(Arc::new(DevPaneInput::default()))
}

pub fn fixture_vm(cx: &mut App) -> gpui::Entity<VmModel> {
    cx.new(|cx| {
        let mut m = VmModel::start(Box::new(FixtureSource::new()), false, cx);
        m.set_commands(Arc::new(orrery_win::vm::commands::RecordingCommands::default()));
        m
    })
}

pub fn peers_vm(cx: &mut App) -> gpui::Entity<VmModel> {
    let vm = fixture_vm(cx);
    vm.update(cx, |m, cx| m.set_machines(orrery_win::vm::fixture_peers::peers(jiff::Timestamp::now()), orrery_win::vm::fixture_peers::local_questions(), cx));
    vm
}

pub fn root_with(vm: gpui::Entity<VmModel>, window: &mut Window, cx: &mut App) -> gpui::Entity<Root> {
    cx.new(|cx| Root::new(vm, services(), window, cx))
}

pub fn fixture_root(window: &mut Window, cx: &mut App) -> gpui::Entity<Root> {
    let vm = fixture_vm(cx);
    root_with(vm, window, cx)
}

pub fn peers_root(window: &mut Window, cx: &mut App) -> gpui::Entity<Root> {
    let vm = peers_vm(cx);
    root_with(vm, window, cx)
}

pub fn all() -> Vec<Scene> {
    let mut v = pages::scenes();
    v.extend(launch::scenes());
    v.extend(tools::scenes());
    v.extend(orca::scenes());
    v.extend(side::scenes());
    v.extend(fix12c::scenes());
    v.extend(g5::scenes());
    v
}
