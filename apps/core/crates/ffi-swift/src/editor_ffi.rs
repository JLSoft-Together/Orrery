use std::sync::{Mutex, MutexGuard};

use core_vm::editor::edit_block::{disk_change_action, edit_block, DiskChange, EditBlock, ViewInfo};
use core_vm::editor::session::EditorSession;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum EditBlockDto {
    Large,
    Lines,
    Encoding,
    Kind,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum DiskChangeDto {
    Ignore,
    Reload,
    Conflict,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct EditorViewDto {
    pub kind: String,
    pub size: f64,
    pub invalid_utf8: bool,
    pub mtime_ms: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct EditorStateDto {
    pub revision: u64,
    pub saved_revision: u64,
    pub saving: Option<u64>,
    pub failed: bool,
    pub dirty: bool,
}

impl From<EditorViewDto> for ViewInfo {
    fn from(v: EditorViewDto) -> ViewInfo {
        ViewInfo { kind: v.kind, size: v.size, invalid_utf8: v.invalid_utf8, mtime_ms: v.mtime_ms }
    }
}

#[uniffi::export]
pub fn editor_edit_block(view: Option<EditorViewDto>, line_count: u64, can_write: bool) -> Option<EditBlockDto> {
    edit_block(view.map(ViewInfo::from).as_ref(), line_count as f64, can_write).map(|b| match b {
        EditBlock::Large => EditBlockDto::Large,
        EditBlock::Lines => EditBlockDto::Lines,
        EditBlock::Encoding => EditBlockDto::Encoding,
        EditBlock::Kind => EditBlockDto::Kind,
        EditBlock::Unavailable => EditBlockDto::Unavailable,
    })
}

#[uniffi::export]
pub fn editor_disk_change(next: Option<EditorViewDto>, known_mtime: Option<f64>, dirty: bool) -> DiskChangeDto {
    match disk_change_action(next.map(ViewInfo::from).as_ref(), known_mtime, dirty) {
        DiskChange::Ignore => DiskChangeDto::Ignore,
        DiskChange::Reload => DiskChangeDto::Reload,
        DiskChange::Conflict => DiskChangeDto::Conflict,
    }
}

#[derive(Default, uniffi::Object)]
pub struct EditorSessionFfi {
    inner: Mutex<EditorSession>,
}

impl EditorSessionFfi {
    fn lock(&self) -> MutexGuard<'_, EditorSession> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[uniffi::export]
impl EditorSessionFfi {
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn state(&self) -> EditorStateDto {
        let s = self.lock();
        EditorStateDto { revision: s.revision, saved_revision: s.saved_revision, saving: s.saving, failed: s.failed, dirty: s.is_dirty() }
    }

    pub fn edit(&self, now_ms: f64) -> bool {
        self.lock().edit(now_ms)
    }

    pub fn begin_save(&self) -> Option<u64> {
        self.lock().begin_save()
    }

    pub fn finish_save(&self, revision: u64, ok: bool) {
        self.lock().finish_save(revision, ok);
    }

    pub fn mark_clean(&self) {
        self.lock().mark_clean();
    }

    pub fn clear_failed(&self) {
        self.lock().failed = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(kind: &str, size: f64, mtime_ms: f64) -> EditorViewDto {
        EditorViewDto { kind: kind.into(), size, invalid_utf8: false, mtime_ms }
    }

    #[test]
    fn typing_during_a_save_stays_dirty() {
        let s = EditorSessionFfi::new();
        assert!(s.edit(1.0));
        let rev = s.begin_save().expect("rev");
        assert!(s.begin_save().is_none());
        assert!(!s.edit(2.0));
        s.finish_save(rev, true);
        let st = s.state();
        assert!(st.dirty && st.saving.is_none() && !st.failed);
        assert_eq!((st.revision, st.saved_revision), (2, 1));
        let rev = s.begin_save().expect("rev");
        s.finish_save(rev, false);
        assert!(s.state().failed);
        s.clear_failed();
        assert!(!s.state().failed && s.state().dirty);
        s.mark_clean();
        assert!(!s.state().dirty);
    }

    #[test]
    fn blocks_and_disk_changes_come_from_core_rules() {
        assert_eq!(editor_edit_block(Some(view("text", 3.0, 1.0)), 1, true), None);
        assert_eq!(editor_edit_block(Some(view("text", 3.0, 1.0)), 1, false), Some(EditBlockDto::Unavailable));
        assert_eq!(editor_edit_block(Some(view("image", 3.0, 1.0)), 1, true), Some(EditBlockDto::Kind));
        assert_eq!(editor_edit_block(Some(view("text", 2_097_153.0, 1.0)), 1, true), Some(EditBlockDto::Large));
        assert_eq!(editor_edit_block(Some(view("text", 2_097_152.0, 1.0)), 50_000, true), None);
        assert_eq!(editor_edit_block(Some(view("text", 3.0, 1.0)), 50_001, true), Some(EditBlockDto::Lines));
        let bad = EditorViewDto { invalid_utf8: true, ..view("text", 3.0, 1.0) };
        assert_eq!(editor_edit_block(Some(bad), 1, true), Some(EditBlockDto::Encoding));
        assert_eq!(editor_disk_change(Some(view("text", 1.0, 10.2)), Some(10.0), true), DiskChangeDto::Ignore);
        assert_eq!(editor_disk_change(Some(view("text", 1.0, 99.0)), Some(10.0), true), DiskChangeDto::Conflict);
        assert_eq!(editor_disk_change(Some(view("text", 1.0, 99.0)), Some(10.0), false), DiskChangeDto::Reload);
        assert_eq!(editor_disk_change(None, Some(10.0), true), DiskChangeDto::Ignore);
    }
}
