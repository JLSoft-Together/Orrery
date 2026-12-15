mod support;

use std::collections::BTreeSet;
use support::check::{
    check_manifest, deps, is_test_file, lock_majors, manifests, non_facade, pub_fns, read, repo, rs_files, scan, tokens_in,
};
use support::rules::{FACADE, FFI_LEAVES, INSTANCE_FILES, PURE, PURE_TOKENS, UI_TOKENS};

fn fail_on(errs: Vec<String>) {
    assert!(errs.is_empty(), "\n{}", errs.join("\n"));
}

fn crate_src(name: &str) -> std::path::PathBuf {
    repo().join("apps/core/crates").join(name).join("src")
}

#[test]
fn manifests_follow_edge_table() {
    let list = manifests();
    assert!(list.iter().any(|m| m.rule == "host-core"));
    assert!(list.iter().any(|m| m.rule == "apps/shell"));
    let errs = list.iter().flat_map(|m| check_manifest(&m.path.display().to_string(), &m.rule, &read(&m.path))).collect();
    fail_on(errs);
}

#[test]
fn checker_rejects_strange_and_forbidden_edges() {
    let host = "[package]\nname = \"host-core\"\n\n[dependencies]\nui-api = { path = \"../ui-api\" }\ntauri = \"2\"\nserde_json = \"1\"\n";
    let errs = check_manifest("host-core/Cargo.toml", "host-core", host);
    assert_eq!(errs.len(), 2, "{errs:?}");
    assert!(errs.iter().any(|e| e.starts_with("cạnh lạ host-core/Cargo.toml:5")), "{errs:?}");
    assert!(errs.iter().any(|e| e.starts_with("cạnh cấm host-core/Cargo.toml:6")), "{errs:?}");
    let pure = "[target.'cfg(unix)'.dependencies]\ntokio = \"1\"\n";
    assert_eq!(check_manifest("x", "core-vm", pure).len(), 1);
    assert_eq!(check_manifest("x", "core-new", "").len(), 1);
    let pty = "[dependencies]\nterm-proto = { path = \"../term-proto\" }\nhost-core = { path = \"../host-core\" }\n";
    assert_eq!(check_manifest("x", "core-pty", pty).len(), 1);
}

#[test]
fn shell_depends_on_host_core_by_path() {
    let text = read(&repo().join("apps/shell/Cargo.toml"));
    let d = deps(&text).expect("toml");
    assert!(d.iter().any(|d| d.name == "host-core" && d.internal));
}

#[test]
fn ui_free_crates_do_not_touch_ui() {
    let mut errs = Vec::new();
    for m in manifests().iter().filter(|m| !m.rule.starts_with("apps/") && m.rule != "layer-rules") {
        let files = rs_files(&crate_src(&m.rule));
        if FFI_LEAVES.contains(&m.rule.as_str()) {
            errs.extend(scan(&files, tokens_in(&["tauri::", "gpui::", "objc2_app_kit::", "wry::"])));
        } else {
            errs.extend(scan(&files, tokens_in(UI_TOKENS)));
        }
    }
    fail_on(errs);
}

#[test]
fn pure_crates_have_no_thread_or_io() {
    let errs = PURE.iter().flat_map(|c| scan(&rs_files(&crate_src(c)), tokens_in(PURE_TOKENS))).collect();
    fail_on(errs);
}

#[test]
fn only_core_instance_names_instance_files() {
    let mut files: Vec<_> = manifests()
        .iter()
        .filter(|m| !m.rule.starts_with("apps/") && m.rule != "core-instance" && m.rule != "layer-rules")
        .flat_map(|m| rs_files(&crate_src(&m.rule)))
        .collect();
    files.extend(rs_files(&repo().join("apps/shell/src")));
    files.extend(rs_files(&repo().join("apps/win/src")));
    files.retain(|f| !is_test_file(f));
    fail_on(scan(&files, tokens_in(INSTANCE_FILES)));
}

#[test]
fn ffi_swift_uses_only_facade() {
    fail_on(scan(&rs_files(&crate_src("ffi-swift")), non_facade));
}

#[test]
fn host_core_keeps_core_vm_in_service_monitor_and_services() {
    let src = crate_src("host-core");
    let files: Vec<_> = rs_files(&src)
        .into_iter()
        .filter(|f| {
            let rel = f.strip_prefix(&src).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or_default();
            !rel.starts_with("workspace/service/") && !rel.starts_with("monitor") && !rel.starts_with("services")
        })
        .collect();
    fail_on(scan(&files, tokens_in(&["core_vm::"])));
}

#[test]
fn facade_exports_only_listed_functions() {
    let src = crate_src("host-core");
    let mut files = rs_files(&src.join("facade"));
    files.push(src.join("facade.rs"));
    let errs = files
        .iter()
        .filter(|f| f.exists())
        .flat_map(|f| pub_fns(&read(f)).into_iter().map(move |n| (f.display().to_string(), n)))
        .filter(|(_, n)| !FACADE.contains(&n.as_str()))
        .map(|(f, n)| format!("{f}: façade `{n}` chưa có trong SPEC-00 mục 5.3"))
        .collect();
    fail_on(errs);
}

#[test]
fn lock_files_agree_on_tokio_and_serde_json_major() {
    let locks: Vec<_> = ["apps/core/Cargo.lock", "apps/shell/Cargo.lock", "apps/win/Cargo.lock"]
        .iter()
        .map(|p| repo().join(p))
        .filter(|p| p.exists())
        .map(|p| (p.display().to_string(), read(&p)))
        .collect();
    assert!(locks.len() >= 2);
    let mut errs = Vec::new();
    for name in ["tokio", "serde_json"] {
        let sets: Vec<(String, BTreeSet<String>)> =
            locks.iter().map(|(p, t)| (p.clone(), lock_majors(t, name))).filter(|(_, s)| !s.is_empty()).collect();
        if let Some((first_path, first)) = sets.first() {
            for (p, s) in &sets[1..] {
                if s != first {
                    errs.push(format!("{name} lệch major: {first_path} {first:?}, {p} {s:?}"));
                }
            }
        }
    }
    fail_on(errs);
}

#[test]
fn major_parse_handles_zero_versions() {
    let lock = "[[package]]\nname = \"tokio\"\nversion = \"1.54.1\"\n\n[[package]]\nname = \"serde_json\"\nversion = \"0.9.3+x\"\n";
    assert_eq!(lock_majors(lock, "tokio"), BTreeSet::from(["1".to_owned()]));
    assert_eq!(lock_majors(lock, "serde_json"), BTreeSet::from(["0.9".to_owned()]));
}
