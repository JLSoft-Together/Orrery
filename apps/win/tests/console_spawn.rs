use std::fs;
use std::path::{Path, PathBuf};

#[path = "../build_version.rs"]
mod build_version;

const SKIP_CRATES: [&str; 3] = ["ffi-swift", "layer-rules", "core-pty"];
const HIDE_FLAGS: [&str; 3] = ["0x0800_0000", "CREATE_NO_WINDOW", "0x0000_0008"];
const HIDE_HELPERS: [&str; 2] = ["hide(&mut ", "hidden("];
const WINDOW: usize = 25;

const ALLOWED: [(&str, &str, &str); 12] = [
    ("win/src/vm/git_exec.rs", "Command::new(\"kill\")", "cfg(not(windows))"),
    ("core/crates/core-monitor/src/native/launch.rs", "Command::new(&file)", "external terminal opened on owner click: CREATE_NEW_CONSOLE on purpose"),
    ("win/src/e2e/sys.rs", "Command::new(\"ps\")", "cfg(not(windows))"),
    ("core/crates/host-core/src/hosts/extra.rs", "/usr/sbin/ioreg", "macOS only"),
    ("core/crates/host-core/src/remote/config.rs", "/usr/sbin/scutil", "macOS only"),
    ("core/crates/host-core/src/mac_env.rs", "Command::new(&shell)", "macOS login shell PATH probe"),
    ("core/crates/host-core/src/update/plan.rs", "Command::new(cmd)", "SysRunner runs only the macOS dmg plan"),
    ("core/crates/host-core/src/update/plan.rs", "Command::new(file)", "SysRunner runs only the macOS dmg plan"),
    ("core/crates/core-desk/src/power/native.rs", "/usr/bin/caffeinate", "macOS only"),
    ("core/crates/core-desk/src/power/native.rs", "/usr/bin/pmset", "macOS only"),
    ("core/crates/core-procs/src/deadline.rs", "Command::new(file)", "run_with_deadline callers are macOS only"),
    ("core/crates/core-bridge/src/statusline.rs", "Command::new(\"/bin/sh\")", "unix branch"),
];

fn apps_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n != "tests") {
                rs_files(&p, out);
            }
        } else if p.extension().is_some_and(|x| x == "rs") {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if name != "tests.rs" && !name.ends_with("_tests.rs") {
                out.push(p);
            }
        }
    }
}

fn scanned() -> Vec<(String, String)> {
    let apps = apps_dir();
    let mut dirs = vec![apps.join("win").join("src")];
    for e in fs::read_dir(apps.join("core").join("crates")).expect("crates").flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if !SKIP_CRATES.contains(&name.as_str()) {
            dirs.push(e.path().join("src"));
        }
    }
    let mut files = Vec::new();
    for d in dirs {
        rs_files(&d, &mut files);
    }
    files
        .into_iter()
        .map(|p| {
            let rel = p.strip_prefix(&apps).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            (rel, fs::read_to_string(&p).expect("read"))
        })
        .collect()
}

fn production_lines(text: &str) -> Vec<&str> {
    let lines: Vec<&str> = text.lines().collect();
    let end = lines.windows(2).position(|w| w[0].trim() == "#[cfg(test)]" && w[1].trim_start().starts_with("mod ")).unwrap_or(lines.len());
    lines[..end].to_vec()
}

fn hidden_near(lines: &[&str], i: usize) -> bool {
    let from = i.saturating_sub(2);
    let to = (i + WINDOW).min(lines.len());
    lines[from..to].iter().any(|l| (l.contains("creation_flags(") && HIDE_FLAGS.iter().any(|f| l.contains(f))) || HIDE_HELPERS.iter().any(|h| l.contains(h)))
}

fn spawn_sites() -> Vec<(String, usize, String, bool)> {
    let mut out = Vec::new();
    for (rel, text) in scanned() {
        let lines = production_lines(&text);
        for (i, line) in lines.iter().enumerate() {
            if line.contains("Command::new(") && !line.contains("ShellCommand::new(") {
                out.push((rel.clone(), i + 1, line.trim().to_owned(), hidden_near(&lines, i)));
            }
        }
    }
    out
}

fn allowed(rel: &str, line: &str) -> bool {
    ALLOWED.iter().any(|(f, needle, _)| rel == *f && line.contains(needle))
}

#[test]
fn every_console_child_spawn_hides_its_window() {
    let bad: Vec<String> = spawn_sites()
        .into_iter()
        .filter(|(rel, _, line, hidden)| !hidden && !allowed(rel, line))
        .map(|(rel, n, line, _)| format!("{rel}:{n}: {line}"))
        .collect();
    assert!(bad.is_empty(), "spawn without CREATE_NO_WINDOW (use the crate hide helper or allowlist with a reason):\n{}", bad.join("\n"));
}

#[test]
fn console_spawn_allowlist_has_no_stale_entries() {
    let sites = spawn_sites();
    for (f, needle, why) in ALLOWED {
        assert!(!why.is_empty());
        assert!(sites.iter().any(|(rel, _, line, _)| rel == f && line.contains(needle)), "stale allowlist entry {f} {needle}");
    }
}

#[test]
fn hide_helpers_set_create_no_window() {
    for (rel, text) in scanned() {
        let lines = production_lines(&text);
        for (i, line) in lines.iter().enumerate() {
            let t = line.trim_start();
            let helper = (t.starts_with("fn hide(") || t.starts_with("pub fn hidden(") || t.starts_with("fn hidden(")) && t.contains("Command");
            if helper {
                let body = &lines[i..(i + 10).min(lines.len())];
                assert!(body.iter().any(|l| l.contains("0x0800_0000") || l.contains("CREATE_NO_WINDOW")), "{rel}:{} helper does not set CREATE_NO_WINDOW", i + 1);
            }
        }
    }
}

#[test]
fn release_exe_uses_the_gui_subsystem() {
    let main = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("main.rs")).expect("main.rs");
    let first = main.lines().next().unwrap_or_default().replace(' ', "");
    assert_eq!(first, "#![cfg_attr(not(debug_assertions),windows_subsystem=\"windows\")]");
}

#[test]
fn exe_version_comes_from_the_shared_version_json() {
    let v = build_version::from_json(r#"{ "version": "5.0.0-preview.3", "source": "4.1.1", "winFile": "5.0.0.3" }"#).expect("version");
    assert_eq!((v.text.as_str(), v.parts), ("5.0.0-preview.3", [5, 0, 0, 3]));
    let stable = build_version::from_json(r#"{"version":"5.0.0","winFile":"5.0.0.65535"}"#).expect("stable");
    assert_eq!((stable.text.as_str(), stable.parts), ("5.0.0", [5, 0, 0, 65535]));
    let no_file = build_version::from_json(r#"{"version":"5.1.2-preview.9"}"#).expect("no winFile");
    assert_eq!(no_file.parts, [5, 1, 2, 0]);
    assert!(build_version::from_json(r#"{"source":"4.1.1"}"#).is_none());
    assert!(build_version::from_json(r#"{"version":"5.0.0","winFile":"5.0.0.70000"}"#).is_some_and(|v| v.parts == [5, 0, 0, 0]));
    let cargo = build_version::from_cargo("0.1.0");
    assert_eq!((cargo.text.as_str(), cargo.parts), ("0.1.0", [0, 1, 0, 0]));
    let shipped = fs::read_to_string(apps_dir().join("core").join("version.json")).expect("version.json");
    assert!(build_version::from_json(&shipped).is_some_and(|v| v.parts[0] >= 5 && !v.text.is_empty()));
}
