use orrery_win::ui::i18n::FILES;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn catalog() -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    for (en, _) in FILES {
        let text = std::fs::read_to_string(root().join(en)).expect("i18n file");
        let map: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&text).expect("json");
        keys.extend(map.keys().cloned());
    }
    keys
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn literal_keys(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for head in ["t(cx, \"", "t_args(cx, \""] {
        let mut rest = text;
        while let Some(i) = rest.find(head) {
            let before = rest[..i].chars().last();
            rest = &rest[i + head.len()..];
            if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                continue;
            }
            if let Some(end) = rest.find('"') {
                found.push(rest[..end].to_owned());
            }
        }
    }
    found
}

#[test]
fn every_literal_i18n_key_in_source_exists_in_the_catalog() {
    let known = catalog();
    let mut files = Vec::new();
    sources(&root().join("src"), &mut files);
    let mut missing = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).expect("source");
        for key in literal_keys(&text) {
            if !known.contains(&key) {
                missing.push(format!("{}: {key}", file.strip_prefix(root()).unwrap_or(&file).display()));
            }
        }
    }
    assert!(missing.is_empty(), "keys not in i18n catalog:\n{}", missing.join("\n"));
}

#[test]
fn the_scanner_sees_a_literal_key() {
    assert_eq!(literal_keys("x(t(cx, \"chat.composer\"), at(cx, \"no\"))"), vec!["chat.composer".to_owned()]);
}
