use super::*;


pub struct Store {
    pub(super) dir: PathBuf,
    pub(super) metas: Mutex<HashMap<String, Option<Value>>>,
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        Store { dir, metas: Mutex::new(HashMap::new()) }
    }

    pub(super) fn names(&self) -> Vec<(String, u64)> {
        let mut out: Vec<(String, u64)> = std::fs::read_dir(&self.dir)
            .map(|rd| rd.flatten().filter_map(|e| e.file_name().to_str().and_then(|n| file_seq(n).map(|s| (n.to_owned(), s)))).collect())
            .unwrap_or_default();
        out.sort_by_key(|(_, s)| *s);
        out
    }

    pub fn write(&self, snap: &Snapshot) -> Option<Value> {
        std::fs::create_dir_all(&self.dir).ok()?;
        let names = self.names();
        let seq = names.last().map_or(0, |(_, s)| *s) + 1;
        let id = format!("{seq:08}-{}", snap.at);
        let file = self.dir.join(format!("{id}.json.gz"));
        let tmp = self.dir.join(format!("{id}.json.gz.tmp"));
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::new(6));
        enc.write_all(snap_json(snap).to_string().as_bytes()).ok()?;
        let body = enc.finish().ok()?;
        if std::fs::write(&tmp, body).and_then(|_| std::fs::rename(&tmp, &file)).is_err() {
            let _ = std::fs::remove_file(&tmp);
            return None;
        }
        let meta = meta_of(&id, snap);
        let mut metas = lock(&self.metas);
        metas.insert(format!("{id}.json.gz"), Some(meta.clone()));
        let mut all = names;
        all.push((format!("{id}.json.gz"), seq));
        let drop_n = all.len().saturating_sub(KEEP);
        for (old, _) in all.iter().take(drop_n) {
            let _ = std::fs::remove_file(self.dir.join(old));
            metas.remove(old);
        }
        Some(meta)
    }

    pub fn read(&self, id: &str) -> Option<Snapshot> {
        if !is_snapshot_id(id) {
            return None;
        }
        let file = self.dir.join(format!("{id}.json.gz"));
        let meta = std::fs::metadata(&file).ok()?;
        if !meta.is_file() || meta.len() > FILE_MAX {
            return None;
        }
        let raw = std::fs::read(&file).ok()?;
        let mut text = String::new();
        flate2::read::GzDecoder::new(&raw[..]).take(FILE_MAX).read_to_string(&mut text).ok()?;
        parse_snapshot(&serde_json::from_str(&text).ok()?)
    }

    pub fn list(&self) -> Vec<Value> {
        let names = self.names();
        let mut metas = lock(&self.metas);
        metas.retain(|k, _| names.iter().any(|(n, _)| n == k));
        let mut out = Vec::new();
        for (name, _) in names.iter().rev() {
            let id = name.trim_end_matches(".json.gz");
            if !metas.contains_key(name) {
                let m = self.read(id).map(|s| meta_of(id, &s));
                metas.insert(name.clone(), m);
            }
            if let Some(Some(m)) = metas.get(name) {
                out.push(m.clone());
            }
        }
        out
    }

    pub fn latest(&self) -> Option<Snapshot> {
        self.list().iter().find_map(|m| m["id"].as_str().and_then(|id| self.read(id)))
    }
}

pub(super) fn parent_of(p: &str) -> String {
    let t = p.trim_end_matches(['\\', '/']);
    t.rfind(['\\', '/']).map_or(String::new(), |i| t[..i].to_owned())
}

pub fn dir_name(p: &str) -> String {
    let t = p.trim_end_matches(['\\', '/']);
    let n = t.rfind(['\\', '/']).map_or(t, |i| &t[i + 1..]);
    if n.is_empty() {
        p.to_owned()
    } else {
        n.to_owned()
    }
}
