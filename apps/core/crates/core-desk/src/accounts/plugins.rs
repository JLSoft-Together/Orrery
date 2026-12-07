use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;

pub const FILES: [&str; 2] = ["installed_plugins.json", "known_marketplaces.json"];

fn is_sep(c: char) -> bool {
    c == '/' || (cfg!(windows) && c == '\\')
}

fn norm(s: &str) -> String {
    if cfg!(windows) {
        s.replace('\\', "/").to_lowercase()
    } else {
        s.to_string()
    }
}

fn prefix_len(s: &str, prefix: &str) -> Option<usize> {
    let want = norm(prefix.trim_end_matches(is_sep));
    let mut end = 0;
    let mut got = String::new();
    for (i, c) in s.char_indices() {
        if got.len() >= want.len() {
            break;
        }
        got.push_str(&norm(&c.to_string()));
        end = i + c.len_utf8();
    }
    if got != want {
        return None;
    }
    match s[end..].chars().next() {
        None => Some(end),
        Some(c) if is_sep(c) => Some(end),
        _ => None,
    }
}

pub fn rewrite(s: &str, from: &str, to: &str) -> Option<String> {
    let n = prefix_len(s, from)?;
    let rest = &s[n..];
    let back = cfg!(windows) && (s.contains('\\') || !s.contains('/'));
    let head = to.trim_end_matches(is_sep);
    let head = if cfg!(windows) {
        if back { head.replace('/', "\\") } else { head.replace('\\', "/") }
    } else {
        head.to_string()
    };
    Some(format!("{head}{rest}"))
}

fn walk(v: &mut Value, from: &str, to: &str) -> usize {
    match v {
        Value::String(s) => match rewrite(s, from, to) {
            Some(n) if n != *s => {
                *s = n;
                1
            }
            _ => 0,
        },
        Value::Array(a) => a.iter_mut().map(|x| walk(x, from, to)).sum(),
        Value::Object(o) => o.iter_mut().map(|(_, x)| walk(x, from, to)).sum(),
        _ => 0,
    }
}

pub fn rewrite_text(text: &str, from: &str, to: &str) -> Option<String> {
    let mut v: Value = serde_json::from_str(text).ok()?;
    if walk(&mut v, from, to) == 0 {
        return None;
    }
    let mut out = serde_json::to_string_pretty(&v).ok()?;
    if text.ends_with('\n') {
        out.push('\n');
    }
    Some(out)
}

pub fn fix_paths(shared_root: &Path, home: &Path) -> io::Result<Vec<String>> {
    let from = home.join("plugins").to_string_lossy().into_owned();
    let to = shared_root.join("plugins").to_string_lossy().into_owned();
    let mut changed = Vec::new();
    for name in FILES {
        let file = shared_root.join("plugins").join(name);
        let text = match fs::read_to_string(&file) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        if let Some(next) = rewrite_text(&text, &from, &to) {
            crate::util::write_atomic(&file, &next)?;
            changed.push(name.to_string());
        }
    }
    Ok(changed)
}
