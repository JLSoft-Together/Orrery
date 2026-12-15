use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{json, Value};

use super::guard::{self, Plat};
use crate::core::{HostCore, ShellKind};
use crate::testing::{lock, temp_core, FakeUi, FakeWorkspace};
use crate::ui::UserDir;

fn wired(tag: &str) -> (Arc<HostCore>, Arc<FakeUi>, PathBuf) {
    let (core, dir) = temp_core(tag);
    let ui = Arc::new(FakeUi::new());
    core.attach(ui.clone(), ShellKind::Page(Arc::new(FakeWorkspace::new())));
    (core, ui, dir)
}

fn scratch_base() -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    match home {
        Some(h) if cfg!(target_os = "macos") => h.join("Library").join("Caches"),
        Some(h) if cfg!(target_os = "linux") => h.join(".cache"),
        _ => std::env::temp_dir(),
    }
}

fn scratch(tag: &str) -> String {
    let base = scratch_base().join(format!("orrery-disk-{tag}-{}-{}", std::process::id(), crate::config::random_hex(4)));
    std::fs::create_dir_all(&base).unwrap();
    let real = std::fs::canonicalize(&base).unwrap();
    guard::plain_canonical(&real.to_string_lossy(), Plat::host()).unwrap()
}

fn write(root: &str, rel: &str, n: usize) -> PathBuf {
    let p = Path::new(root).join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, vec![7u8; n]).unwrap();
    p
}

#[test]
fn disk_dispatch_covers_every_channel_and_refuses_others() {
    let (core, _ui, dir) = wired("disk-dispatch");
    for c in super::channels() {
        assert!(super::handles(c), "{c}");
    }
    assert!(!super::handles("ccm:nope"));
    assert!(super::dispatch(&core, "ccm:nope", &[]).is_err());
    assert!(super::dispatch(&core, "ccm:diskmap-status", &[]).is_err());
    assert!(super::dispatch(&core, "ccm:sys-sample", &[]).is_ok());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn disk_clean_deletes_only_after_the_confirm_answers_ok() {
    let (core, ui, dir) = wired("disk-clean");
    let root = scratch("clean");
    lock(&ui.dirs).push((UserDir::Home, PathBuf::from(guard::join(&root, "home", Plat::host()))));
    write(&root, "proj/package.json", 20);
    write(&root, "proj/node_modules/lib/index.js", 3000);
    let target = guard::normalize(&guard::join(&root, "proj/node_modules", Plat::host()), Plat::host());
    let scan = super::dispatch(&core, "ccm:diskclean-scan", &[json!({ "ids": ["node_modules"], "roots": [root] })]).unwrap();
    let found: Vec<&Value> = scan["items"].as_array().unwrap().iter().filter(|i| i["path"] == json!(target)).collect();
    assert_eq!(found.len(), 1, "{scan}");
    let delete = || super::dispatch(&core, "ccm:diskclean-delete", &[json!({ "paths": [target], "permanent": true })]).unwrap();

    ui.answer_confirm(Some(1));
    let no = delete();
    assert_eq!(no["cancelled"], json!(true), "{no}");
    assert!(Path::new(&target).exists());
    assert_eq!(lock(&ui.confirms).len(), 1);

    ui.answer_confirm(Some(0));
    let yes = delete();
    assert_eq!(yes["done"].as_array().map(Vec::len), Some(1), "{yes}");
    assert!(!Path::new(&target).exists());
    assert_eq!(lock(&ui.confirms).len(), 3);
    super::stop(&core);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(dir);
}

#[cfg(unix)]
fn fake_engine(bin: &Path, root: &str) {
    use std::os::unix::fs::PermissionsExt;
    let reply = json!({ "index": { "roots": [root] }, "path": root, "size": 5, "total": 0, "items": [] }).to_string();
    let script = format!(
        "#!/bin/sh\necho '{{\"ready\":true}}'\nwhile IFS= read -r line; do\n  id=$(printf '%s' \"$line\" | sed -n 's/.*\"id\":\\([0-9]*\\).*/\\1/p')\n  [ -z \"$id\" ] && continue\n  printf '{{\"id\":%s,\"ok\":true,\"value\":%s}}\\n' \"$id\" '{reply}'\ndone\n"
    );
    std::fs::write(bin, script).unwrap();
    std::fs::set_permissions(bin, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(unix)]
#[test]
fn mcp_propose_delete_asks_and_deletes_only_on_ok() {
    let (core, ui, dir) = wired("disk-mcp");
    let root = scratch("mcp");
    lock(&ui.dirs).push((UserDir::Home, PathBuf::from(guard::join(&root, "home", Plat::host()))));
    fake_engine(&core.core_bin, &root);
    super::map::manage(&core);
    let victim = write(&root, "junk/old.bin", 10);
    let victim_s = victim.to_string_lossy().into_owned();
    let req = json!({ "tool": "disk_propose_delete", "paths": [victim_s], "reason": "old build output", "permanent": true, "name": "agent-1" });

    ui.answer_confirm(Some(1));
    let no = crate::hosts::call(&core, None, "mcpDesk.disk", &req).unwrap().unwrap();
    assert_eq!(no["cancelled"], json!(true), "{no}");
    assert!(victim.exists());
    let asked = lock(&ui.confirms).clone();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].detail.contains("old build output"), "{:?}", asked[0]);

    ui.answer_confirm(Some(0));
    let yes = crate::hosts::call(&core, None, "mcpDesk.disk", &req).unwrap().unwrap();
    assert_eq!(yes["done"].as_array().map(Vec::len), Some(1), "{yes}");
    assert!(!victim.exists());
    assert_eq!(lock(&ui.confirms).len(), 3);
    super::stop(&core);
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn mcp_disk_without_a_map_is_unavailable() {
    let (core, _ui, dir) = wired("disk-mcp-none");
    let r = crate::hosts::call(&core, None, "mcpDesk.disk", &json!({ "tool": "disk_usage" })).unwrap().unwrap();
    assert_eq!(r, json!({ "ok": false, "error": "unavailable" }));
    let _ = std::fs::remove_dir_all(dir);
}
