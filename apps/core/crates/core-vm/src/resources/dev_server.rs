use std::collections::BTreeSet;

use crate::js::{js_space, js_trim};

use super::dev_url::{normalize_dev_url, parse_dev_url, scan_urls};

const MARKER_REACH: u64 = 2;
const MAX_PARTIAL: usize = 4096;
const MARKERS: [&str; 17] = [
    "local",
    "ready",
    "listening",
    "server running",
    "running at",
    "running on",
    "started",
    "serving",
    "served at",
    "waiting on",
    "loopback",
    "network",
    "available at",
    "available on",
    "dev server",
    "preview",
    "on your network",
];
const METHODS: [&str; 7] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];

pub fn strip_ansi(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < c.len() {
        if c[i] != '\u{1b}' {
            out.push(c[i]);
            i += 1;
            continue;
        }
        match ansi_len(&c, i) {
            Some(n) => i += n,
            None => {
                out.push(c[i]);
                i += 1;
            }
        }
    }
    out
}

fn ansi_len(c: &[char], at: usize) -> Option<usize> {
    let next = *c.get(at + 1)?;
    if next == '[' {
        let mut j = at + 2;
        while c.get(j).is_some_and(|x| ('\u{30}'..='\u{3f}').contains(x)) {
            j += 1;
        }
        while c.get(j).is_some_and(|x| ('\u{20}'..='\u{2f}').contains(x)) {
            j += 1;
        }
        return c.get(j).filter(|x| ('\u{40}'..='\u{7e}').contains(x)).map(|_| j + 1 - at);
    }
    if next == ']' {
        let mut j = at + 2;
        while c.get(j).is_some_and(|x| *x != '\u{7}' && *x != '\u{1b}') {
            j += 1;
        }
        match (c.get(j), c.get(j + 1)) {
            (Some('\u{7}'), _) => return Some(j + 1 - at),
            (Some('\u{1b}'), Some('\\')) => return Some(j + 2 - at),
            _ => {}
        }
    }
    (('@'..='Z').contains(&next) || ('\\'..='_').contains(&next)).then_some(2)
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn has_marker(line: &str) -> bool {
    if line.contains('➜') {
        return true;
    }
    let lower: Vec<char> = line.chars().map(|c| c.to_ascii_lowercase()).collect();
    (0..lower.len()).any(|i| {
        (i == 0 || !is_word(lower[i - 1])) && MARKERS.iter().any(|m| {
            let m: Vec<char> = m.chars().collect();
            lower.get(i..i + m.len()).is_some_and(|w| w == m.as_slice()) && lower.get(i + m.len()).is_none_or(|c| !is_word(*c))
        })
    })
}

fn is_request_log(line: &str) -> bool {
    let c: Vec<char> = line.chars().collect();
    (0..c.len()).any(|i| {
        if i > 0 && !(js_space(c[i - 1]) || matches!(c[i - 1], '"' | '\'' | ']')) {
            return false;
        }
        METHODS.iter().any(|m| {
            let m: Vec<char> = m.chars().collect();
            if c.get(i..i + m.len()) != Some(m.as_slice()) {
                return false;
            }
            let mut j = i + m.len();
            let ws = c[j.min(c.len())..].iter().take_while(|x| js_space(**x)).count();
            if ws == 0 {
                return false;
            }
            j += ws;
            c.get(j) == Some(&'/') || (c.get(j..j + 4).is_some_and(|w| w == ['h', 't', 't', 'p']) && {
                let k = if c.get(j + 4) == Some(&'s') { j + 5 } else { j + 4 };
                c.get(k) == Some(&':')
            })
        })
    })
}

pub fn urls_in(line: &str) -> Vec<String> {
    scan_urls(line).iter().filter_map(|u| normalize_dev_url(u)).collect()
}

pub fn dev_url_label(url: &str) -> String {
    match parse_dev_url(url) {
        Some(u) => format!("{}:{}", u.hostname, if u.port == 0 { String::new() } else { u.port.to_string() }),
        None => url.to_string(),
    }
}

fn is_loopback(host: &str) -> bool {
    matches!(host, "localhost" | "127.0.0.1" | "[::1]")
}

#[derive(Debug, Clone)]
pub struct DevServerDetector {
    partial: String,
    since_marker: u64,
    seen: BTreeSet<String>,
    ports: BTreeSet<u16>,
    pub urls: Vec<String>,
}

impl Default for DevServerDetector {
    fn default() -> Self {
        DevServerDetector { partial: String::new(), since_marker: u64::MAX, seen: BTreeSet::new(), ports: BTreeSet::new(), urls: Vec::new() }
    }
}

fn split_lines(text: &str) -> Vec<&str> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let (mut start, mut i) = (0, 0);
    while i < b.len() {
        if b[i] == b'\n' || b[i] == b'\r' {
            out.push(&text[start..i]);
            if b[i] == b'\r' && b.get(i + 1) == Some(&b'\n') {
                i += 1;
            }
            start = i + 1;
        }
        i += 1;
    }
    out.push(&text[start..]);
    out
}

fn tail_utf16(s: &str, max: usize) -> String {
    let mut units = 0;
    let mut start = s.len();
    for (i, c) in s.char_indices().rev() {
        units += c.len_utf16();
        if units > max {
            break;
        }
        start = i;
    }
    s[start..].to_string()
}

impl DevServerDetector {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn feed(&mut self, chunk: &str) -> Vec<String> {
        let mut found = Vec::new();
        let text = format!("{}{}", self.partial, chunk);
        let mut lines = split_lines(&text);
        let last = lines.pop().unwrap_or("");
        self.partial = tail_utf16(last, MAX_PARTIAL);
        for raw in lines {
            let line = strip_ansi(raw);
            if is_request_log(&line) {
                continue;
            }
            if has_marker(&line) {
                self.since_marker = 0;
            } else if !js_trim(&line).is_empty() {
                self.since_marker = self.since_marker.saturating_add(1);
            }
            if self.since_marker > MARKER_REACH {
                continue;
            }
            for url in urls_in(&line) {
                let Some(parsed) = parse_dev_url(&url) else { continue };
                if self.seen.contains(&parsed.host()) {
                    continue;
                }
                if !is_loopback(&parsed.hostname) && self.ports.contains(&parsed.port) {
                    continue;
                }
                self.seen.insert(parsed.host());
                self.ports.insert(parsed.port);
                self.urls.push(url.clone());
                found.push(url);
            }
        }
        found
    }

    pub fn forget(&mut self, url: &str) {
        if let Some(parsed) = parse_dev_url(url) {
            self.seen.remove(&parsed.host());
            self.ports.remove(&parsed.port);
        } else {
            return;
        }
        if let Some(i) = self.urls.iter().position(|u| u == url) {
            self.urls.remove(i);
        }
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}
