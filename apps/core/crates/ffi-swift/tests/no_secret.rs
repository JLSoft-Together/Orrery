use std::path::Path;

const BANNED: &[&str] = &["app_key", "token", "secret", "password", "api_key"];
const ALLOW: &[&str] = &["WebBootDto", "E2eConfigDto"];
const ALLOW_FIELDS: &[&str] = &["CacheStateDto.tokens"];

fn records(text: &str) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        if !(line.trim_start().starts_with("#[derive(") && line.contains("uniffi::Record")) {
            continue;
        }
        let Some(head) = lines.next() else { break };
        let Some(name) = head.trim().strip_prefix("pub struct ").and_then(|r| r.split([' ', '{', '<']).next()) else { continue };
        let mut fields = Vec::new();
        for body in lines.by_ref() {
            let body = body.trim();
            if body.starts_with('}') {
                break;
            }
            if let Some(field) = body.strip_prefix("pub ").and_then(|r| r.split(':').next()) {
                fields.push(field.trim().to_owned());
            }
        }
        out.push((name.to_owned(), fields));
    }
    out
}

#[test]
fn no_record_carries_a_secret_except_the_web_boot() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut seen = Vec::new();
    let mut bad = Vec::new();
    for entry in std::fs::read_dir(&src).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        for (name, fields) in records(&std::fs::read_to_string(&path).unwrap()) {
            seen.push(name.clone());
            if ALLOW.contains(&name.as_str()) {
                continue;
            }
            for f in fields.iter().filter(|f| BANNED.iter().any(|b| f.contains(b))) {
                let full = format!("{name}.{f}");
                if !ALLOW_FIELDS.contains(&full.as_str()) {
                    bad.push(full);
                }
            }
        }
    }
    assert!(seen.iter().any(|n| n == "WebBootDto"), "{seen:?}");
    assert!(seen.len() >= 10, "{seen:?}");
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn the_scanner_catches_a_secret_field() {
    let text = "#[derive(Clone, uniffi::Record)]\npub struct Leak {\n    pub app_key: String,\n    pub name: String,\n}\n";
    assert_eq!(records(text), vec![("Leak".to_owned(), vec!["app_key".to_owned(), "name".to_owned()])]);
}
