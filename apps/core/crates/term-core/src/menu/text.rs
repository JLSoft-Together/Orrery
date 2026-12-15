use regex::Regex;
use std::sync::LazyLock;

pub fn re(p: &str) -> Regex {
    Regex::new(p).unwrap()
}

pub static BORDER: LazyLock<Regex> = LazyLock::new(|| re(r"^[\s╰╯╭╮─━│╌╍┄┈\-]*$"));
pub static FRAME: LazyLock<Regex> = LazyLock::new(|| re(r"^(\s*)│(.*?)│\s*$"));
pub static TAB_BAR: LazyLock<Regex> = LazyLock::new(|| re(r"[☐☒✔].*(?-u:\b)Submit(?-u:\b)"));

pub fn is_js_ws(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

pub fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_ws)
}

pub fn js_trim_end(s: &str) -> &str {
    s.trim_end_matches(is_js_ws)
}

pub fn blank(line: &str) -> bool {
    js_trim(line).is_empty()
}

pub fn col16(line: &str, byte: usize) -> usize {
    line[..byte].encode_utf16().count()
}

pub fn first_non_ws(line: &str) -> Option<usize> {
    line.char_indices()
        .find(|(_, c)| !is_js_ws(*c))
        .map(|(b, _)| col16(line, b))
}

pub fn index_of(line: &str, needle: &str) -> Option<usize> {
    line.find(needle).map(|b| col16(line, b))
}

pub fn unframe(line: &str) -> String {
    match FRAME.captures(line) {
        Some(c) => format!("{} {}", &c[1], &c[2]),
        None => line.to_string(),
    }
}
