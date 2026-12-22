use crate::apk::zip::{read_entries, ApkError, Entry};
use flate2::read::DeflateDecoder;
use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

pub const BUNDLE_EXT: [&str; 3] = ["xapk", "apks", "apkm"];
const FILE_TYPE: u32 = 0o170_000;
const FILE_REGULAR: u32 = 0o100_000;
const FILE_DIR: u32 = 0o040_000;

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub entries: usize,
    pub total: u64,
}

pub const LIMITS: Limits = Limits { entries: 4096, total: 4 * 1024 * 1024 * 1024 };

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BundleError {
    Bad,
    Unsafe,
    Encrypted,
    TooLarge,
    NoSplit,
    Abi,
    Assets,
    DiskFull,
    Io,
}

impl BundleError {
    pub fn code(self) -> &'static str {
        match self {
            BundleError::Bad => "bad-bundle",
            BundleError::Unsafe => "unsafe-bundle",
            BundleError::Encrypted => "encrypted",
            BundleError::TooLarge => "too-large",
            BundleError::NoSplit => "no-split",
            BundleError::Abi => "abi",
            BundleError::Assets => "asset-pack",
            BundleError::DiskFull => "disk-full",
            BundleError::Io => "other",
        }
    }
}

pub fn is_bundle_name(path: &str) -> bool {
    Path::new(path).extension().and_then(|e| e.to_str()).is_some_and(|e| BUNDLE_EXT.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

fn safe_entry_name(name: &str) -> bool {
    let body = name.strip_suffix('/').unwrap_or(name);
    !body.is_empty() && !name.starts_with('/') && !name.chars().any(|c| c == '\\' || c == ':' || c.is_control()) && body.split('/').all(|p| !p.is_empty() && p != "." && p != "..")
}

fn check(entries: &[Entry], limits: Limits) -> Result<(), BundleError> {
    if entries.len() > limits.entries {
        return Err(BundleError::TooLarge);
    }
    let mut seen = HashSet::new();
    let mut total = 0u64;
    for e in entries {
        let kind = e.mode & FILE_TYPE;
        if !safe_entry_name(&e.name) || !(kind == 0 || kind == FILE_REGULAR || kind == FILE_DIR) {
            return Err(BundleError::Unsafe);
        }
        if e.flags & 1 != 0 {
            return Err(BundleError::Encrypted);
        }
        if !seen.insert(e.name.as_str()) {
            return Err(BundleError::Unsafe);
        }
        total = total.saturating_add(e.size);
    }
    if total > limits.total {
        return Err(BundleError::TooLarge);
    }
    Ok(())
}

pub struct Archive {
    file: File,
    len: u64,
    pub entries: Vec<Entry>,
}

impl Archive {
    pub fn open(path: &Path, limits: Limits) -> Result<Archive, BundleError> {
        let mut file = File::open(path).map_err(|_| BundleError::Io)?;
        let len = file.metadata().map_err(|_| BundleError::Io)?.len();
        let entries = read_entries(&mut file, len).map_err(|e| match e {
            ApkError::TooLarge => BundleError::TooLarge,
            ApkError::ReadFailed => BundleError::Io,
            _ => BundleError::Bad,
        })?;
        check(&entries, limits)?;
        Ok(Archive { file, len, entries })
    }

    pub fn find(&self, name: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.name == name)
    }

    fn copy_to(&mut self, name: &str, out: &mut dyn Write) -> Result<u64, BundleError> {
        let e = self.find(name).ok_or(BundleError::Bad)?;
        let (method, compressed, size, offset) = (e.method, e.compressed, e.size, e.local_offset);
        let mut head = [0u8; 30];
        self.file.seek(SeekFrom::Start(offset)).and_then(|_| self.file.read_exact(&mut head)).map_err(|_| BundleError::Bad)?;
        if head[..4] != 0x0403_4b50u32.to_le_bytes() {
            return Err(BundleError::Bad);
        }
        let data = offset + 30 + u16::from_le_bytes([head[26], head[27]]) as u64 + u16::from_le_bytes([head[28], head[29]]) as u64;
        if data.saturating_add(compressed) > self.len {
            return Err(BundleError::Bad);
        }
        self.file.seek(SeekFrom::Start(data)).map_err(|_| BundleError::Io)?;
        let raw = (&mut self.file).take(compressed);
        let mut source: Box<dyn Read + '_> = match method {
            0 => Box::new(raw),
            8 => Box::new(DeflateDecoder::new(raw)),
            _ => return Err(BundleError::Bad),
        };
        let mut left = size;
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let n = source.read(&mut buf).map_err(|_| BundleError::Bad)?;
            if n == 0 {
                break;
            }
            left = left.checked_sub(n as u64).ok_or(BundleError::Bad)?;
            out.write_all(&buf[..n]).map_err(|_| BundleError::Io)?;
        }
        if left != 0 {
            return Err(BundleError::Bad);
        }
        Ok(size - left)
    }

    pub fn read(&mut self, name: &str, max: u64) -> Result<Vec<u8>, BundleError> {
        if self.find(name).ok_or(BundleError::Bad)?.size > max {
            return Err(BundleError::TooLarge);
        }
        let mut out = Vec::new();
        self.copy_to(name, &mut out)?;
        Ok(out)
    }

    pub fn extract(&mut self, name: &str, dest: &Path) -> Result<u64, BundleError> {
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(dest).map_err(|_| BundleError::Io)?;
        self.copy_to(name, &mut file)
    }
}
