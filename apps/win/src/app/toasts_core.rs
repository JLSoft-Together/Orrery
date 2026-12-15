use super::toasts::ToastPort;
use crate::vm::core_source::CoreSlot;
use core_vm::toasts::DismissReason;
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
            core.services().toasts.dismiss(core, id, DismissReason::Close);
        }
    }

    fn hold(&self, id: &str, on: bool) {
        if let Some(core) = self.live() {
            core.services().toasts.hold(core, id, on);
        }
    }

    fn act(&self, id: &str, action: &str) {
        if let Some(core) = self.live() {
            core.services().toasts.act(core, id, action);
        }
    }
}
