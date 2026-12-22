use std::io::Write;
use std::path::Path;
use std::sync::atomic::Ordering;

use crate::core::HostCore;
use crate::ui::{Confirm, DialogKind};

pub const E2E_CONFIRM: &str = "CCM_E2E_CONFIRM";
pub const E2E_ANSWER_FILE: &str = "e2e-confirm-answer";
pub const E2E_LOG_FILE: &str = "e2e-confirms.log";

pub fn e2e_answer(data_dir: &Path, fixed: Option<String>, message: &str) -> Option<bool> {
    let fixed = fixed?;
    let answer = std::fs::read_to_string(data_dir.join(E2E_ANSWER_FILE)).map_or(fixed, |s| s.trim().to_owned());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(data_dir.join(E2E_LOG_FILE)) {
        let _ = writeln!(f, "{}", message.replace('\n', " "));
    }
    Some(answer == "ok")
}

fn log_line(req: &Confirm) -> String {
    if req.buttons.len() > 2 {
        req.title.clone()
    } else {
        format!("{} {}", req.title, req.detail)
    }
}

fn pick_index(ok: bool, req: &Confirm) -> usize {
    if ok {
        0
    } else {
        req.cancel
    }
}

impl HostCore {
    pub fn confirm(&self, req: &Confirm) -> usize {
        self.confirm_with(req, std::env::var(E2E_CONFIRM).ok())
    }

    pub(crate) fn confirm_with(&self, req: &Confirm, e2e: Option<String>) -> usize {
        if let [ok, cancel] = req.buttons.as_slice() {
            if let Some(ok) = crate::remote::scope::confirm(&req.title, &req.detail, ok, cancel) {
                return pick_index(ok, req);
            }
        }
        if let Some(ok) = e2e_answer(&self.data_dir, e2e, &log_line(req)) {
            return pick_index(ok, req);
        }
        let ui = self.ui();
        if ui.has_main() && !ui.main_visible() {
            ui.show_main();
        }
        ui.confirm(req).filter(|i| *i < req.buttons.len().max(1)).unwrap_or(req.cancel)
    }

    pub fn ask_ok(&self, title: &str, detail: &str, ok: &str, cancel: &str) -> bool {
        let req = Confirm {
            title: title.to_owned(),
            detail: detail.to_owned(),
            buttons: vec![ok.to_owned(), cancel.to_owned()],
            cancel: 1,
            kind: DialogKind::Warning,
        };
        self.confirm(&req) == 0
    }

    pub fn relaunch(&self) {
        if !self.may_leave() {
            return;
        }
        self.quitting.store(true, Ordering::SeqCst);
        self.flush_drafts();
        self.shutdown();
        self.ui().quit(true);
    }
}
