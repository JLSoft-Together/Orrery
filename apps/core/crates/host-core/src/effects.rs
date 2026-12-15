use crate::ui::Confirm;

#[derive(Clone, Debug)]
pub enum NativeDialog {
    Settings { page: Option<String> },
    Confirm(Confirm),
    About,
}

pub trait UiEffects: Send + Sync + 'static {
    fn focus_window(&self);
    fn reveal_pane(&self, pane_key: &str, focus: bool);
    fn open_dialog(&self, dialog: NativeDialog);
    fn workspace_changed(&self, rev: u64);
}

#[derive(Clone, Copy, Debug, Default)]
pub struct NullEffects;

impl UiEffects for NullEffects {
    fn focus_window(&self) {}
    fn reveal_pane(&self, _pane_key: &str, _focus: bool) {}
    fn open_dialog(&self, _dialog: NativeDialog) {}
    fn workspace_changed(&self, _rev: u64) {}
}
