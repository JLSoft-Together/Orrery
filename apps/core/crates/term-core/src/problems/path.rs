use regex::Regex;
use std::sync::LazyLock;

static ABS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:[A-Za-z]:[\\/]|[\\/])").unwrap());
static INTERNAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:node|internal|bun|deno):").unwrap());
static FILE_URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^file://(?:localhost)?").unwrap());

fn drive_of(s: &str) -> Option<&str> {
    let b = s.as_bytes();
    (b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':').then(|| &s[..2])
}

pub fn join_path(cwd: &str, rel: &str) -> String {
    let drive = drive_of(cwd).unwrap_or("");
    let sep = if cwd.contains('\\') || !drive.is_empty() { '\\' } else { '/' };
    let mut stack: Vec<&str> = Vec::new();
    for part in cwd[drive.len()..].split(['\\', '/']).chain(rel.split(['\\', '/'])) {
        match part {
            "" | "." => {}
            ".." => {
                stack.pop();
            }
            p => stack.push(p),
        }
    }
    format!("{drive}{sep}{}", stack.join(&sep.to_string()))
}

fn percent_decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = s.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn strip_drive_slash(f: &str) -> &str {
    let b = f.as_bytes();
    if b.len() >= 4 && b[0] == b'/' && b[1].is_ascii_alphabetic() && b[2] == b':' && (b[3] == b'\\' || b[3] == b'/') {
        &f[1..]
    } else {
        f
    }
}

pub fn resolve_problem_path(raw: &str, cwd: Option<&str>) -> Option<String> {
    let trimmed = raw.trim().trim_start_matches(['"', '\'', '(']).trim_end_matches(['"', '\'', ')']);
    let mut f = trimmed.to_string();
    if FILE_URL.is_match(&f) {
        let rest = FILE_URL.replace(&f, "").into_owned();
        f = percent_decode(&rest).unwrap_or(rest);
    }
    let f = strip_drive_slash(&f);
    if f.is_empty() || INTERNAL.is_match(f) || f.starts_with('<') {
        return None;
    }
    if ABS.is_match(f) {
        return Some(join_path(f, ""));
    }
    cwd.filter(|c| !c.is_empty()).map(|c| join_path(c, f))
}

pub fn path_key(p: &str) -> String {
    let n = p.replace('\\', "/");
    let n = n.trim_end_matches('/');
    if cfg!(target_os = "macos") || drive_of(p).is_some() {
        n.to_lowercase()
    } else {
        n.to_string()
    }
}
