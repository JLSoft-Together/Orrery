use std::any::Any;
use std::sync::{Arc, OnceLock};

use host_core::workspace::{PageKeep, PageWorkspace};
use host_core::HostCore;
use tauri::{AppHandle, Manager};

#[derive(Default)]
pub struct ShellKeep {
    app: Arc<OnceLock<AppHandle>>,
}

impl ShellKeep {
    pub fn handle(&self) -> Arc<OnceLock<AppHandle>> {
        self.app.clone()
    }
}

impl PageKeep for ShellKeep {
    fn awake(&self) -> Box<dyn Any> {
        Box::new(crate::wake::Activity::begin())
    }

    fn keep_running(&self) {
        if let Some(app) = self.app.get() {
            crate::wake::keep_main_running(app);
        }
    }

    fn alive(&self, label: &str) -> bool {
        self.app.get().is_none_or(|app| app.get_webview(label).is_some())
    }
}

pub fn page_for(core: &Arc<HostCore>) -> (Arc<PageWorkspace>, Arc<OnceLock<AppHandle>>) {
    let keep = ShellKeep::default();
    let app = keep.handle();
    (PageWorkspace::new(core, keep), app)
}
