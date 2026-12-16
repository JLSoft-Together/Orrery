use std::sync::Arc;

use host_core::facade::{ObserveGuard, VmHandle, VmView};

use crate::error::OrreryError;
use crate::vm_dto::{EntitiesDto, FrameDto, InboxAnswerPlanDto, InboxItemDto};

#[uniffi::export(with_foreign)]
pub trait VmObserver: Send + Sync {
    fn on_frame(&self, frame: FrameDto);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum VmViewDto {
    Header,
    Groups,
    Rail,
    Inbox,
    Usage,
}

impl From<VmViewDto> for VmView {
    fn from(v: VmViewDto) -> Self {
        match v {
            VmViewDto::Header => VmView::Header,
            VmViewDto::Groups => VmView::Groups,
            VmViewDto::Rail => VmView::Rail,
            VmViewDto::Inbox => VmView::Inbox,
            VmViewDto::Usage => VmView::Usage,
        }
    }
}

#[derive(uniffi::Object)]
pub struct ObserveGuardFfi {
    _guard: ObserveGuard,
}

#[derive(uniffi::Object)]
pub struct VmHandleFfi {
    vm: Arc<VmHandle>,
}

impl VmHandleFfi {
    pub fn new(vm: Arc<VmHandle>) -> VmHandleFfi {
        VmHandleFfi { vm }
    }
}

fn bad(reason: String) -> OrreryError {
    OrreryError::Unavailable { reason }
}

#[uniffi::export]
impl VmHandleFfi {
    pub fn start(&self, observer: Arc<dyn VmObserver>) {
        self.vm.start(Box::new(move |frame| observer.on_frame(frame.into())));
    }

    pub fn stop(&self) {
        self.vm.stop();
    }

    pub fn resync(&self) {
        let _ = self.vm.send(r#"{"type":"resync"}"#);
    }

    pub fn set_focus(&self, on: bool) {
        self.vm.set_focus(on);
    }

    pub fn set_visible(&self, on: bool) {
        self.vm.set_visible(on);
    }

    pub fn focus_session(&self, terminal: Option<String>, agent: Option<String>) {
        self.vm.focus_session(terminal.as_deref(), agent.as_deref());
    }

    pub fn observe(&self, view: VmViewDto) -> Arc<ObserveGuardFfi> {
        Arc::new(ObserveGuardFfi { _guard: self.vm.observe(view.into()) })
    }

    pub fn send(&self, json: String) -> Result<(), OrreryError> {
        self.vm.send(&json).map_err(bad)
    }

    pub fn terminals_json(&self, ids: Vec<String>) -> Vec<String> {
        self.vm.terminals_json(&ids)
    }

    pub fn entities(&self) -> Option<EntitiesDto> {
        self.vm.entities().map(Into::into)
    }

    pub fn terminal_of_pid(&self, pid: u32) -> Option<String> {
        self.vm.terminal_of_pid(pid)
    }

    pub fn set_rail_context(&self, json: Option<String>) -> Result<(), OrreryError> {
        self.vm.set_rail_context_json(json.as_deref()).map_err(bad)
    }

    pub fn set_inbox_context(&self, json: String) -> Result<(), OrreryError> {
        self.vm.set_inbox_context_json(&json).map_err(bad)
    }

    pub fn set_usage_query(&self, json: String) -> Result<(), OrreryError> {
        self.vm.set_usage_query_json(&json).map_err(bad)
    }

    pub fn inbox(&self) -> Vec<InboxItemDto> {
        self.vm.inbox().iter().map(InboxItemDto::from).collect()
    }

    pub fn answer_plan(&self, item_id: String) -> Option<InboxAnswerPlanDto> {
        self.vm.answer_plan(&item_id).map(Into::into)
    }
}
