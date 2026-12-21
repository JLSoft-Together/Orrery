use super::toggles::is_package;
use crate::util::iso_string;
use serde_json::{json, Value};
use std::io::Write;

pub const ARCHIVE_MAX: usize = 512 * 1024 * 1024;
pub const MANIFEST_NAME: &str = "orrery-appdata.json";
pub const MANIFEST_FORMAT: u64 = 1;
const MANIFEST_MAX: usize = 64 * 1024;
const BLOCK: usize = 512;
const PATH_MAX: usize = 512;
const TOP: [&str; 3] = ["shared_prefs", "databases", "files"];

#[derive(Debug, PartialEq)]
pub enum ArchiveError {
    Bad,
    Unsafe,
    Mismatch,
    Empty,
}

impl ArchiveError {
    pub fn code(&self) -> &'static str {
        match self {
            ArchiveError::Bad => "bad-archive",
            ArchiveError::Unsafe => "unsafe-archive",
            ArchiveError::Mismatch => "pkg-mismatch",
            ArchiveError::Empty => "empty",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Manifest {
    pub pkg: String,
    pub version_code: Option<i64>,
    pub created_at: String,
}

impl Manifest {
    pub fn new(pkg: &str, version_code: Option<i64>, now_ms: f64) -> Self {
        Manifest { pkg: pkg.to_string(), version_code, created_at: iso_string(now_ms) }
    }

    pub fn to_json(&self) -> Vec<u8> {
        json!({"format": MANIFEST_FORMAT, "kind": "orrery-appdata", "pkg": self.pkg, "versionCode": self.version_code, "createdAt": self.created_at, "dirs": TOP}).to_string().into_bytes()
    }

    pub fn parse(bytes: &[u8]) -> Option<Manifest> {
        let v: Value = serde_json::from_slice(bytes).ok()?;
        if v["format"].as_u64() != Some(MANIFEST_FORMAT) {
            return None;
        }
        let pkg = v["pkg"].as_str().filter(|p| is_package(p))?.to_string();
        let created_at = v["createdAt"].as_str().filter(|s| s.len() <= 40 && !s.chars().any(char::is_control)).unwrap_or("").to_string();
        Some(Manifest { pkg, version_code: v["versionCode"].as_i64(), created_at })
    }
}

struct Raw {
    name: String,
    kind: u8,
    mode: u32,
    mtime: u64,
    start: usize,
    size: usize,
}

fn octal(field: &[u8]) -> Option<u64> {
    if field.first().is_some_and(|b| b & 0x80 != 0) {
        return None;
    }
    let text: Vec<u8> = field.iter().copied().take_while(|b| *b != 0).filter(|b| *b != b' ').collect();
    if text.is_empty() {
        return Some(0);
    }
    let s = std::str::from_utf8(&text).ok()?;
    u64::from_str_radix(s, 8).ok()
}

fn cstr(field: &[u8]) -> String {
    let end = field.iter().position(|b| *b == 0).unwrap_or(field.len());
    String::from_utf8_lossy(&field[..end]).to_string()
}

fn checksum_ok(h: &[u8]) -> bool {
    let want = octal(&h[148..156]);
    let sum: u64 = h.iter().enumerate().map(|(i, b)| if (148..156).contains(&i) { 32 } else { *b as u64 }).sum();
    want == Some(sum)
}

fn pax_path(data: &[u8]) -> Option<String> {
    let mut rest = data;
    while !rest.is_empty() {
        let sp = rest.iter().position(|b| *b == b' ')?;
        let len: usize = std::str::from_utf8(&rest[..sp]).ok()?.parse().ok()?;
        if len <= sp + 1 || len > rest.len() {
            return None;
        }
        let rec = &rest[sp + 1..len];
        let rec = rec.strip_suffix(b"\n").unwrap_or(rec);
        if let Some(v) = rec.strip_prefix(b"path=") {
            return Some(String::from_utf8_lossy(v).to_string());
        }
        rest = &rest[len..];
    }
    None
}

fn parse_tar(buf: &[u8]) -> Result<Vec<Raw>, ArchiveError> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    let mut long: Option<String> = None;
    let mut ended = false;
    while pos + BLOCK <= buf.len() {
        let h = &buf[pos..pos + BLOCK];
        if h.iter().all(|b| *b == 0) {
            ended = true;
            break;
        }
        if !checksum_ok(h) {
            return Err(ArchiveError::Bad);
        }
        let size = octal(&h[124..136]).ok_or(ArchiveError::Bad)? as usize;
        let start = pos + BLOCK;
        let end = start.checked_add(size).filter(|e| *e <= buf.len()).ok_or(ArchiveError::Bad)?;
        let next = start + size.div_ceil(BLOCK) * BLOCK;
        let kind = h[156];
        match kind {
            b'L' => long = Some(cstr(&buf[start..end])),
            b'x' => {
                if let Some(p) = pax_path(&buf[start..end]) {
                    long = Some(p);
                }
            }
            b'g' | b'K' => {}
            _ => {
                let mut name = cstr(&h[0..100]);
                if &h[257..262] == b"ustar" {
                    let prefix = cstr(&h[345..500]);
                    if !prefix.is_empty() {
                        name = format!("{prefix}/{name}");
                    }
                }
                let name = long.take().unwrap_or(name);
                out.push(Raw { name, kind, mode: octal(&h[100..108]).ok_or(ArchiveError::Bad)? as u32, mtime: octal(&h[136..148]).unwrap_or(0), start, size });
            }
        }
        pos = next;
    }
    if !ended {
        return Err(ArchiveError::Bad);
    }
    Ok(out)
}

pub fn clean_entry_path(name: &str) -> Option<String> {
    let name = name.strip_prefix("./").unwrap_or(name);
    let name = name.trim_end_matches('/');
    if name.is_empty() || name.len() > PATH_MAX || name.starts_with('/') || name.chars().any(|c| c.is_control() || c == '\\') {
        return None;
    }
    let mut parts = name.split('/');
    let top = parts.next()?;
    if !TOP.contains(&top) {
        return None;
    }
    parts.all(|p| !p.is_empty() && p != "." && p != "..").then(|| name.to_string())
}

enum Judge {
    File(String),
    Dir(String),
    No,
}

fn judge(r: &Raw) -> Judge {
    let Some(path) = clean_entry_path(&r.name) else { return Judge::No };
    match r.kind {
        b'0' | 0 => Judge::File(path),
        b'5' => Judge::Dir(path),
        _ => Judge::No,
    }
}

fn header(path: &str, kind: u8, mode: u32, mtime: u64, size: u64) -> Option<[u8; BLOCK]> {
    let (prefix, name) = if path.len() <= 100 {
        (String::new(), path.to_string())
    } else {
        let (i, _) = path.match_indices('/').rfind(|(i, _)| *i <= 155 && path.len() - i - 1 <= 100)?;
        (path[..i].to_string(), path[i + 1..].to_string())
    };
    let mut h = [0u8; BLOCK];
    h[..name.len()].copy_from_slice(name.as_bytes());
    let mode = if kind == b'5' { (mode & 0o777) | 0o700 } else { (mode & 0o777) | 0o600 };
    h[100..108].copy_from_slice(format!("{mode:07o}\0").as_bytes());
    h[108..116].copy_from_slice(b"0000000\0");
    h[116..124].copy_from_slice(b"0000000\0");
    h[124..136].copy_from_slice(format!("{size:011o}\0").as_bytes());
    h[136..148].copy_from_slice(format!("{:011o}\0", mtime & 0o77777777777).as_bytes());
    h[148..156].copy_from_slice(b"        ");
    h[156] = kind;
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    h[345..345 + prefix.len()].copy_from_slice(prefix.as_bytes());
    let sum: u64 = h.iter().map(|b| *b as u64).sum();
    h[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    Some(h)
}

fn put(out: &mut impl Write, path: &str, kind: u8, mode: u32, mtime: u64, data: &[u8]) -> std::io::Result<bool> {
    let size = if kind == b'5' { 0 } else { data.len() as u64 };
    let Some(h) = header(path, kind, mode, mtime, size) else { return Ok(false) };
    out.write_all(&h)?;
    if size > 0 {
        out.write_all(data)?;
        let pad = (BLOCK - data.len() % BLOCK) % BLOCK;
        out.write_all(&vec![0u8; pad])?;
    }
    Ok(true)
}

#[derive(Debug)]
pub struct Packed {
    pub files: u32,
    pub bytes: u64,
    pub skipped: u32,
}

fn pack(src: &[u8], raws: &[Raw], out: &mut impl Write, strict: bool) -> Result<(Packed, Vec<String>), ArchiveError> {
    let mut p = Packed { files: 0, bytes: 0, skipped: 0 };
    let mut dbs = Vec::new();
    for r in raws {
        let (path, kind) = match judge(r) {
            Judge::File(q) => (q, b'0'),
            Judge::Dir(q) => (q, b'5'),
            Judge::No => {
                if strict {
                    return Err(ArchiveError::Unsafe);
                }
                p.skipped += 1;
                continue;
            }
        };
        let data = &src[r.start..r.start + r.size];
        let wrote = put(out, &path, kind, r.mode, r.mtime, data).map_err(|_| ArchiveError::Bad)?;
        if !wrote {
            if strict {
                return Err(ArchiveError::Unsafe);
            }
            p.skipped += 1;
            continue;
        }
        if kind == b'0' {
            p.files += 1;
            p.bytes += r.size as u64;
            if let Some(n) = path.strip_prefix("databases/").filter(|n| !n.contains('/')) {
                dbs.push(n.to_string());
            }
        }
    }
    out.write_all(&[0u8; BLOCK * 2]).map_err(|_| ArchiveError::Bad)?;
    Ok((p, dbs))
}

pub fn write_export(device_tar: &[u8], manifest: &Manifest, out: &mut impl Write) -> Result<Packed, ArchiveError> {
    let raws = parse_tar(device_tar)?;
    if !raws.iter().any(|r| matches!(judge(r), Judge::File(_))) {
        return Err(ArchiveError::Empty);
    }
    put(out, MANIFEST_NAME, b'0', 0o644, 0, &manifest.to_json()).map_err(|_| ArchiveError::Bad)?;
    pack(device_tar, &raws, out, false).map(|(packed, _)| packed)
}

#[derive(Debug)]
pub struct Imported {
    pub manifest: Manifest,
    pub tar: Vec<u8>,
    pub files: u32,
    pub bytes: u64,
    pub databases: Vec<String>,
}

fn pack_in_place(buf: &mut Vec<u8>, raws: &[Raw]) -> Result<(Packed, Vec<String>), ArchiveError> {
    let mut p = Packed { files: 0, bytes: 0, skipped: 0 };
    let mut dbs = Vec::new();
    let mut w = 0usize;
    for r in raws {
        let (path, kind) = match judge(r) {
            Judge::File(q) => (q, b'0'),
            Judge::Dir(q) => (q, b'5'),
            Judge::No => return Err(ArchiveError::Unsafe),
        };
        let size = if kind == b'5' { 0 } else { r.size };
        let h = header(&path, kind, r.mode, r.mtime, size as u64).ok_or(ArchiveError::Unsafe)?;
        buf[w..w + BLOCK].copy_from_slice(&h);
        w += BLOCK;
        if size > 0 {
            buf.copy_within(r.start..r.start + size, w);
            let pad = (BLOCK - size % BLOCK) % BLOCK;
            buf[w + size..w + size + pad].fill(0);
            w += size + pad;
        }
        if kind == b'0' {
            p.files += 1;
            p.bytes += r.size as u64;
            if let Some(n) = path.strip_prefix("databases/").filter(|n| !n.contains('/')) {
                dbs.push(n.to_string());
            }
        }
    }
    buf.truncate(w);
    buf.resize(w + BLOCK * 2, 0);
    Ok((p, dbs))
}

pub fn read_import(mut buf: Vec<u8>, pkg: &str) -> Result<Imported, ArchiveError> {
    if buf.len() > ARCHIVE_MAX {
        return Err(ArchiveError::Bad);
    }
    let raws = parse_tar(&buf)?;
    let first = raws.first().filter(|r| r.name == MANIFEST_NAME && matches!(r.kind, b'0' | 0) && r.size <= MANIFEST_MAX).ok_or(ArchiveError::Bad)?;
    let manifest = Manifest::parse(&buf[first.start..first.start + first.size]).ok_or(ArchiveError::Bad)?;
    if manifest.pkg != pkg {
        return Err(ArchiveError::Mismatch);
    }
    let (packed, databases) = pack_in_place(&mut buf, &raws[1..])?;
    if packed.files == 0 {
        return Err(ArchiveError::Empty);
    }
    Ok(Imported { manifest, tar: buf, files: packed.files, bytes: packed.bytes, databases })
}

#[cfg(test)]
#[path = "appdata_tar_tests.rs"]
mod tests;
