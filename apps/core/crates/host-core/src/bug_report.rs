use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::{json, Value};
use crate::HostCore;

pub mod nudge;

pub const LIMIT: u64 = 52_428_800;
const MAX_ERRORS: usize = 1_048_576;
const MAX_AGE_DAYS: u64 = 30;
#[cfg(windows)]
const EVENTS_TIMEOUT: Duration = Duration::from_secs(10);
const PROCESS_NAMES: [&str; 3] = ["orrery.exe", "orrery-core.exe", "orrery-shell.exe"];

pub enum Body {
    Text(String),
    File(PathBuf, u64),
}

pub struct Candidate {
    pub name: String,
    pub kind: &'static str,
    pub body: Body,
}

pub enum Chosen {
    Text(String),
    File(PathBuf),
}

pub struct Entry {
    pub name: String,
    pub bytes: u64,
    pub original: u64,
    pub cut: bool,
    pub chosen: Chosen,
}

pub struct Selection {
    pub entries: Vec<Entry>,
    pub cut: Vec<String>,
    pub skipped: Vec<String>,
    pub skipped_sizes: Vec<u64>,
    pub total: u64,
}

fn body_len(b: &Body) -> u64 {
    match b {
        Body::Text(t) => t.len() as u64,
        Body::File(_, n) => *n,
    }
}

pub fn select(cands: Vec<Candidate>, limit: u64) -> Selection {
    let mut sel = Selection { entries: vec![], cut: vec![], skipped: vec![], skipped_sizes: vec![], total: 0 };
    for c in cands {
        let len = body_len(&c.body);
        let left = limit - sel.total;
        match c.body {
            Body::Text(t) if len <= left => {
                sel.total += len;
                sel.entries.push(Entry { name: c.name, bytes: len, original: len, cut: false, chosen: Chosen::Text(t) });
            }
            Body::Text(t) => {
                let mut start = (len - left) as usize;
                while start < t.len() && !t.is_char_boundary(start) {
                    start += 1;
                }
                let kept = t[start..].to_owned();
                if kept.is_empty() {
                    sel.skipped.push(c.name);
                    sel.skipped_sizes.push(len);
                    continue;
                }
                let n = kept.len() as u64;
                sel.total += n;
                sel.cut.push(c.name.clone());
                sel.entries.push(Entry { name: c.name, bytes: n, original: len, cut: true, chosen: Chosen::Text(kept) });
            }
            Body::File(p, n) if n <= left => {
                sel.total += n;
                sel.entries.push(Entry { name: c.name, bytes: n, original: n, cut: false, chosen: Chosen::File(p) });
            }
            Body::File(..) => {
                sel.skipped.push(c.name);
                sel.skipped_sizes.push(len);
            }
        }
    }
    sel
}

pub fn manifest(sel: &Selection, limit: u64) -> String {
    let mut lines = vec![format!("Orrery bug report, budget {limit} bytes uncompressed, used {}", sel.total)];
    for e in &sel.entries {
        if e.cut {
            lines.push(format!("{}\t{}\tcut (kept last {} of {} bytes)", e.name, e.bytes, e.bytes, e.original));
        } else {
            lines.push(format!("{}\t{}", e.name, e.bytes));
        }
    }
    for (n, s) in sel.skipped.iter().zip(&sel.skipped_sizes) {
        lines.push(format!("{n}\t{s}\tskipped (over budget)"));
    }
    format!("{}\n", lines.join("\n"))
}

pub fn decode_text(bytes: &[u8]) -> String {
    if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        let units: Vec<u16> = bytes[2..].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&units);
    }
    String::from_utf8_lossy(bytes.strip_prefix(&[0xEF, 0xBB, 0xBF][..]).unwrap_or(bytes)).into_owned()
}

pub fn filter_events(text: &str) -> String {
    let mut blocks: Vec<String> = vec![];
    for line in text.lines() {
        if line.starts_with("Event[") || blocks.is_empty() {
            blocks.push(String::new());
        }
        let last = blocks.last_mut().unwrap();
        last.push_str(line);
        last.push('\n');
    }
    blocks
        .into_iter()
        .filter(|b| {
            let low = b.to_lowercase();
            PROCESS_NAMES.iter().any(|n| low.contains(n))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn wer_folder_ok(name: &str) -> bool {
    name.starts_with("AppCrash_Orrery") || name.starts_with("AppCrash_orrery")
}

pub fn dump_ok(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    low.starts_with("orrery") && low.ends_with(".dmp")
}

pub fn mac_report_ok(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    ["orrery", "orrery-core", "orrery-shell"].iter().any(|p| low.starts_with(p)) && (low.ends_with(".ips") || low.ends_with(".crash"))
}

pub struct Roots {
    pub logs: PathBuf,
    pub home: PathBuf,
    pub local_app_data: Option<PathBuf>,
    pub platform: String,
}

fn recent(path: &Path, now: SystemTime) -> bool {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .is_ok_and(|t| now.duration_since(t).map_or(true, |d| d <= Duration::from_secs(MAX_AGE_DAYS * 86_400)))
}

fn mtime(path: &Path) -> SystemTime {
    std::fs::metadata(path).and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH)
}

fn read_tail(path: &Path, max: u64) -> Option<Vec<u8>> {
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(len.saturating_sub(max))).ok()?;
    let mut buf = vec![];
    f.read_to_end(&mut buf).ok()?;
    Some(buf)
}

fn mask(text: &str, roots: &Roots) -> String {
    core_desk::claude::mask::mask_hook_text(text, &roots.home.to_string_lossy(), &roots.platform)
}

fn read_masked(path: &Path, roots: &Roots) -> Option<String> {
    Some(mask(&decode_text(&read_tail(path, LIMIT)?), roots))
}

fn list_dir(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir).map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).collect()).unwrap_or_default()
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

pub fn log_candidates(roots: &Roots) -> Vec<Candidate> {
    let mut files: Vec<PathBuf> = list_dir(&roots.logs).into_iter().filter(|p| p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("log"))).collect();
    files.sort_by_key(|p| std::cmp::Reverse(mtime(p)));
    files
        .into_iter()
        .filter_map(|p| Some(Candidate { name: format!("logs/{}", file_name(&p)), kind: "log", body: Body::Text(read_masked(&p, roots)?) }))
        .collect()
}

pub fn crash_candidates(roots: &Roots, events: Option<String>, now: SystemTime) -> Vec<Candidate> {
    let mut out = vec![];
    if let Some(text) = events.map(|t| mask(&filter_events(&t), roots)).filter(|t| !t.trim().is_empty()) {
        out.push(Candidate { name: "crashes/events.txt".into(), kind: "crash", body: Body::Text(text) });
    }
    for p in crate::crash::list(&roots.logs).into_iter().rev().filter(|p| recent(p, now)) {
        if let Some(text) = read_masked(&p, roots) {
            out.push(Candidate { name: format!("{}/{}", crate::crash::DIR, file_name(&p)), kind: "crash", body: Body::Text(text) });
        }
    }
    if let Some(local) = &roots.local_app_data {
        for sub in ["ReportArchive", "ReportQueue"] {
            let mut dirs: Vec<PathBuf> = list_dir(&local.join("Microsoft").join("Windows").join("WER").join(sub))
                .into_iter()
                .filter(|d| d.is_dir() && wer_folder_ok(&file_name(d)))
                .collect();
            dirs.sort_by_key(|p| std::cmp::Reverse(mtime(p)));
            for d in dirs {
                let wer = d.join("Report.wer");
                if !recent(&wer, now) {
                    continue;
                }
                if let Some(text) = read_masked(&wer, roots) {
                    out.push(Candidate { name: format!("crashes/{}/Report.wer", file_name(&d)), kind: "crash", body: Body::Text(text) });
                }
            }
        }
    }
    if roots.platform == "darwin" {
        let mut files: Vec<PathBuf> = list_dir(&roots.home.join("Library").join("Logs").join("DiagnosticReports"))
            .into_iter()
            .filter(|p| p.is_file() && mac_report_ok(&file_name(p)) && recent(p, now))
            .collect();
        files.sort_by_key(|p| std::cmp::Reverse(mtime(p)));
        for p in files {
            if let Some(text) = read_masked(&p, roots) {
                out.push(Candidate { name: format!("crashes/{}", file_name(&p)), kind: "crash", body: Body::Text(text) });
            }
        }
    }
    out
}

pub fn dump_candidates(roots: &Roots) -> Vec<Candidate> {
    let Some(local) = &roots.local_app_data else { return vec![] };
    let mut files: Vec<PathBuf> = list_dir(&local.join("CrashDumps")).into_iter().filter(|p| p.is_file() && dump_ok(&file_name(p))).collect();
    files.sort_by_key(|p| std::cmp::Reverse(mtime(p)));
    files
        .into_iter()
        .filter_map(|p| {
            let n = std::fs::metadata(&p).ok()?.len();
            Some(Candidate { name: format!("dumps/{}", file_name(&p)), kind: "dump", body: Body::File(p.clone(), n) })
        })
        .collect()
}

pub fn assemble(report: String, errors: &str, crashes: Vec<Candidate>, logs: Vec<Candidate>, dumps: Vec<Candidate>, roots: &Roots) -> Vec<Candidate> {
    let mut out = vec![Candidate { name: "report.txt".into(), kind: "report", body: Body::Text(report) }];
    let errors: String = errors.chars().take(MAX_ERRORS).collect();
    if !errors.trim().is_empty() {
        out.push(Candidate { name: "page-errors.txt".into(), kind: "report", body: Body::Text(mask(&errors, roots)) });
    }
    out.extend(crashes);
    out.extend(logs);
    out.extend(dumps);
    out
}

#[cfg(windows)]
fn events_text() -> Option<String> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    let query = "*[System[(EventID=1000 or EventID=1001) and TimeCreated[timediff(@SystemTime) <= 2592000000]]]";
    let mut child = Command::new("wevtutil")
        .args(["qe", "Application", &format!("/q:{query}"), "/f:text", "/rd:true", "/c:200"])
        .creation_flags(0x0800_0000)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut buf = vec![];
        let _ = stdout.read_to_end(&mut buf);
        buf
    });
    let start = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() < EVENTS_TIMEOUT => std::thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
        }
    }
    Some(decode_text(&reader.join().ok()?))
}

#[cfg(not(windows))]
fn events_text() -> Option<String> {
    None
}

fn roots(core: &HostCore) -> Roots {
    Roots {
        logs: core.data_dir.clone(),
        home: PathBuf::from(std::env::var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_default()),
        local_app_data: std::env::var_os("LOCALAPPDATA").map(PathBuf::from),
        platform: crate::ipc::files::platform().to_owned(),
    }
}

fn gather(core: &HostCore, page: &str, errors: &str, dumps: bool) -> Vec<Candidate> {
    let r = roots(core);
    let report = crate::ipc::files::report(core, page);
    let crashes = crash_candidates(&r, events_text(), SystemTime::now());
    let dump_list = if dumps { dump_candidates(&r) } else { vec![] };
    assemble(report, errors, crashes, log_candidates(&r), dump_list, &r)
}

pub fn write_zip(sel: &Selection, manifest_text: &str, out: &Path) -> std::io::Result<u64> {
    let file = std::fs::File::create(out)?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let io = |e: zip::result::ZipError| std::io::Error::other(e.to_string());
    for e in &sel.entries {
        zip.start_file(e.name.as_str(), opts).map_err(io)?;
        match &e.chosen {
            Chosen::Text(t) => zip.write_all(t.as_bytes())?,
            Chosen::File(p) => {
                std::io::copy(&mut std::fs::File::open(p)?, &mut zip)?;
            }
        }
    }
    zip.start_file("manifest.txt", opts).map_err(io)?;
    zip.write_all(manifest_text.as_bytes())?;
    zip.finish().map_err(io)?;
    Ok(std::fs::metadata(out)?.len())
}

pub fn preview(core: &HostCore) -> Value {
    let items: Vec<Value> = gather(core, "", "", true).iter().map(|c| json!({"name": c.name, "bytes": body_len(&c.body), "kind": c.kind})).collect();
    json!({"ok": true, "items": items, "limit": LIMIT})
}

pub fn save(core: &HostCore, req: &Value) -> Value {
    let page = crate::ipc::files::page_report(req.get("page").unwrap_or(&Value::Null));
    let errors = req.get("errors").and_then(Value::as_str).unwrap_or("");
    let dumps = req.get("dumps").and_then(Value::as_bool).unwrap_or(false);
    let stamp = core_desk::util::local_file_stamp();
    let Some(path) = crate::ipc::files::save_dialog(core, &format!("orrery-bugreport-{stamp}.zip"), "Zip", &["zip"]) else { return json!({"ok": false, "code": "cancel"}) };
    let sel = select(gather(core, &page, errors, dumps), LIMIT);
    let text = manifest(&sel, LIMIT);
    let Ok(bytes) = write_zip(&sel, &text, &path) else { return json!({"ok": false, "code": "io"}) };
    let _ = core.ui().reveal(&path);
    json!({"ok": true, "path": path.to_string_lossy(), "bytes": bytes, "files": sel.entries.len() + 1, "cut": sel.cut, "skipped": sel.skipped})
}

#[cfg(test)]
mod tests;
