use super::appdata::{is_data_file_name, run_as_failure, AppData};
use super::adb_io::Streamed;
use super::appdata_tar::{read_import, write_export, ArchiveError, Manifest, ARCHIVE_MAX};
use super::parse::{err, err_detail};
use super::toggles::sh_quote;
use crate::js;
use crate::util::{iso_string, now_ms};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const EXPORT_MS: u64 = 300_000;
pub const IMPORT_MS: u64 = 300_000;
const CMD_MS: u64 = 15_000;
const EXPORT_SCRIPT: &str = "set --; for d in shared_prefs databases files; do if [ -d \"$d\" ]; then set -- \"$@\" \"$d\"; fi; done; if [ $# -eq 0 ]; then echo orrery-no-data >&2; exit 3; fi; exec tar -cf - \"$@\"";

fn archive_name(pkg: &str, n: u32) -> String {
    let digits: String = iso_string(now_ms()).chars().take(19).filter(char::is_ascii_digit).collect();
    let stamp = format!("{}-{}", &digits[..8], &digits[8..14]);
    if n == 0 {
        format!("{pkg}-appdata-{stamp}.tar")
    } else {
        format!("{pkg}-appdata-{stamp}-{}.tar", n + 1)
    }
}

fn create_unique(dir: &Path, pkg: &str) -> Option<(PathBuf, std::fs::File)> {
    for n in 0..20 {
        let path = dir.join(archive_name(pkg, n));
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(f) => return Some((path, f)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return None,
        }
    }
    None
}

fn archive_err(e: ArchiveError) -> Value {
    err(e.code())
}

fn device_failure(out: &[u8], text: &str) -> Value {
    let head = String::from_utf8_lossy(&out[..out.len().min(300)]).to_string();
    let all = format!("{head}{text}");
    if all.contains("orrery-no-data") {
        return err("empty");
    }
    run_as_failure(&all).unwrap_or_else(|| err("pull-failed"))
}

pub(super) fn read_archive_file(path: &Path) -> Result<Vec<u8>, Value> {
    let Ok(file) = std::fs::File::open(path) else { return Err(err("bad-archive")) };
    let size = match file.metadata() {
        Ok(m) if m.is_file() => m.len() as usize,
        _ => return Err(err("bad-archive")),
    };
    let mut bytes = Vec::with_capacity(size.min(ARCHIVE_MAX));
    if file.take(ARCHIVE_MAX as u64 + 1).read_to_end(&mut bytes).is_err() {
        return Err(err("bad-archive"));
    }
    if bytes.len() > ARCHIVE_MAX {
        return Err(err("too-large"));
    }
    Ok(bytes)
}

pub(super) fn tar_failure(w: &Streamed) -> Option<Value> {
    if w.timed_out {
        return Some(err_detail("partial", "timeout"));
    }
    if w.code != Some(0) {
        return Some(err_detail("partial", &w.code.map(|c| format!("exit {c}")).unwrap_or_default()));
    }
    None
}

fn base_name(p: &str) -> String {
    Path::new(p).file_name().map(|n| js::slice(&n.to_string_lossy(), 120)).unwrap_or_default()
}

impl AppData {
    fn host_path(&self, method: &str) -> Option<String> {
        match self.m.adb.host.call(method, Value::Null) {
            Ok(Value::String(s)) if !s.is_empty() => Some(s),
            Ok(Value::Array(a)) => a.first().and_then(|v| v.as_str()).filter(|s| !s.is_empty()).map(String::from),
            _ => None,
        }
    }

    pub fn export(&self, id: &str, pkg: &str) -> Value {
        self.exclusive(|| {
            self.with_device(id, || {
                if let Some(refused) = self.run_as(id, pkg) {
                    return refused;
                }
                let Some(dir) = self.host_path("devfs.pickFolder") else { return err("cancelled") };
                let dir = PathBuf::from(dir);
                if !dir.is_dir() {
                    return err("write-failed");
                }
                let version = super::install::package_version(&self.m.adb, id, pkg)["versionCode"].as_i64();
                let args = ["run-as".to_string(), sh_quote(pkg), "sh".to_string(), "-c".to_string(), sh_quote(EXPORT_SCRIPT)];
                let Some(r) = self.m.adb.exec_out(id, &args, EXPORT_MS, ARCHIVE_MAX) else { return err("adb-missing") };
                if r.timed_out {
                    return err("timeout");
                }
                if r.overflow {
                    return err("too-large");
                }
                if r.code != Some(0) {
                    return device_failure(&r.out, &r.err);
                }
                let manifest = Manifest::new(pkg, version, now_ms());
                let Some((path, file)) = create_unique(&dir, pkg) else { return err("write-failed") };
                let mut w = std::io::BufWriter::new(file);
                let packed = write_export(&r.out, &manifest, &mut w);
                let flushed = w.flush();
                drop(w);
                match packed {
                    Ok(p) if flushed.is_ok() => {
                        let name = base_name(&path.to_string_lossy());
                        json!({"ok": true, "local": path.to_string_lossy(), "name": name, "inDir": dir.to_string_lossy(), "files": p.files, "bytes": p.bytes, "skipped": p.skipped})
                    }
                    Ok(_) => {
                        let _ = std::fs::remove_file(&path);
                        err("write-failed")
                    }
                    Err(e) => {
                        let _ = std::fs::remove_file(&path);
                        archive_err(e)
                    }
                }
            })
        })
    }

    pub fn import(&self, id: &str, pkg: &str, device: &str) -> Value {
        self.exclusive(|| {
            self.with_device(id, || {
                if let Some(refused) = self.run_as(id, pkg) {
                    return refused;
                }
                let Some(local) = self.host_path("devfs.pickFiles") else { return err("cancelled") };
                let bytes = match read_archive_file(Path::new(&local)) {
                    Ok(b) => b,
                    Err(e) => return e,
                };
                let mut imported = match read_import(bytes, pkg) {
                    Ok(i) => i,
                    Err(e) => return archive_err(e),
                };
                let ask = json!({"kind": "appdata-import", "serial": id, "name": self.m.name_of(id), "pkg": pkg, "device": device, "file": base_name(&local), "versionCode": imported.manifest.version_code, "createdAt": imported.manifest.created_at, "files": imported.files});
                if !matches!(self.m.adb.host.call("devices.confirm", ask), Ok(Value::Bool(true))) {
                    return err("cancelled");
                }
                let Some(stop) = self.m.adb.shell(id, &["am".into(), "force-stop".into(), sh_quote(pkg)], Some(CMD_MS)) else { return err("adb-missing") };
                if stop.timed_out {
                    return err("timeout");
                }
                let sidecars: Vec<String> = imported.databases.iter().filter(|n| is_data_file_name(n)).filter(|n| !n.ends_with("-wal") && !n.ends_with("-shm") && !n.ends_with("-journal")).flat_map(|n| ["-wal", "-shm", "-journal"].map(|s| sh_quote(&format!("databases/{n}{s}")))).collect();
                if !sidecars.is_empty() {
                    let script = format!("rm -f -- {}", sidecars.join(" "));
                    let args = ["run-as".to_string(), sh_quote(pkg), "sh".to_string(), "-c".to_string(), sh_quote(&script)];
                    if self.m.adb.shell(id, &args, Some(CMD_MS)).is_none() {
                        return err("adb-missing");
                    }
                }
                let args = ["run-as".to_string(), sh_quote(pkg), "tar".to_string(), "-xf".to_string(), "-".to_string()];
                let tar = std::mem::take(&mut imported.tar);
                let Some(w) = self.m.adb.shell_input(id, &args, tar, IMPORT_MS) else { return err("adb-missing") };
                if let Some(failed) = tar_failure(&w) {
                    return failed;
                }
                json!({"ok": true, "pkg": pkg, "files": imported.files, "bytes": imported.bytes})
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn streamed(code: Option<i32>, timed_out: bool) -> Streamed {
        Streamed { code, out: Vec::new(), err: "tar: secret stderr".into(), timed_out, overflow: false }
    }

    #[test]
    fn tar_failure_is_partial_without_stderr() {
        assert!(tar_failure(&streamed(Some(0), false)).is_none());
        let exit = tar_failure(&streamed(Some(2), false)).unwrap();
        assert_eq!(exit["error"], json!("partial"));
        assert_eq!(exit["detail"], json!("exit 2"));
        let timeout = tar_failure(&streamed(None, true)).unwrap();
        assert_eq!(timeout["error"], json!("partial"));
        assert_eq!(timeout["detail"], json!("timeout"));
        assert_eq!(tar_failure(&streamed(None, false)).unwrap()["error"], json!("partial"));
    }

    #[test]
    fn archive_file_is_read_and_checked() {
        let dir = std::env::temp_dir().join(format!("orrery-appdata-io-{}", now_ms() as u64));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("a.tar");
        std::fs::write(&f, b"abc").unwrap();
        assert_eq!(read_archive_file(&f).unwrap(), b"abc".to_vec());
        assert_eq!(read_archive_file(&dir).unwrap_err()["error"], json!("bad-archive"));
        assert_eq!(read_archive_file(&dir.join("none")).unwrap_err()["error"], json!("bad-archive"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
