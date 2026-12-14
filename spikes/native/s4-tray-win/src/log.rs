use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

static START: OnceLock<Instant> = OnceLock::new();
static OUT: OnceLock<PathBuf> = OnceLock::new();
static LOG: Mutex<Option<File>> = Mutex::new(None);

pub fn epoch_ms() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis())
}

pub fn init(out: PathBuf) {
    let _ = std::fs::create_dir_all(&out);
    let _ = START.set(Instant::now());
    let file = OpenOptions::new().create(true).append(true).open(out.join("s4.log")).ok();
    *LOG.lock().unwrap_or_else(|e| e.into_inner()) = file;
    let _ = OUT.set(out);
}

pub fn since_start_ms() -> u128 {
    START.get().map_or(0, |s| s.elapsed().as_millis())
}

pub fn out_dir() -> PathBuf {
    OUT.get().cloned().unwrap_or_else(|| PathBuf::from("out"))
}

pub fn line(event: &str, detail: &str) {
    let row = format!("{}\t{}\t{}\t{}\t{}\n", epoch_ms(), since_start_ms(), std::process::id(), event, detail);
    if let Some(f) = LOG.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        let _ = f.write_all(row.as_bytes());
    }
    eprint!("{row}");
}

pub fn csv(scenario: &str, label: &str, gdi: u32, user: u32, handles: u32) {
    let path = out_dir().join("handles.csv");
    let fresh = !path.exists();
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        if fresh {
            let _ = f.write_all(b"epoch_ms,scenario,label,gdi,user,handles\n");
        }
        let _ = writeln!(f, "{},{},{},{},{},{}", epoch_ms(), scenario, label, gdi, user, handles);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_is_after_2026() {
        assert!(epoch_ms() > 1_767_225_600_000);
    }
}
