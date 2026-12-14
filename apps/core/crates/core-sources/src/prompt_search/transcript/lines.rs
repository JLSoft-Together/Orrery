use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::prompt_search::scan::MAX_LINE_BYTES;

const CHUNK: usize = 64 * 1024;

fn emit(off: u64, line: &[u8], f: &mut dyn FnMut(u64, &[u8]) -> bool) -> bool {
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    line.is_empty() || f(off, line)
}

pub fn each_line(file: &Path, stop: &dyn Fn() -> bool, f: &mut dyn FnMut(u64, &[u8]) -> bool) -> std::io::Result<bool> {
    let mut fh = File::open(file)?;
    let mut buf = vec![0u8; CHUNK];
    let mut rem: Vec<u8> = Vec::new();
    let mut rem_at = 0u64;
    let mut read_total = 0u64;
    let mut skipping = false;
    loop {
        if stop() {
            return Ok(false);
        }
        let n = fh.read(&mut buf)?;
        if n == 0 {
            break;
        }
        let chunk_at = read_total;
        read_total += n as u64;
        let mut data = std::mem::take(&mut rem);
        let data_at = if data.is_empty() { chunk_at } else { rem_at };
        data.extend_from_slice(&buf[..n]);
        let mut start = 0usize;
        if skipping {
            match memchr::memchr(b'\n', &data) {
                None => continue,
                Some(nl) => {
                    skipping = false;
                    start = nl + 1;
                }
            }
        }
        while let Some(rel) = memchr::memchr(b'\n', &data[start..]) {
            let idx = start + rel;
            if idx - start <= MAX_LINE_BYTES && !emit(data_at + start as u64, &data[start..idx], f) {
                return Ok(false);
            }
            start = idx + 1;
        }
        let tail = &data[start..];
        if tail.len() > MAX_LINE_BYTES {
            skipping = true;
        } else {
            rem_at = data_at + start as u64;
            rem = tail.to_vec();
        }
    }
    if !skipping && !rem.is_empty() {
        if stop() {
            return Ok(false);
        }
        return Ok(emit(rem_at, &rem, f));
    }
    Ok(true)
}
