use std::sync::Arc;

use host_core::facade::VmHandle;

use crate::dto::FrameDto;

#[uniffi::export(with_foreign)]
pub trait VmObserver: Send + Sync {
    fn on_frame(&self, frame: FrameDto);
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

#[uniffi::export]
impl VmHandleFfi {
    pub fn start(&self, observer: Arc<dyn VmObserver>) {
        self.vm.start(Box::new(move |frame| observer.on_frame(frame.into())));
    }

    pub fn stop(&self) {
        self.vm.stop();
    }

    pub fn set_focus(&self, on: bool) {
        self.vm.set_focus(on);
    }

    pub fn set_visible(&self, on: bool) {
        self.vm.set_visible(on);
    }
}
