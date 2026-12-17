use super::*;
use serde_json::json;

fn sample() -> Value {
    json!({
        "ok": true,
        "hash": "abc",
        "parents": ["p1", "p2"],
        "author": "Ada",
        "email": "a@x.y",
        "authorTime": 1700000000,
        "committer": "Bob",
        "message": "Subject line\n\nBody one\nBody two\n",
        "files": [
            { "path": "src/b.rs", "kind": "modified", "added": 3, "removed": 1, "binary": false },
            { "path": "docs/new.md", "origPath": "docs/old.md", "kind": "renamed" },
            { "path": "src/a.rs", "kind": "added", "added": 10 },
            { "path": "", "kind": "added" }
        ],
        "truncated": true
    })
}

#[test]
fn detail_json_becomes_a_typed_commit() {
    let c = parse_detail(&sample()).expect("ok");
    assert_eq!((c.hash.as_str(), c.author.as_str(), c.committer.as_str()), ("abc", "Ada", "Bob"));
    assert_eq!(c.subject(), "Subject line");
    assert_eq!(c.body(), "Body one\nBody two");
    assert!(c.merge() && c.truncated);
    assert_eq!(c.files.len(), 3);
    assert_eq!(c.files[0].added, Some(3));
    assert_eq!(c.files[1].orig_path.as_deref(), Some("docs/old.md"));
    assert_eq!(c.files[1].kind, ChangeKind::Renamed);
    assert_eq!(c.files[2].kind, ChangeKind::Added);
}

#[test]
fn a_failed_detail_is_none() {
    assert_eq!(parse_detail(&json!({ "ok": false, "error": "missing" })), None);
    assert_eq!(parse_detail(&json!({})), None);
}

#[test]
fn kinds_map_from_core_desk_words() {
    assert_eq!(kind_of("added"), ChangeKind::Added);
    assert_eq!(kind_of("deleted"), ChangeKind::Deleted);
    assert_eq!(kind_of("copied"), ChangeKind::Renamed);
    assert_eq!(kind_of("typechange"), ChangeKind::Modified);
    assert_eq!(kind_of("x"), ChangeKind::Modified);
}

#[test]
fn the_tree_groups_by_folder_and_collapsing_hides_children() {
    let c = parse_detail(&sample()).expect("ok");
    let open = tree_rows(&c.files, &BTreeSet::new());
    let paths = file_paths(&open);
    assert_eq!(paths, ["docs/new.md", "src/a.rs", "src/b.rs"]);
    assert!(matches!(open[0], ChangesTreeRow::Dir { depth: 0, expanded: true, .. }));
    let mut collapsed = BTreeSet::new();
    collapsed.insert("src".to_owned());
    assert_eq!(file_paths(&tree_rows(&c.files, &collapsed)), ["docs/new.md"]);
}

#[test]
fn stepping_files_clamps_and_starts_from_the_edges() {
    let paths: Vec<String> = ["a", "b", "c"].iter().map(|s| (*s).to_owned()).collect();
    assert_eq!(step_path(&paths, None, 1).as_deref(), Some("a"));
    assert_eq!(step_path(&paths, None, -1).as_deref(), Some("c"));
    assert_eq!(step_path(&paths, Some("b"), 1).as_deref(), Some("c"));
    assert_eq!(step_path(&paths, Some("c"), 1).as_deref(), Some("c"));
    assert_eq!(step_path(&paths, Some("a"), -1).as_deref(), Some("a"));
    assert_eq!(step_path(&[], Some("a"), 1), None);
}

#[test]
fn stepping_hunks_finds_the_next_and_previous_row() {
    let hunks = [4, 20, 41];
    assert_eq!(step_hunk(&hunks, 0, 1), Some(4));
    assert_eq!(step_hunk(&hunks, 4, 1), Some(20));
    assert_eq!(step_hunk(&hunks, 41, 1), None);
    assert_eq!(step_hunk(&hunks, 41, -1), Some(20));
    assert_eq!(step_hunk(&hunks, 4, -1), None);
}
