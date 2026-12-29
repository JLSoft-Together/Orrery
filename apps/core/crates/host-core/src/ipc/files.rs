use std::path::{Path, PathBuf};

use core_desk::preview::paths::{dirname, is_within};
use serde_json::{json, Value};

use crate::preview::grants::is_fs_root;
use crate::preview::host::pane_roots;
use crate::ui::{Pick, SaveAs, UserDir};
use crate::HostCore;

pub const CHANNELS: [&str; 8] = ["ccm:preview-url", "ccm:open-path", "ccm:reveal", "ccm:pick-file", "ccm:pick-files", "ccm:logs", "ccm:bug-report-preview", "ccm:bug-report-save"];

const MAX_PICKED: usize = 50;
const MAX_PAGE_REPORT: usize = 20_000;
const LOG_TAIL_BYTES: u64 = 256 * 1024;
const LOG_FILES: [&str; 2] = [crate::log::FILE, "pty.log"];

const EXECUTABLE_EXT: [&str; 42] = [
    "exe", "com", "bat", "cmd", "msi", "msp", "scr", "pif", "cpl", "msc", "lnk", "url", "reg", "inf", "hta", "jar", "appref-ms", "ps1", "psm1", "psd1", "vbs", "vbe", "js", "jse", "wsf", "wsh", "py", "pyw", "pl", "rb", "app",
    "command", "tool", "sh", "bash", "zsh", "pkg", "dmg", "workflow", "terminal", "scpt", "applescript",
];

pub fn handles(channel: &str) -> bool {
    CHANNELS.contains(&channel)
}

pub fn is_executable(file: &str) -> bool {
    let ext = Path::new(file).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
    EXECUTABLE_EXT.contains(&ext.as_str())
}

fn arg(args: &[Value], i: usize) -> &Value {
    args.get(i).unwrap_or(&Value::Null)
}

fn start_dir(near: &Value) -> Option<PathBuf> {
    let p = PathBuf::from(near.as_str()?);
    (p.is_absolute() && p.is_dir()).then_some(p)
}

fn filters(name: &str, exts: &[&str]) -> Vec<(String, Vec<String>)> {
    vec![(name.to_owned(), exts.iter().map(|e| (*e).to_owned()).collect())]
}

fn allowed(core: &HostCore, path: &Value) -> Option<(String, Vec<String>)> {
    let gate = &core.preview()?.gate;
    let roots = |_fresh: bool| pane_roots(core);
    gate.allowed(&roots, path, false)
}

fn project_of(core: &HostCore, root: &Value, page: &str) -> Option<String> {
    allowed(core, root).map(|(r, _)| r).filter(|r| !is_fs_root(r) && is_within(r, page))
}

fn preview_url(core: &HostCore, path: &Value, project: &Value) -> Value {
    let Some((real, _)) = allowed(core, path) else { return Value::Null };
    let roots = match project_of(core, project, &real) {
        Some(root) => vec![root],
        None => core.preview().map_or_else(Vec::new, |p| p.gate.write_roots(&|_fresh: bool| pane_roots(core))),
    };
    let Some(server) = crate::preview::serve::server() else { return Value::Null };
    server.target_for(&real, &roots).map_or(Value::Null, |t| json!({"url": t.url, "root": t.root, "token": t.token, "origin": server.origin()}))
}

fn open_path(core: &HostCore, path: &Value) -> Value {
    let Some((real, _)) = allowed(core, path).filter(|(r, _)| !is_executable(r)) else { return json!("denied") };
    if core.ui().open_path(Path::new(&real)) {
        json!("ok")
    } else {
        json!("failed")
    }
}

fn reveal(core: &HostCore, path: &Value) -> Value {
    let Some((real, _)) = allowed(core, path) else { return json!(false) };
    json!(core.ui().reveal(Path::new(&real)))
}

fn pick_file(core: &HostCore, kind: &Value, near: &Value) -> Value {
    let filters = if kind.as_str() == Some("html") { filters("HTML", &["html", "htm"]) } else { Vec::new() };
    let req = Pick { title: None, folder: false, multiple: false, start: start_dir(near), filters, create_dirs: false };
    let Some(file) = core.ui().pick(&req).and_then(|v| v.into_iter().next()).map(|p| p.to_string_lossy().into_owned()) else { return Value::Null };
    if let Some(p) = core.preview() {
        p.gate.grants.add(&dirname(&file));
    }
    json!(file)
}

fn pick_files(core: &HostCore) -> Value {
    let req = Pick { title: None, folder: false, multiple: true, start: None, filters: Vec::new(), create_dirs: false };
    let picked = core.ui().pick(&req).unwrap_or_default();
    json!(picked.into_iter().take(MAX_PICKED).map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>())
}

pub fn tail_of(file: &Path) -> String {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = std::fs::File::open(file) else { return "(missing)".into() };
    let len = f.metadata().map_or(0, |m| m.len());
    let _ = f.seek(SeekFrom::Start(len.saturating_sub(LOG_TAIL_BYTES)));
    let mut buf = Vec::new();
    if f.read_to_end(&mut buf).is_err() {
        return "(missing)".into();
    }
    String::from_utf8_lossy(&buf).into_owned()
}

pub fn page_report(raw: &Value) -> String {
    raw.as_str().map_or_else(String::new, |s| s.chars().take(MAX_PAGE_REPORT).collect())
}

pub fn platform() -> &'static str {
    match std::env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        other => other,
    }
}

fn home() -> String {
    std::env::var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_default()
}

pub fn build_report(head: &[String], page: &str, logs: &[(&str, String)], home: &str, platform: &str) -> String {
    let mut sections = vec![head.join("\n")];
    if !page.is_empty() {
        sections.push(format!("## Diagnostics\n{page}"));
    }
    for (name, text) in logs {
        sections.push(format!("## {name}\n{}", text.trim_end()));
    }
    format!("{}\n", core_desk::claude::mask::mask_hook_text(&sections.join("\n\n"), home, platform))
}

pub fn save_dialog(core: &HostCore, name: &str, filter: &str, exts: &[&str]) -> Option<PathBuf> {
    let ui = core.ui();
    ui.save_as(&SaveAs { title: None, start: ui.user_dir(UserDir::Download), name: Some(name.to_owned()), filters: filters(filter, exts) })
}

pub fn report(core: &HostCore, page: &str) -> String {
    let generated = core_desk::util::iso_string(core_desk::util::now_ms());
    let head = vec![
        format!("Orrery {}{}", core.version, if cfg!(debug_assertions) { " dev" } else { "" }),
        format!("{}, {} {}, locale {}", core.bridge().runtime(), platform(), std::env::consts::ARCH, core.locale()),
        format!("collector port {}", core.port),
        format!("generated {generated}"),
    ];
    let logs: Vec<(&str, String)> = LOG_FILES.iter().map(|n| (*n, tail_of(&core.data_dir.join(n)))).collect();
    build_report(&head, page, &logs, &home(), platform())
}

fn logs(core: &HostCore, action: &Value, page: &Value) -> Value {
    let action = action.as_str().unwrap_or("");
    if action != "copy" && action != "save" {
        return Value::Null;
    }
    let text = report(core, &page_report(page));
    let ui = core.ui();
    if action == "copy" {
        return json!({"ok": ui.set_clipboard_text(&text)});
    }
    let stamp = core_desk::util::local_file_stamp();
    let Some(file) = save_dialog(core, &format!("agent-monitor-log-{stamp}.txt"), "Text", &["txt"]) else { return json!({"ok": false}) };
    if std::fs::write(&file, text).is_err() {
        return json!({"ok": false});
    }
    let _ = ui.reveal(&file);
    json!({"ok": true, "path": file.to_string_lossy()})
}

pub fn dispatch(core: &HostCore, channel: &str, args: &[Value]) -> Result<Value, String> {
    let a0 = arg(args, 0);
    Ok(match channel {
        "ccm:preview-url" => preview_url(core, a0, arg(args, 1)),
        "ccm:open-path" => open_path(core, a0),
        "ccm:reveal" => reveal(core, a0),
        "ccm:pick-file" => pick_file(core, a0, arg(args, 1)),
        "ccm:pick-files" => pick_files(core),
        "ccm:logs" => logs(core, a0, arg(args, 1)),
        "ccm:bug-report-preview" => crate::bug_report::preview(core),
        "ccm:bug-report-save" => crate::bug_report::save(core, a0),
        _ => return Err(format!("not ported: {channel}")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_channels_are_not_desk_channels() {
        let dir = std::env::temp_dir().join(format!("orrery-files-ipc-{}", std::process::id()));
        let desk = crate::desk_wire::boot(&crate::desk_wire::env_for(&dir, "1.0.0")).channels();
        for c in CHANNELS {
            assert!(!desk.iter().any(|d| d == c), "{c}");
            assert!(!crate::preview::ipc::handles(c), "{c}");
            assert!(handles(c));
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_page_is_served_from_its_repo_when_no_pane_runs() {
        let (core, dir) = crate::testing::temp_core("preview-repo");
        crate::preview::ipc::install(&core);
        let dir = PathBuf::from(core_desk::preview::paths::real_or_null(&dir.to_string_lossy()).unwrap());
        let (repo, pages) = (dir.join("repo"), dir.join("repo").join("pages"));
        std::fs::create_dir_all(&pages).unwrap();
        std::fs::write(pages.join("index.html"), b"x").unwrap();
        let ask = || preview_url(&core, &json!(pages.join("index.html").to_string_lossy()), &Value::Null)["root"].clone();
        assert_eq!(ask(), json!(pages.to_string_lossy()));
        core.preview().unwrap().gate.remember_repo(&repo.to_string_lossy(), &repo.to_string_lossy());
        assert_eq!(ask(), json!(repo.to_string_lossy()));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_page_is_served_from_the_project_it_was_opened_in() {
        let (core, dir) = crate::testing::temp_core("preview-project");
        crate::preview::ipc::install(&core);
        let dir = PathBuf::from(core_desk::preview::paths::real_or_null(&dir.to_string_lossy()).unwrap());
        let (site, pages, other) = (dir.join("site"), dir.join("site").join("pages"), dir.join("other"));
        std::fs::create_dir_all(&pages).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(pages.join("about.html"), b"x").unwrap();
        core.preview().unwrap().gate.remember_repo(&pages.to_string_lossy(), &pages.to_string_lossy());
        let ask = |root: &Path| dispatch(&core, "ccm:preview-url", &[json!(pages.join("about.html").to_string_lossy()), json!(root.to_string_lossy())]).unwrap()["root"].clone();
        assert_eq!(ask(&site), json!(site.to_string_lossy()));
        for bad in [dir.ancestors().last().unwrap(), &other, &dir.join("gone"), Path::new("site")] {
            assert_eq!(ask(bad), json!(pages.to_string_lossy()), "{}", bad.display());
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn executables_are_never_opened() {
        for f in ["/a/x.EXE", "/a/run.sh", "/a/Tool.app", "/a/s.command", "/a/x.ps1", "/a/i.dmg", "/a/k.js"] {
            assert!(is_executable(f), "{f}");
        }
        for f in ["/a/x.png", "/a/README.md", "/a/index.html", "/a/noext", "/a/doc.pdf"] {
            assert!(!is_executable(f), "{f}");
        }
    }

    #[test]
    fn the_page_report_is_capped_and_only_text() {
        assert_eq!(page_report(&json!("x".repeat(MAX_PAGE_REPORT + 5))).chars().count(), MAX_PAGE_REPORT);
        assert_eq!(page_report(&json!(5)), "");
        assert_eq!(page_report(&Value::Null), "");
    }

    #[test]
    fn the_report_joins_head_diagnostics_and_logs_and_masks_secrets() {
        let head = vec!["Orrery 4.0.1".to_owned(), "generated now".to_owned()];
        let logs = vec![("shell.log", "line\nAPI_KEY=abcdef123456\n\n".to_owned()), ("pty.log", "(missing)".to_owned())];
        let text = build_report(&head, "page /Users/me/p", &logs, "/Users/me", "darwin");
        assert!(text.starts_with("Orrery 4.0.1\ngenerated now\n\n## Diagnostics\npage "), "{text}");
        assert!(!text.contains("/Users/me/p"), "{text}");
        assert!(text.contains("## shell.log\nline\n"));
        assert!(!text.contains("abcdef123456"), "{text}");
        assert!(text.ends_with("## pty.log\n(missing)\n"));
        let bare = build_report(&head, "", &[], "/Users/me", "darwin");
        assert_eq!(bare, "Orrery 4.0.1\ngenerated now\n");
    }

    #[test]
    fn the_log_tail_keeps_the_end_of_a_big_file() {
        let dir = std::env::temp_dir().join(format!("orrery-files-tail-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("x.log");
        let mut body = vec![b'a'; LOG_TAIL_BYTES as usize];
        body.extend_from_slice(b"END");
        std::fs::write(&file, &body).unwrap();
        let tail = tail_of(&file);
        assert_eq!(tail.len(), LOG_TAIL_BYTES as usize);
        assert!(tail.ends_with("END"));
        assert_eq!(tail_of(&dir.join("gone.log")), "(missing)");
        let _ = std::fs::remove_dir_all(dir);
    }
}
