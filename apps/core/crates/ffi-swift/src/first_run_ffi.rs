use std::collections::HashMap;
use std::path::Path;
use std::time::{Duration, Instant};

use host_core::facade::{ImportStep, LegacyPick};

use crate::handle::CoreHandle;

const PORT_POLL: Duration = Duration::from_millis(100);

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum FirstBackupDto {
    Already,
    Done { files: u64, bytes: u64 },
    DiskFull,
    Failed { reason: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LegacyImportDto {
    Already,
    Nothing,
    ReadOnly,
    Done { added: u32, rejected: u32 },
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum LegacyValuesDto {
    Values { values: HashMap<String, String> },
    Nothing,
    Unreadable,
}

#[uniffi::export]
pub fn first_backup(data_dir: String, stamp: String) -> FirstBackupDto {
    use host_core::facade::BackupOutcome;
    match host_core::facade::first_backup(Path::new(&data_dir), &stamp) {
        Ok(BackupOutcome::Already) => FirstBackupDto::Already,
        Ok(BackupOutcome::Done { files, bytes, .. }) => FirstBackupDto::Done { files: files as u64, bytes },
        Err(f) if f.disk_full() => FirstBackupDto::DiskFull,
        Err(f) => FirstBackupDto::Failed {
            reason: match f.file {
                Some(p) => format!("{}: {}", p.to_string_lossy(), f.kind),
                None => f.kind.to_string(),
            },
        },
    }
}

#[uniffi::export]
pub fn legacy_imported(data_dir: String) -> bool {
    host_core::facade::legacy_imported(Path::new(&data_dir))
}

#[uniffi::export]
pub fn legacy_values(data_dir: String, web: Option<HashMap<String, String>>) -> LegacyValuesDto {
    match host_core::facade::legacy_values(Path::new(&data_dir), web.map(|m| m.into_iter().collect())) {
        LegacyPick::Values(m) => LegacyValuesDto::Values { values: m.into_iter().collect() },
        LegacyPick::Nothing => LegacyValuesDto::Nothing,
        LegacyPick::Unreadable => LegacyValuesDto::Unreadable,
    }
}

#[uniffi::export]
pub fn port_frees(port: u16, wait_ms: u32) -> bool {
    let until = Instant::now() + Duration::from_millis(u64::from(wait_ms));
    while !host_core::facade::port_free(port) {
        if Instant::now() >= until {
            return false;
        }
        std::thread::sleep(PORT_POLL);
    }
    true
}

#[uniffi::export]
impl CoreHandle {
    pub fn import_legacy(&self, values: HashMap<String, String>) -> LegacyImportDto {
        match host_core::facade::import_legacy(self.host(), values.into_iter().collect()) {
            ImportStep::Already => LegacyImportDto::Already,
            ImportStep::Waiting | ImportStep::Nothing => LegacyImportDto::Nothing,
            ImportStep::ReadOnly => LegacyImportDto::ReadOnly,
            ImportStep::Done { added, rejected } => LegacyImportDto::Done { added, rejected },
            ImportStep::Failed(_) => LegacyImportDto::Failed,
        }
    }

    pub fn migrate_bridges(&self) {
        host_core::facade::migrate_bridges(self.host());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_port_is_reported_in_bounded_time_and_a_free_one_at_once() {
        let held = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = held.local_addr().unwrap().port();
        let t = Instant::now();
        assert!(!port_frees(port, 200));
        assert!(t.elapsed() < Duration::from_secs(5));
        drop(held);
        assert!(port_frees(port, 2000));
    }

    #[test]
    fn a_blocked_backup_folder_is_a_failure_with_the_name_only() {
        let d = std::env::temp_dir().join(format!("orrery-ffi-first-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("a.json"), "{}").unwrap();
        std::fs::write(d.join("backups"), "in the way").unwrap();
        let dir = d.to_string_lossy().into_owned();
        assert!(matches!(first_backup(dir.clone(), "1".into()), FirstBackupDto::Failed { reason } if reason.starts_with("backups: ")));
        std::fs::remove_file(d.join("backups")).unwrap();
        assert_eq!(first_backup(dir.clone(), "2".into()), FirstBackupDto::Done { files: 1, bytes: 2 });
        assert_eq!(first_backup(dir, "3".into()), FirstBackupDto::Already);
        let _ = std::fs::remove_dir_all(d);
    }
}
