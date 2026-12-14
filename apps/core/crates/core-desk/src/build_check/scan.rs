use super::parse::find_test_ads;
use crate::apk::zip::{inflate_exact, raw_data, read_entries};
use std::fs::File;

const ENTRY_MAX: u64 = 64 * 1024 * 1024;
const TOTAL_MAX: u64 = 512 * 1024 * 1024;
const FOUND_MAX: usize = 5;

fn wanted(name: &str) -> bool {
    let tail = name.rsplit('/').next().unwrap_or(name);
    tail.ends_with(".dex") || tail == "AndroidManifest.xml" || tail == "resources.arsc" || tail == "resources.pb"
}

pub fn scan_test_ads(file: &str) -> Option<Vec<String>> {
    let mut f = File::open(file).ok()?;
    let size = f.metadata().ok()?.len();
    let entries = read_entries(&mut f, size).ok()?;
    let mut found: Vec<String> = Vec::new();
    let mut budget = TOTAL_MAX;
    for e in entries.iter().filter(|e| !e.name.ends_with('/') && wanted(&e.name)) {
        if e.size > ENTRY_MAX || e.compressed > ENTRY_MAX || e.size > budget || (e.method != 0 && e.method != 8) {
            return None;
        }
        budget -= e.size;
        let raw = raw_data(&mut f, e, size, e.compressed).ok()??;
        let data = if e.method == 8 { inflate_exact(&raw, e.size as usize)? } else { raw };
        for id in find_test_ads(&data) {
            if found.len() < FOUND_MAX && !found.contains(&id) {
                found.push(id);
            }
        }
    }
    Some(found)
}
