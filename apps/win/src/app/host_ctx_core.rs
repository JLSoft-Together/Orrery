use super::host_ctx::HostContext;
use crate::vm::core_source::CoreSlot;
use host_core::facade::{self, ObserveGuard, VmHandle, VmView};
use parking_lot::Mutex;
use std::sync::Arc;

pub struct CoreContext {
    slot: Arc<CoreSlot>,
    usage: Mutex<Option<ObserveGuard>>,
}

impl CoreContext {
    pub fn new(slot: Arc<CoreSlot>) -> CoreContext {
        CoreContext { slot, usage: Mutex::new(None) }
    }

    fn vm(&self) -> Option<Arc<VmHandle>> {
        self.slot.core().filter(|_| !self.slot.stopped()).map(|c| facade::vm(c))
    }

    fn report(what: &str, r: Result<(), String>) -> bool {
        if let Err(e) = &r {
            eprintln!("orrery-win: {what} context: {e}");
        }
        r.is_ok()
    }
}

impl HostContext for CoreContext {
    fn set_rail(&self, json: &str) -> bool {
        self.vm().is_some_and(|vm| Self::report("rail", vm.set_rail_context_json(Some(json))))
    }

    fn set_inbox(&self, json: &str) -> bool {
        self.vm().is_some_and(|vm| Self::report("inbox", vm.set_inbox_context_json(json)))
    }

    fn set_usage(&self, json: &str) -> bool {
        let Some(vm) = self.vm() else { return false };
        let mut guard = self.usage.lock();
        if guard.is_none() {
            *guard = Some(vm.observe(VmView::Usage));
        }
        Self::report("usage", vm.set_usage_query_json(json))
    }
}
