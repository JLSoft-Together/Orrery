use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct MoveEntry {
    pub id: String,
    pub kind: &'static str,
    pub source: String,
    pub target: String,
    pub bytes: u64,
    pub files: u64,
    pub at: u64,
    pub stage: String,
    pub leftover: Option<String>,
}

pub struct Journal {
    pub file: PathBuf,
    pub(super) gate: Mutex<()>,
}

pub(super) fn num(v: Option<&Value>) -> u64 {
    v.and_then(Value::as_f64).filter(|f| f.is_finite() && *f >= 0.0).map_or(0, |f| f as u64)
}

impl Journal {
    pub fn new(file: PathBuf) -> Self {
        Journal { file, gate: Mutex::new(()) }
    }

    pub fn append(&self, e: &Value) {
        let _g = lock(&self.gate);
        if let Some(dir) = self.file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&self.file) {
            let _ = writeln!(f, "{e}");
        }
    }

    pub fn entries(&self) -> Vec<MoveEntry> {
        let text = {
            let _g = lock(&self.gate);
            std::fs::read_to_string(&self.file).unwrap_or_default()
        };
        let mut list: Vec<MoveEntry> = Vec::new();
        let mut at: HashMap<String, usize> = HashMap::new();
        for line in text.lines() {
            if line.trim().is_empty() {
                continue;
            }
            let Ok(e) = serde_json::from_str::<Value>(line) else { continue };
            let (Some(id), Some(stage)) = (e.get("id").and_then(Value::as_str), e.get("stage").and_then(Value::as_str)) else { continue };
            let leftover = e.get("leftover").and_then(Value::as_str);
            if let Some(&i) = at.get(id) {
                let cur = &mut list[i];
                cur.stage = stage.to_owned();
                if stage == "done" {
                    cur.at = num(e.get("at"));
                }
                if let Some(l) = leftover {
                    cur.leftover = (!l.is_empty()).then(|| l.to_owned());
                }
                if stage == "cleaned" {
                    cur.leftover = None;
                }
                continue;
            }
            let (Some(source), Some(target)) = (e.get("source").and_then(Value::as_str), e.get("target").and_then(Value::as_str)) else { continue };
            at.insert(id.to_owned(), list.len());
            list.push(MoveEntry {
                id: id.to_owned(),
                kind: if e.get("kind").and_then(Value::as_str) == Some("back") { "back" } else { "move" },
                source: source.to_owned(),
                target: target.to_owned(),
                bytes: num(e.get("bytes")),
                files: num(e.get("files")),
                at: num(e.get("at")),
                stage: stage.to_owned(),
                leftover: leftover.filter(|l| !l.is_empty()).map(str::to_owned),
            });
        }
        list
    }
}

pub fn is_open(e: &MoveEntry) -> bool {
    e.leftover.is_some() || !matches!(e.stage.as_str(), "done" | "rolledBack" | "cleaned" | "returned")
}

pub(super) fn record_of(e: &MoveEntry) -> Value {
    let mut v = json!({ "id": e.id, "source": e.source, "target": e.target, "at": e.at, "bytes": e.bytes, "files": e.files, "state": if e.kind == "back" { "back" } else { "moved" } });
    if let Some(l) = &e.leftover {
        v["leftover"] = json!(l);
    }
    v
}

pub(super) fn pending_of(e: &MoveEntry, stage: &str) -> Value {
    json!({ "id": e.id, "kind": e.kind, "source": e.source, "target": e.target, "stage": stage })
}
