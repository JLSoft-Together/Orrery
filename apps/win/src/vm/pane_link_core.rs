use super::core_source::CoreSlot;
use core_vm::workspace::{UiLayout, WsPane};
use host_core::facade;
use std::sync::Arc;
use std::time::Duration;

const READY_WAIT: Duration = Duration::from_secs(8);

pub trait PaneLink: Send + Sync {
    fn sync(&self, ui: &UiLayout) -> Option<Vec<WsPane>>;
    fn new_key(&self) -> String;
}

pub struct CorePaneLink(pub Arc<CoreSlot>);

impl PaneLink for CorePaneLink {
    fn sync(&self, ui: &UiLayout) -> Option<Vec<WsPane>> {
        self.0.wait_ready(READY_WAIT).map(|core| facade::ws_sync(core, ui))
    }

    fn new_key(&self) -> String {
        host_core::config::uuid()
    }
}
