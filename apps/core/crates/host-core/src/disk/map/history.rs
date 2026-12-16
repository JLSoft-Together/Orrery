use super::*;

pub fn clean_history_entry(v: &Value) -> Option<Value> {
    let n = |k: &str| v.get(k).and_then(Value::as_f64).filter(|f| f.is_finite() && *f >= 0.0);
    let (at, count, freed, failed) = (n("at")?, n("count")?, n("freed")?, n("failed")?);
    let action = v.get("action")?.as_str().filter(|a| matches!(*a, "trash" | "delete" | "move"))?;
    let paths: Vec<Value> = v.get("paths").and_then(Value::as_array).map(|a| a.iter().filter(|p| p.is_string()).take(HISTORY_PATHS).cloned().collect()).unwrap_or_default();
    Some(json!({ "at": at, "action": action, "count": count, "freed": freed, "paths": paths, "failed": failed }))
}

pub struct History {
    file: PathBuf,
    gate: Mutex<()>,
}

impl History {
    pub fn new(dir: &Path) -> Self {
        History { file: dir.join(HISTORY_FILE), gate: Mutex::new(()) }
    }

    pub fn append(&self, entry: &Value) {
        let Some(clean) = clean_history_entry(entry) else { return };
        let _g = lock(&self.gate);
        if let Some(dir) = self.file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&self.file) else { return };
        let _ = writeln!(f, "{clean}");
        drop(f);
        if std::fs::metadata(&self.file).is_ok_and(|m| m.len() > HISTORY_MAX_BYTES) {
            let Ok(body) = std::fs::read_to_string(&self.file) else { return };
            let lines: Vec<&str> = body.lines().filter(|l| !l.trim().is_empty()).collect();
            let keep = &lines[lines.len().saturating_sub(HISTORY_KEEP)..];
            let tmp = self.file.with_extension("jsonl.tmp");
            if std::fs::write(&tmp, format!("{}\n", keep.join("\n"))).is_ok() {
                let _ = std::fs::rename(&tmp, &self.file);
            }
        }
    }

    pub fn read(&self, limit: usize) -> Vec<Value> {
        let _g = lock(&self.gate);
        let Ok(body) = std::fs::read_to_string(&self.file) else { return Vec::new() };
        body.lines()
            .rev()
            .filter(|l| !l.trim().is_empty())
            .filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok())
            .filter_map(|v| clean_history_entry(&v))
            .take(limit)
            .collect()
    }
}
