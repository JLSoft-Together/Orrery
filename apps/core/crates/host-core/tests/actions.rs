use host_core::WorkspaceAction;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const REMOTE_DIRS: &[&str] = &["apps/shell/src/remote", "apps/core/crates/host-core/src/remote"];
const TELEGRAM: &[&str] = &["apps/shell/src/host_telegram.rs", "apps/core/crates/host-core/src/hosts/telegram.rs"];
const PANE_HOST: &[&str] = &["apps/core/crates/core-desk/src/mcp/pane_host.rs"];
const PREFIXES: &[&str] = &["ws.", "remote.", "checklist.", "session.", "run.", "device.", "telegram.", "workspace.", "owner.", "file."];

const DESK_TOOL_ACTIONS: &[&str] = &[
    "device.screenshot",
    "layout.preview",
    "port.list",
    "port.free",
    "disk.search",
    "disk.usage",
    "disk.proposeDelete",
    "telegram.notify",
    "telegram.send",
    "telegram.receive",
];

const MCP_WORKSPACE: &[&str] = &[
    "owner.notify",
    "workspace.show",
    "file.editors",
    "session.handBack",
    "session.list",
    "session.sendTo",
    "session.close",
    "run.app",
    "run.status",
    "run.log",
];

const DIRECT: &[(&str, &[&str])] = &[
    (
        "viewer_map.rs",
        &[
            "run.configs",
            "run.start",
            "run.stop",
            "run.reload",
            "run.sessions",
            "run.devices",
            "run.watch",
            "run.unwatch",
            "checklist.get",
            "checklist.toggle",
        ],
    ),
    ("viewer_events.rs", &["run.event"]),
    ("confirm.rs", &["run.reinstall"]),
    ("dashboard.rs", &["remote.off", "device.revoked"]),
    ("role_gate.rs", &["device.role"]),
    ("phone_ws.rs", &["ws.get"]),
    ("workspace.rs", &["ws.snapshot", "ws.patch"]),
    (
        "telegram",
        &[
            "telegram.locale",
            "telegram.ask",
            "telegram.focus",
            "telegram.screenshot",
            "telegram.runConfigs",
            "telegram.runStart",
            "telegram.runLog",
            "telegram.confirmCommand",
            "telegram.bigUpload",
            "telegram.user",
            "telegram.askWait",
            "telegram.terminals",
            "telegram.type",
            "telegram.ptys",
            "telegram.load",
        ],
    ),
];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

fn first(cands: &[&str]) -> PathBuf {
    cands.iter().map(|c| repo().join(c)).find(|p| p.exists()).unwrap_or_else(|| panic!("không tìm thấy nguồn {cands:?}, cập nhật đường dẫn trong test"))
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("đọc {}: {e}", path.display()))
}

fn walk(dir: &Path, exts: &[&str], out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, exts, out);
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let is_test = name.contains("test") || name.contains(".spec.");
        if !is_test && exts.iter().any(|e| name.ends_with(e)) {
            out.push(path);
        }
    }
}

fn action_shaped(s: &str) -> bool {
    !s.is_empty() && s.contains('.') && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '.')
}

fn quoted_after(text: &str, open: &str, close: char) -> BTreeSet<String> {
    text.match_indices(open)
        .filter_map(|(i, _)| {
            let rest = &text[i + open.len()..];
            rest.find(close).map(|end| rest[..end].to_owned())
        })
        .filter(|s| action_shaped(s))
        .collect()
}

fn literals(text: &str) -> BTreeSet<String> {
    quoted_after(text, "\"", '"').into_iter().filter(|s| PREFIXES.iter().any(|p| s.starts_with(p))).collect()
}

fn fn_body<'a>(text: &'a str, sig: &str) -> &'a str {
    let start = text.find(sig).unwrap_or_else(|| panic!("không thấy `{sig}`"));
    let rest = &text[start..];
    &rest[..rest.find("\n}\n").unwrap_or(rest.len())]
}

fn all_strs() -> BTreeSet<String> {
    WorkspaceAction::ALL.iter().map(|a| a.as_str().to_owned()).collect()
}

fn direct_strs() -> BTreeSet<String> {
    DIRECT.iter().flat_map(|(_, l)| l.iter().map(|s| (*s).to_owned())).collect()
}

#[test]
fn all_has_40_unique_variants_that_round_trip() {
    assert_eq!(WorkspaceAction::ALL.len(), 40);
    assert_eq!(all_strs().len(), 40);
    for a in WorkspaceAction::ALL {
        assert!(!a.as_str().is_empty());
        assert_eq!(WorkspaceAction::parse(a.as_str()), Some(*a));
    }
    assert_eq!(WorkspaceAction::parse("ws.nope"), None);
}

#[test]
fn all_matches_page_handlers() {
    let mut files = Vec::new();
    walk(&repo().join("apps/web/src"), &[".ts", ".vue"], &mut files);
    let page: BTreeSet<String> = files.iter().flat_map(|f| quoted_after(&read(f), "handleOrrery('", '\'')).collect();
    assert_eq!(all_strs(), page, "WorkspaceAction::ALL lệch với handleOrrery('..') trong apps/web/src");
}

#[test]
fn mcp_tool_actions_are_workspace_or_desk() {
    let text = read(&first(PANE_HOST));
    let mapped = quoted_after(fn_body(&text, "pub fn tool_action"), "=> \"", '"');
    let all = all_strs();
    for a in &mapped {
        assert!(all.contains(a) || DESK_TOOL_ACTIONS.contains(&a.as_str()), "action MCP lạ: {a}");
    }
    for a in MCP_WORKSPACE {
        assert!(mapped.contains(*a) && all.contains(*a), "thiếu action MCP workspace {a}");
    }
    assert!(DESK_TOOL_ACTIONS.iter().all(|a| WorkspaceAction::parse(a).is_none()));
}

#[test]
fn telegram_actions_are_workspace_or_direct() {
    let text = read(&first(TELEGRAM));
    let asked = quoted_after(fn_body(&text, "pub fn orrery_action"), "=> \"", '"');
    assert_eq!(asked.len(), 12);
    assert!(asked.iter().all(|a| WorkspaceAction::parse(a).is_some()), "{asked:?}");
    let (all, direct) = (all_strs(), direct_strs());
    for s in literals(&text) {
        assert!(all.contains(&s) || direct.contains(&s), "chuỗi action chưa phân loại trong telegram: {s}");
    }
}

#[test]
fn remote_actions_are_workspace_or_direct() {
    let mut files = Vec::new();
    walk(&first(REMOTE_DIRS), &[".rs"], &mut files);
    assert!(!files.is_empty());
    let found: BTreeSet<String> = files.iter().flat_map(|f| literals(&read(f))).collect();
    let (all, direct) = (all_strs(), direct_strs());
    for s in &found {
        assert!(all.contains(s) || direct.contains(s), "chuỗi action chưa phân loại trong remote: {s}");
    }
    for a in all.iter().filter(|a| ["ws.", "remote.", "checklist."].iter().any(|p| a.starts_with(p))) {
        assert!(found.contains(a), "action phone {a} không còn trong remote/");
    }
}

#[test]
fn direct_inventory_has_33_strings_outside_workspace_host() {
    let direct = direct_strs();
    assert_eq!(direct.len(), 33);
    assert!(direct.iter().all(|s| WorkspaceAction::parse(s).is_none()));
    let remote = first(REMOTE_DIRS);
    for (file, list) in DIRECT {
        let path = if *file == "telegram" { first(TELEGRAM) } else { remote.join(file) };
        let text = read(&path);
        for s in *list {
            assert!(text.contains(&format!("\"{s}\"")), "{s} không còn trong {}", path.display());
        }
    }
}
