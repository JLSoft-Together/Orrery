use crate::js::{cut_utf16, js_space};

const WRAP_SLACK: usize = 8;
const MAX_URL_ROWS: i64 = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowInfo {
    pub text: String,
    pub end: usize,
    pub wrapped: bool,
}

pub type Rows<'a> = &'a dyn Fn(i64) -> Option<RowInfo>;

fn is_decor(c: char) -> bool {
    js_space(c) || ('\u{2500}'..='\u{257f}').contains(&c)
}

fn trim_decor_end(s: &str) -> &str {
    s.trim_end_matches(is_decor)
}

fn trim_decor_start(s: &str) -> &str {
    s.trim_start_matches(is_decor)
}

fn trailing_nonspace(s: &str) -> &str {
    let cut = s.char_indices().rev().take_while(|(_, c)| !js_space(*c)).last().map_or(s.len(), |(i, _)| i);
    &s[cut..]
}

fn leading_nonspace(s: &str) -> &str {
    let cut = s.char_indices().find(|(_, c)| js_space(*c)).map_or(s.len(), |(i, _)| i);
    &s[..cut]
}

fn is_url_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "-._~:/?#[]@!$&'()*+,;=%".contains(c)
}

fn all_url_chars(s: &str) -> bool {
    !s.is_empty() && s.chars().all(is_url_char)
}

fn has_url_start(s: &str) -> bool {
    let l = s.to_ascii_lowercase();
    l.contains("http://") || l.contains("https://")
}

const MIN_ANCHORED_PIECE: usize = 8;
const MIN_MIDDLE_PIECE: usize = 16;

pub fn is_link_piece(uri: &str, before: &str, after: &str) -> bool {
    let after_len = after.chars().count();
    let anchored = before
        .char_indices()
        .map(|(i, _)| &before[i..])
        .any(|tail| uri.starts_with(tail) && uri[tail.len()..].starts_with(after) && tail.chars().count() + after_len >= MIN_ANCHORED_PIECE);
    anchored || (before.chars().count() >= MIN_MIDDLE_PIECE && uri.contains(&format!("{before}{after}")))
}

pub fn in_links(uris: &[String], before: &str, after: &str) -> bool {
    uris.iter().any(|u| is_link_piece(u, before, after))
}

pub fn in_links_at_edge(uris: &[String], before: &str, after: &str, width: usize, cols: usize) -> bool {
    cols > 0 && width + WRAP_SLACK >= cols && in_links(uris, before, after)
}

pub fn join_wrapped_links(selection: &str, join: &dyn Fn(&str, &str, usize) -> bool) -> String {
    let mut lines: Vec<&str> = Vec::new();
    let mut seps: Vec<&str> = Vec::new();
    let mut start = 0;
    let b = selection.as_bytes();
    for (i, ch) in b.iter().enumerate() {
        if *ch == b'\n' {
            let crlf = i > start && b[i - 1] == b'\r';
            let cut = if crlf { i - 1 } else { i };
            lines.push(&selection[start..cut]);
            seps.push(&selection[cut..=i]);
            start = i + 1;
        }
    }
    lines.push(&selection[start..]);
    let mut out = String::new();
    let mut line = lines[0].to_string();
    for (i, sep) in seps.iter().enumerate() {
        let head = trim_decor_end(&line).to_string();
        let rest = trim_decor_start(lines[i + 1]);
        let before = trailing_nonspace(&head);
        let after = leading_nonspace(rest);
        if !before.is_empty() && !after.is_empty() && join(before, after, i) {
            line = format!("{head}{rest}");
        } else {
            out.push_str(&line);
            out.push_str(sep);
            line = lines[i + 1].to_string();
        }
    }
    out + &line
}

fn trailing_run(row: &RowInfo) -> String {
    trailing_nonspace(trim_decor_end(&row.text)).to_string()
}

fn leading_run(row: &RowInfo) -> String {
    leading_nonspace(trim_decor_start(&row.text)).to_string()
}

fn cut_at_edge(rows: Rows, y: i64, cols: usize) -> bool {
    let (Some(a), Some(b)) = (rows(y), rows(y + 1)) else { return false };
    if b.wrapped || a.end + WRAP_SLACK < cols {
        return false;
    }
    let run = trailing_run(&a);
    let next = leading_run(&b);
    !run.is_empty() && !next.is_empty() && all_url_chars(&run) && all_url_chars(&next) && !has_url_start(cut_utf16(&next, 8))
}

fn url_starts_above(rows: Rows, y: i64, cols: usize, depth: i64) -> bool {
    let Some(row) = rows(y) else { return false };
    if depth > MAX_URL_ROWS {
        return false;
    }
    let run = trailing_run(&row);
    if run.is_empty() || !all_url_chars(&run) {
        return false;
    }
    if has_url_start(&run) {
        return true;
    }
    if run != trim_decor_end(trim_decor_start(&row.text)) {
        return false;
    }
    if row.wrapped {
        return url_starts_above(rows, y - 1, cols, depth + 1);
    }
    cut_at_edge(rows, y - 1, cols) && url_starts_above(rows, y - 1, cols, depth + 1)
}

pub fn breaks_inside_url(rows: Rows, y: i64, cols: usize) -> bool {
    cut_at_edge(rows, y, cols) && url_starts_above(rows, y, cols, 0)
}
