use super::RAW_KEEP;

pub(super) fn keep_raw(raw: &mut String) {
    if raw.len() > RAW_KEEP * 4 {
        let mut end = RAW_KEEP * 4;
        while !raw.is_char_boundary(end) {
            end -= 1;
        }
        raw.truncate(end);
    }
}

pub(super) fn clip(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

pub(super) fn norm(p: &str) -> String {
    p.replace('\\', "/")
}

pub fn rel_path(path: &str, root: &str) -> Option<String> {
    let p = norm(path);
    let r = norm(root.trim_end_matches(['/', '\\']));
    if r.is_empty() {
        return None;
    }
    let windows = r.as_bytes().get(1) == Some(&b':') || r.starts_with("//");
    let hit = if windows { p.len() > r.len() && p[..r.len()].eq_ignore_ascii_case(&r) && p.is_char_boundary(r.len()) } else { p.starts_with(&r) };
    if !hit || p.as_bytes().get(r.len()) != Some(&b'/') {
        return if is_relative(&p) { Some(p.trim_start_matches("./").to_owned()) } else { None };
    }
    let rest = p[r.len() + 1..].to_owned();
    (!rest.is_empty()).then_some(rest)
}

fn is_relative(p: &str) -> bool {
    !(p.starts_with('/') || p.starts_with('~') || p.as_bytes().get(1) == Some(&b':'))
}

pub fn line_count(text: &str) -> u64 {
    if text.is_empty() {
        return 0;
    }
    let n = text.split('\n').count() as u64;
    if text.ends_with('\n') {
        n - 1
    } else {
        n
    }
}

pub fn strip_tag_blocks(text: &str, tag: &str) -> String {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(&open) {
        out.push_str(&rest[..start]);
        match rest[start..].find(&close) {
            Some(end) => rest = &rest[start + end + close.len()..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

pub fn last_paragraph(text: &str) -> String {
    let mut kept = Vec::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            kept.push("");
            continue;
        }
        kept.push(if fenced { "" } else { line });
    }
    let joined = kept.join("\n");
    let last = joined.split("\n\n").map(str::trim).filter(|p| !p.is_empty()).last().unwrap_or("");
    last.lines().map(plain_line).collect::<Vec<_>>().join("\n")
}

fn plain_line(line: &str) -> String {
    let t = line.trim_start();
    let t = t.trim_start_matches('#').trim_start();
    let t = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")).or_else(|| t.strip_prefix("> ")).unwrap_or(t);
    let mut out = String::with_capacity(t.len());
    let mut rest = t;
    while let Some(i) = rest.find(['[', '*', '_', '`']) {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        if tail.starts_with('[') {
            if let Some(close) = tail.find("](") {
                if let Some(end) = tail[close..].find(')') {
                    out.push_str(&tail[1..close]);
                    rest = &tail[close + end + 1..];
                    continue;
                }
            }
            out.push('[');
            rest = tail.strip_prefix('[').unwrap_or(tail);
        } else if let Some(r) = tail.strip_prefix("**").or_else(|| tail.strip_prefix("__")) {
            rest = r;
        } else if let Some(r) = tail.strip_prefix('`') {
            rest = r;
        } else {
            let c = &tail[..1];
            let prev = out.chars().last();
            let next = tail[1..].chars().next();
            let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
            if !(word(prev) && word(next)) && (word(prev) || word(next)) {
                rest = &tail[1..];
            } else {
                out.push_str(c);
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}
