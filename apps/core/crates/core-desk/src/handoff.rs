use crate::claude::mask::mask_hook_text;
use crate::mcp::paths::{real_of, strip_verbatim};
use crate::util::{is_inside_or_same, path_str};
use crate::{arg, js, Desk, DeskEnv};
use serde_json::{json, Value};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

pub const MODULE: &str = "handoff";
pub const LIST_MAX: usize = 5;
pub const PREVIEW_LINES: usize = 15;
pub const LINE_MAX: usize = 200;
pub const READ_MAX: u64 = 32 * 1024;
pub const REAL_PATHS_MAX: usize = 200;
const PATH_MAX: usize = 4096;

#[derive(Debug, Clone, PartialEq)]
pub struct HandoffFile {
    pub name: String,
    pub modified_ms: u64,
    pub bytes: u64,
}

pub fn is_handoff_name(name: &str) -> bool {
    name.len() <= 200
        && name.starts_with("HANDOFF")
        && name.ends_with(".md")
        && !name.contains(['/', '\\', '\0'])
        && !name.contains("..")
}

fn project_dir(v: &Value) -> Option<PathBuf> {
    let s = v.as_str().filter(|s| !s.is_empty() && s.len() <= PATH_MAX && crate::claude::is_absolute(s))?;
    if s.starts_with("//") || s.starts_with("\\\\") {
        return None;
    }
    Some(PathBuf::from(s))
}

fn planning_dir(project: &Path) -> Option<PathBuf> {
    let real = fs::canonicalize(project.join(".planning")).ok().map(strip_verbatim)?;
    let root = fs::canonicalize(project).ok().map(strip_verbatim)?;
    is_inside_or_same(&path_str(&root), &path_str(&real)).then_some(real)
}

pub fn list_in(dir: &Path) -> Vec<HandoffFile> {
    let Ok(rd) = fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<HandoffFile> = rd
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            if !is_handoff_name(&name) {
                return None;
            }
            let meta = fs::symlink_metadata(e.path()).ok()?;
            if !meta.is_file() {
                return None;
            }
            let ms = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64;
            Some(HandoffFile { name, modified_ms: ms, bytes: meta.len() })
        })
        .collect();
    out.sort_by(|a, b| b.modified_ms.cmp(&a.modified_ms).then_with(|| a.name.cmp(&b.name)));
    out.truncate(LIST_MAX);
    out
}

pub fn preview_text(raw: &str, home: &str, platform: &str) -> Vec<String> {
    raw.lines()
        .take(PREVIEW_LINES)
        .map(|l| js::slice(&mask_hook_text(l.trim_end(), home, platform), LINE_MAX))
        .collect()
}

pub fn preview_in(dir: &Path, name: &str, home: &str, platform: &str) -> Option<Vec<String>> {
    if !is_handoff_name(name) {
        return None;
    }
    let file = dir.join(name);
    let meta = fs::symlink_metadata(&file).ok()?;
    if !meta.is_file() {
        return None;
    }
    let mut buf = Vec::new();
    fs::File::open(&file).ok()?.take(READ_MAX).read_to_end(&mut buf).ok()?;
    Some(preview_text(&String::from_utf8_lossy(&buf), home, platform))
}

pub fn real_paths(paths: &[Value]) -> Value {
    let mut out = serde_json::Map::new();
    for v in paths.iter().take(REAL_PATHS_MAX) {
        let Some(p) = v.as_str().filter(|s| !s.is_empty() && s.len() <= PATH_MAX && crate::claude::is_absolute(s)) else { continue };
        if p.starts_with("//") || p.starts_with("\\\\") {
            continue;
        }
        if let Some(real) = real_of(p) {
            if real != p {
                out.insert(p.to_owned(), Value::String(real));
            }
        }
    }
    Value::Object(out)
}

fn home() -> String {
    std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_default()
}

pub fn register(desk: &mut Desk, _env: &DeskEnv) {
    desk.on(MODULE, "ccm:handoff-list", |_, args| {
        let Some(dir) = project_dir(arg(args, 0)).and_then(|p| planning_dir(&p)) else { return Ok(json!([])) };
        let items: Vec<Value> = list_in(&dir).into_iter().map(|f| json!({"name": f.name, "modifiedAt": f.modified_ms, "bytes": f.bytes})).collect();
        Ok(Value::Array(items))
    });
    desk.on(MODULE, "ccm:handoff-preview", |_, args| {
        let name = arg(args, 1).as_str().unwrap_or("");
        let lines = project_dir(arg(args, 0)).and_then(|p| planning_dir(&p)).and_then(|d| preview_in(&d, name, &home(), crate::cmdhist::platform()));
        Ok(match lines {
            Some(l) => json!({"ok": true, "lines": l}),
            None => json!({"ok": false}),
        })
    });
    desk.on(MODULE, "ccm:real-paths", |_, args| {
        Ok(match arg(args, 0) {
            Value::Array(a) => real_paths(a),
            _ => json!({}),
        })
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ccm-handoff-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn names_are_restricted() {
        assert!(is_handoff_name("HANDOFF-2026-12-15.md"));
        assert!(!is_handoff_name("../HANDOFF.md"));
        assert!(!is_handoff_name("HANDOFF/a.md"));
        assert!(!is_handoff_name("notes.md"));
        assert!(!is_handoff_name("HANDOFF.txt"));
        assert!(!is_handoff_name("HANDOFF..md"));
    }

    #[test]
    fn lists_newest_five_and_skips_others() {
        let d = temp("list");
        for i in 0..7 {
            fs::write(d.join(format!("HANDOFF-{i}.md")), "x").unwrap();
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        fs::write(d.join("PLAN.md"), "x").unwrap();
        let list = list_in(&d);
        assert_eq!(list.len(), 5);
        assert_eq!(list[0].name, "HANDOFF-6.md");
        assert!(list.iter().all(|f| f.name.starts_with("HANDOFF")));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn preview_cuts_to_15_lines_and_masks() {
        let mut text = String::from("token=abcdef123456\n");
        for i in 0..30 {
            text.push_str(&format!("line {i}\n"));
        }
        let lines = preview_text(&text, "", "darwin");
        assert_eq!(lines.len(), PREVIEW_LINES);
        assert!(lines[0].contains("••••"));
        assert!(!lines[0].contains("abcdef123456"));
    }

    #[test]
    fn preview_rejects_bad_names_and_symlinks() {
        let d = temp("prev");
        fs::write(d.join("HANDOFF-a.md"), "hello\nworld").unwrap();
        assert_eq!(preview_in(&d, "HANDOFF-a.md", "", "darwin"), Some(vec!["hello".into(), "world".into()]));
        assert_eq!(preview_in(&d, "../secret", "", "darwin"), None);
        assert_eq!(preview_in(&d, "HANDOFF-missing.md", "", "darwin"), None);
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/etc/hosts", d.join("HANDOFF-link.md")).unwrap();
            assert_eq!(preview_in(&d, "HANDOFF-link.md", "", "darwin"), None);
            assert!(list_in(&d).iter().all(|f| f.name != "HANDOFF-link.md"));
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn real_paths_resolves_symlinks_only_when_different() {
        let d = temp("real");
        let d = fs::canonicalize(&d).unwrap();
        fs::write(d.join("a.txt"), "x").unwrap();
        #[cfg(unix)]
        let file = path_str(&d.join("a.txt"));
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(d.join("a.txt"), d.join("b.txt")).unwrap();
            let link = path_str(&d.join("b.txt"));
            let out = real_paths(&[json!(link.clone()), json!(file.clone()), json!("relative/x"), json!(7)]);
            assert_eq!(out[&link], json!(file));
            assert!(out.get(&file).is_none());
            assert_eq!(out.as_object().unwrap().len(), 1);
        }
        let _ = fs::remove_dir_all(&d);
    }
}
