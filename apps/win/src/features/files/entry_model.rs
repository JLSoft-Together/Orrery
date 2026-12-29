use super::tree_sync::norm;
use crate::vm::channels::Reply;
use core_vm::explorer::entry_name::{EntryNameProblem, check_entry_name};
use serde_json::{Value, json};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryOutcome {
    Done,
    Invalid(&'static str),
    Failed(&'static str),
}

pub fn parent_of(path: &str) -> &str {
    match path.rfind(['/', '\\']) {
        Some(i) if i > 0 => &path[..i],
        _ => path,
    }
}

pub fn name_of(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

pub fn shell_path(path: &str) -> String {
    path.replace('/', "\\")
}

pub fn within(path: &str, root: &str) -> bool {
    let (p, r) = (norm(path), norm(root));
    p == r || p.starts_with(&format!("{r}/"))
}

pub fn problem_key(p: EntryNameProblem) -> &'static str {
    match p {
        EntryNameProblem::Empty => "files.entry.bad.empty",
        EntryNameProblem::Space => "files.entry.bad.space",
        EntryNameProblem::Control => "files.entry.bad.control",
        EntryNameProblem::Separator => "files.entry.bad.separator",
        EntryNameProblem::Character => "files.entry.bad.character",
        EntryNameProblem::Reserved => "files.entry.bad.reserved",
        EntryNameProblem::Dot => "files.entry.bad.dot",
        EntryNameProblem::Device => "files.entry.bad.device",
        EntryNameProblem::Long => "files.entry.bad.long",
    }
}

pub fn check_name(name: &str) -> Option<&'static str> {
    check_entry_name(name).reason.map(problem_key)
}

fn reason_key(reason: &str) -> &'static str {
    match reason {
        "empty" => "files.entry.bad.empty",
        "space" => "files.entry.bad.space",
        "control" => "files.entry.bad.control",
        "separator" => "files.entry.bad.separator",
        "character" => "files.entry.bad.character",
        "reserved" => "files.entry.bad.reserved",
        "dot" => "files.entry.bad.dot",
        "device" => "files.entry.bad.device",
        "long" => "files.entry.bad.long",
        _ => "files.entry.err.failed",
    }
}

pub fn entry_outcome(reply: &Reply) -> EntryOutcome {
    let Ok(v) = reply else { return EntryOutcome::Failed("files.entry.err.failed") };
    if v.get("ok") == Some(&Value::Bool(true)) {
        return EntryOutcome::Done;
    }
    match v.get("error").and_then(Value::as_str) {
        Some("invalid") => EntryOutcome::Invalid(reason_key(v.get("reason").and_then(Value::as_str).unwrap_or(""))),
        Some("exists") => EntryOutcome::Invalid("files.entry.err.exists"),
        Some("denied") => EntryOutcome::Failed("files.entry.err.denied"),
        Some("missing") => EntryOutcome::Failed("files.entry.err.missing"),
        Some("busy") => EntryOutcome::Failed("files.entry.err.busy"),
        _ => EntryOutcome::Failed("files.entry.err.failed"),
    }
}

pub fn create_args(root: &str, parent: &str, name: &str, dir: bool) -> Vec<Value> {
    vec![json!({"root": root, "parent": parent, "name": name, "kind": if dir { "directory" } else { "file" }})]
}

pub fn rename_args(root: &str, path: &str, name: &str) -> Vec<Value> {
    vec![json!({"root": root, "path": path, "name": name})]
}

pub fn trash_args(root: &str, path: &str) -> Vec<Value> {
    vec![json!({"root": root, "path": path})]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::channels::ChannelError;

    #[test]
    fn paths_split_on_either_separator() {
        assert_eq!(parent_of("/r/a/b.rs"), "/r/a");
        assert_eq!(parent_of("C:\\r\\a\\b.rs"), "C:\\r\\a");
        assert_eq!(name_of("C:\\r\\a\\b.rs"), "b.rs");
        assert_eq!(name_of("/r/a"), "a");
        assert_eq!(shell_path("C:/r\\a/b.rs"), "C:\\r\\a\\b.rs");
        assert!(within("/R/a/b", "/r/a"));
        assert!(within("/r/a", "/r/a"));
        assert!(!within("/r/ab", "/r/a"));
    }

    #[test]
    fn names_use_the_shared_core_check() {
        assert_eq!(check_name("ok.rs"), None);
        assert_eq!(check_name(""), Some("files.entry.bad.empty"));
        assert_eq!(check_name("a/b"), Some("files.entry.bad.separator"));
        assert_eq!(check_name("a:b"), Some("files.entry.bad.character"));
        assert_eq!(check_name("CON"), Some("files.entry.bad.device"));
        assert_eq!(check_name(" a"), Some("files.entry.bad.space"));
        assert_eq!(check_name("a."), Some("files.entry.bad.dot"));
    }

    #[test]
    fn replies_map_to_outcomes() {
        assert_eq!(entry_outcome(&Ok(json!({"ok": true, "path": "/r/a"}))), EntryOutcome::Done);
        assert_eq!(entry_outcome(&Ok(json!({"ok": false, "error": "exists"}))), EntryOutcome::Invalid("files.entry.err.exists"));
        assert_eq!(entry_outcome(&Ok(json!({"ok": false, "error": "invalid", "reason": "dot"}))), EntryOutcome::Invalid("files.entry.bad.dot"));
        assert_eq!(entry_outcome(&Ok(json!({"ok": false, "error": "denied"}))), EntryOutcome::Failed("files.entry.err.denied"));
        assert_eq!(entry_outcome(&Ok(json!({"ok": false, "error": "busy"}))), EntryOutcome::Failed("files.entry.err.busy"));
        assert_eq!(entry_outcome(&Err(ChannelError::Offline)), EntryOutcome::Failed("files.entry.err.failed"));
    }

    #[test]
    fn args_match_the_core_requests() {
        assert_eq!(create_args("/r", "/r/a", "x.rs", false)[0], json!({"root": "/r", "parent": "/r/a", "name": "x.rs", "kind": "file"}));
        assert_eq!(create_args("/r", "/r", "d", true)[0]["kind"], json!("directory"));
        assert_eq!(rename_args("/r", "/r/a", "b")[0], json!({"root": "/r", "path": "/r/a", "name": "b"}));
        assert_eq!(trash_args("/r", "/r/a")[0], json!({"root": "/r", "path": "/r/a"}));
    }
}
