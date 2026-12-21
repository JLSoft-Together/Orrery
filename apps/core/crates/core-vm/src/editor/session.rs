pub const AUTOSAVE_DELAY_MS: f64 = 1500.0;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct EditorSession {
    pub revision: u64,
    pub saved_revision: u64,
    pub saving: Option<u64>,
    pub last_edit_ms: f64,
    pub failed: bool,
}

impl EditorSession {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_dirty(&self) -> bool {
        self.revision != self.saved_revision
    }

    pub fn edit(&mut self, now_ms: f64) -> bool {
        let was = self.is_dirty();
        self.revision += 1;
        self.last_edit_ms = now_ms;
        self.failed = false;
        !was
    }

    pub fn due_in(&self, now_ms: f64, delay_ms: f64) -> Option<f64> {
        if !self.is_dirty() || self.saving.is_some() || self.failed {
            return None;
        }
        Some((self.last_edit_ms + delay_ms - now_ms).max(0.0))
    }

    pub fn should_save(&self, now_ms: f64, delay_ms: f64) -> bool {
        self.due_in(now_ms, delay_ms) == Some(0.0)
    }

    pub fn begin_save(&mut self) -> Option<u64> {
        if !self.is_dirty() || self.saving.is_some() {
            return None;
        }
        self.saving = Some(self.revision);
        Some(self.revision)
    }

    pub fn finish_save(&mut self, revision: u64, ok: bool) {
        if self.saving != Some(revision) {
            return;
        }
        self.saving = None;
        if ok {
            self.saved_revision = revision;
            self.failed = false;
        } else {
            self.failed = true;
        }
    }

    pub fn mark_clean(&mut self) {
        self.saved_revision = self.revision;
        self.saving = None;
        self.failed = false;
    }

    pub fn needs_resave(&self) -> bool {
        self.is_dirty() && self.saving.is_none() && !self.failed
    }
}
