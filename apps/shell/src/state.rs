use std::ops::Deref;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

pub use host_core::sync::lock;
pub use host_core::take_slot;
pub use host_core::workspace::Answer;

use host_core::workspace::PageWorkspace;
use host_core::HostCore;
use tauri::AppHandle;

pub const MAIN: &str = "main";

pub struct Shell {
    pub core: Arc<HostCore>,
    pub webview_dir: PathBuf,
    pub init_script: String,
    pub page: Arc<PageWorkspace>,
    pub page_app: Arc<OnceLock<AppHandle>>,
    pub prefs: Arc<core_prefs::Prefs>,
}

impl Deref for Shell {
    type Target = HostCore;

    fn deref(&self) -> &HostCore {
        &self.core
    }
}

impl Shell {
    pub fn new(core: Arc<HostCore>, webview_dir: PathBuf, init_script: String, prefs: Arc<core_prefs::Prefs>) -> Shell {
        let (page, page_app) = crate::page_workspace::page_for(&core);
        let shell = Shell { core, webview_dir, init_script, page, page_app, prefs };
        shell.stop_with_core();
        shell
    }

    fn stop_with_core(&self) {
        let prefs = self.prefs.clone();
        self.core.at_stop(move || {
            if let Err(e) = prefs.flush() {
                eprintln!("[shell] prefs flush: {e}");
            }
        });
    }

    pub fn is_app_url(&self, url: &tauri::Url) -> bool {
        url.origin().ascii_serialization() == self.origin
    }
}
