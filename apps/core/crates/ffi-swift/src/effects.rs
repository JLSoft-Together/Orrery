use std::sync::Arc;

use host_core::facade::{NativeDialog, UiEffects};

use crate::dto::NativeDialogDto;

#[uniffi::export(with_foreign)]
pub trait UiEffectsCallback: Send + Sync {
    fn focus_window(&self);
    fn reveal_pane(&self, pane_key: String, focus: bool);
    fn open_dialog(&self, dialog: NativeDialogDto);
    fn workspace_changed(&self, rev: u64);
}

pub struct MacEffectsBridge {
    cb: Arc<dyn UiEffectsCallback>,
}

impl MacEffectsBridge {
    pub fn new(cb: Arc<dyn UiEffectsCallback>) -> MacEffectsBridge {
        MacEffectsBridge { cb }
    }
}

impl UiEffects for MacEffectsBridge {
    fn focus_window(&self) {
        self.cb.focus_window();
    }
    fn reveal_pane(&self, pane_key: &str, focus: bool) {
        self.cb.reveal_pane(pane_key.to_owned(), focus);
    }
    fn open_dialog(&self, dialog: NativeDialog) {
        self.cb.open_dialog(dialog.into());
    }
    fn workspace_changed(&self, rev: u64) {
        self.cb.workspace_changed(rev);
    }
}
