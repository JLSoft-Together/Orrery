use super::toasts::ToastPort;
use crate::vm::core_source::CoreSlot;
use std::sync::Arc;

pub struct CoreToasts {
    slot: Arc<CoreSlot>,
}

impl CoreToasts {
    pub fn new(slot: Arc<CoreSlot>) -> CoreToasts {
        CoreToasts { slot }
    }

    fn live(&self) -> Option<&Arc<host_core::facade::HostCore>> {
        self.slot.core().filter(|_| !self.slot.stopped())
    }
}

impl ToastPort for CoreToasts {
    fn dismiss(&self, id: &str) {
        if let Some(core) = self.live() {
            host_core::facade::toast_dismiss(core, id);
        }
    }

    fn hold(&self, id: &str, on: bool) {
        if let Some(core) = self.live() {
            host_core::facade::toast_hold(core, id, on);
        }
    }

    fn act(&self, id: &str, action: &str) {
        if let Some(core) = self.live() {
            host_core::facade::toast_act(core, id, action);
        }
    }
}
