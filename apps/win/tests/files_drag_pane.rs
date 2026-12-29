#![cfg(windows)]

use super::rail_orca4_support;

use core_vm::motion::Mode;
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px};
use orrery_win::app::root::{Page, Root};
use orrery_win::features::workspace::layout::LocalLaunch;
use orrery_win::term::{PaneHost, PaneHosts, PaneOpen, RemotePty, TermFeed};
use orrery_win::ui::theme::ThemeId;
use orrery_win::vm::launch::LaunchAgent;
use parking_lot::Mutex;
use rail_orca4_support::{bounds, stage};
use std::sync::Arc;

#[derive(Clone, Default)]
struct Host(Arc<Mutex<Vec<u8>>>);

impl RemotePty for Host {
    fn input(&self, data: &[u8]) -> bool {
        self.0.lock().extend_from_slice(data);
        true
    }
    fn resize(&self, _: u16, _: u16) {}
    fn close(&self) {}
}

impl PaneHost for Host {
    fn owner(&self, _: &[u32]) -> Option<String> {
        None
    }
    fn open(&self, _: &PaneOpen, _: u16, _: u16, _: TermFeed) -> Result<Box<dyn RemotePty>, String> {
        Ok(Box::new(self.clone()))
    }
}

fn open(agent: LaunchAgent, cx: &mut TestAppContext) -> (Host, Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = stage(ThemeId::NeutralDark, Mode::Off, cx);
    let host = Host::default();
    let hosts: Arc<dyn PaneHost> = Arc::new(host.clone());
    cx.update(|window, cx| {
        cx.set_global(PaneHosts(hosts));
        root.update(cx, |r, cx| {
            r.show_page(Page::Workspace, window, cx);
            let ws = r.workspace().clone();
            ws.update(cx, |w, cx| w.launch_local(LocalLaunch { agent, ..LocalLaunch::shell_in(Some("C:/work/app".into())) }, window, cx));
        })
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-alt-b");
    cx.run_until_parked();
    let tab = bounds(cx, "side-right.tab.files").center();
    cx.simulate_click(tab, Modifiers::none());
    cx.run_until_parked();
    host.0.lock().clear();
    (host, root, cx)
}

fn drag(row: &str, cx: &mut VisualTestContext) {
    let (from, to) = (bounds(cx, row).center(), bounds(cx, "ws.body.0").center());
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(point(from.x - px(10.0), from.y), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

fn sent(host: &Host) -> String {
    String::from_utf8(std::mem::take(&mut *host.0.lock())).expect("utf8")
}

#[gpui::test]
fn a_file_dragged_from_the_tree_is_mentioned_in_the_agent_pane(cx: &mut TestAppContext) {
    let (host, _root, cx) = open(LaunchAgent::Claude, cx);
    drag("ft-row-4", cx);
    assert_eq!(sent(&host), "@Cargo.toml ");
    drag("ft-row-0", cx);
    assert_eq!(sent(&host), "@apps/ ");
}

#[gpui::test]
fn a_file_dragged_onto_a_plain_shell_types_its_path(cx: &mut TestAppContext) {
    let (host, _root, cx) = open(LaunchAgent::Shell, cx);
    drag("ft-row-4", cx);
    let got = sent(&host);
    assert!(!got.starts_with('@') && got.ends_with("Cargo.toml ") && got.contains("work"), "{got}");
}
