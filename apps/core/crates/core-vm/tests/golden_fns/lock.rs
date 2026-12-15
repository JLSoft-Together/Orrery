use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

pub const LOCK_FORMAT: &str = "orrery-golden-lock/1";
pub const LOCK_FILE: &str = "golden.lock";
pub const CHANGES_FILE: &str = "CHANGES.tsv";
pub const CHANGES_HEADER: &str = "date\tmodule\told\tnew\tchanged\treason";

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for (i, b) in chunk.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for (x, y) in h.iter_mut().zip(v) {
            *x = x.wrapping_add(y);
        }
    }
    h.iter().fold(String::new(), |mut s, x| {
        let _ = write!(s, "{x:08x}");
        s
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleLock {
    pub hash: String,
    pub cases: usize,
}

pub type Lock = BTreeMap<String, ModuleLock>;

pub fn module_lock(dir: &Path) -> Option<ModuleLock> {
    let mut names: Vec<String> = std::fs::read_dir(dir).ok()?.flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".json")).collect();
    names.sort();
    if names.is_empty() {
        return None;
    }
    let mut all: Vec<u8> = Vec::new();
    for n in &names {
        all.extend_from_slice(n.as_bytes());
        all.push(b'\n');
        all.extend(std::fs::read(dir.join(n)).ok()?);
        all.push(b'\n');
    }
    Some(ModuleLock { hash: format!("sha256:{}", sha256_hex(&all)), cases: names.len() })
}

pub fn actual_lock(root: &Path) -> Lock {
    let mut out = Lock::new();
    let Ok(rd) = std::fs::read_dir(root) else { return out };
    for e in rd.flatten().filter(|e| e.path().is_dir()) {
        if let (Ok(name), Some(l)) = (e.file_name().into_string(), module_lock(&e.path())) {
            out.insert(name, l);
        }
    }
    out
}

pub fn read_lock(root: &Path) -> Result<Lock, String> {
    let text = std::fs::read_to_string(root.join(LOCK_FILE)).map_err(|e| format!("{LOCK_FILE}: {e}"))?;
    let v: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("{LOCK_FILE}: {e}"))?;
    if v["format"] != LOCK_FORMAT {
        return Err(format!("{LOCK_FILE}: format is not {LOCK_FORMAT}"));
    }
    let mods = v["modules"].as_object().ok_or("modules: object")?;
    mods.iter()
        .map(|(k, m)| {
            let hash = m["hash"].as_str().ok_or_else(|| format!("{k}: hash"))?.to_string();
            let cases = m["cases"].as_u64().ok_or_else(|| format!("{k}: cases"))? as usize;
            Ok((k.clone(), ModuleLock { hash, cases }))
        })
        .collect()
}

pub fn render_lock(lock: &Lock) -> String {
    let rows: Vec<String> = lock.iter().map(|(k, m)| format!("\"{k}\": {{\"hash\":\"{}\",\"cases\":{}}}", m.hash, m.cases)).collect();
    format!("{{\n\"format\": \"{LOCK_FORMAT}\",\n\"modules\": {{\n{}\n}}\n}}\n", rows.join(",\n"))
}

pub fn write_lock(root: &Path, lock: &Lock) -> Result<(), String> {
    std::fs::write(root.join(LOCK_FILE), render_lock(lock)).map_err(|e| e.to_string())
}

pub fn short(hash: &str) -> String {
    hash.trim_start_matches("sha256:").chars().take(12).collect()
}

pub fn append_change(root: &Path, date: &str, module: &str, old: &str, new: &str, changed: usize, reason: &str) -> Result<(), String> {
    let path = root.join(CHANGES_FILE);
    let mut text = std::fs::read_to_string(&path).unwrap_or_else(|_| format!("{CHANGES_HEADER}\n"));
    let reason = reason.replace(['\t', '\n', '\r'], " ");
    let _ = writeln!(text, "{date}\t{module}\t{old}\t{new}\t{changed}\t{reason}");
    std::fs::write(path, text).map_err(|e| e.to_string())
}

pub fn lock_problems(root: &Path) -> Vec<String> {
    let want = match read_lock(root) {
        Ok(l) => l,
        Err(e) => return vec![e],
    };
    let have = actual_lock(root);
    let mut out = Vec::new();
    for (m, h) in &have {
        match want.get(m) {
            None => out.push(format!("{m}: not in {LOCK_FILE}")),
            Some(w) if w != h => out.push(format!("{m}: hash {} != lock {} (cases {} vs {})", short(&h.hash), short(&w.hash), h.cases, w.cases)),
            _ => {}
        }
    }
    for m in want.keys().filter(|m| !have.contains_key(*m)) {
        out.push(format!("{m}: in {LOCK_FILE} but no cases on disk"));
    }
    out
}
