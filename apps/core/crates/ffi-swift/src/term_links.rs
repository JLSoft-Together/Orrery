use core_vm::file_links::find::{find_links, resolve_link, LinkTarget};
use core_vm::file_links::wrap::{in_links_at_edge, join_wrapped_links};

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TermLinkKindDto {
    Url,
    File,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TermLinkDto {
    pub start: u32,
    pub end: u32,
    pub text: String,
    pub kind: TermLinkKindDto,
    pub url: String,
    pub path: String,
    pub line: Option<u32>,
    pub col: Option<u32>,
}

fn to_dto(start: usize, end: usize, text: String, target: LinkTarget) -> TermLinkDto {
    let (kind, url, path, line, col) = match target {
        LinkTarget::Url { url } => (TermLinkKindDto::Url, url, String::new(), None, None),
        LinkTarget::File { path, line, col } => (TermLinkKindDto::File, String::new(), path, line.map(|n| n as u32), col.map(|n| n as u32)),
    };
    TermLinkDto { start: start as u32, end: end as u32, text, kind, url, path, line, col }
}

#[uniffi::export]
pub fn term_find_links(text: String, cwd: Option<String>) -> Vec<TermLinkDto> {
    find_links(&text)
        .into_iter()
        .filter_map(|l| {
            let target = resolve_link(&l, cwd.as_deref())?;
            Some(to_dto(l.start, l.end, l.text, target))
        })
        .collect()
}

fn url_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "-._~:/?#[]@!$&'()*+,;=%".contains(c)
}

fn all_url_chars(s: &str) -> bool {
    !s.is_empty() && s.chars().all(url_char)
}

fn has_url_start(s: &str) -> bool {
    let l = s.to_ascii_lowercase();
    l.contains("http://") || l.contains("https://")
}

fn starts_with_scheme(s: &str) -> bool {
    let l = s.to_ascii_lowercase();
    l.starts_with("http://") || l.starts_with("https://")
}

const EDGE_SLACK: usize = 8;

#[uniffi::export]
pub fn term_join_wrapped_links(selection: String, uris: Vec<String>, cols: u32) -> String {
    let widths: Vec<usize> = selection.split('\n').map(|l| l.trim_end_matches('\r').chars().count()).collect();
    let cols = cols as usize;
    let join = |before: &str, after: &str, i: usize| {
        if in_links_at_edge(&uris, before, after, widths.get(i).copied().unwrap_or(0), cols) {
            return true;
        }
        let at_edge = cols > 0 && widths.get(i).is_some_and(|w| w + EDGE_SLACK >= cols);
        at_edge && has_url_start(before) && all_url_chars(before) && all_url_chars(after) && !starts_with_scheme(after) && !has_url_start(after)
    };
    join_wrapped_links(&selection, &join)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_url_and_file_with_utf16_offsets() {
        let found = term_find_links("see https://a.dev/x and src/main.rs:12:3 ok".into(), Some("/p".into()));
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].kind, TermLinkKindDto::Url);
        assert_eq!(found[0].url, "https://a.dev/x");
        assert_eq!((found[0].start, found[0].end), (4, 19));
        assert_eq!(found[1].kind, TermLinkKindDto::File);
        assert_eq!(found[1].path, "/p/src/main.rs");
        assert_eq!((found[1].line, found[1].col), (Some(12), Some(3)));
    }

    #[test]
    fn relative_file_without_cwd_dropped() {
        let found = term_find_links("src/main.rs:1".into(), None);
        assert!(found.is_empty());
    }

    #[test]
    fn joins_hard_cut_url_at_edge() {
        let sel = "go https://example.com/aaaa/\nbbbb/cc done".to_string();
        let out = term_join_wrapped_links(sel.clone(), vec![], 30);
        assert_eq!(out, "go https://example.com/aaaa/bbbb/cc done");
        let short = term_join_wrapped_links(sel.clone(), vec![], 80);
        assert_eq!(short, sel);
    }

    #[test]
    fn joins_by_osc8_uri() {
        let uris = vec!["file:///work/orrery/src/index.ts".to_string()];
        let cut = term_join_wrapped_links("see file:///work/orrery/\nsrc/index.ts\nxy".into(), uris.clone(), 24);
        assert_eq!(cut, "see file:///work/orrery/src/index.ts\nxy");
        let apart = "in\ndex\nxy".to_string();
        assert_eq!(term_join_wrapped_links(apart.clone(), uris, 24), apart);
    }

    #[test]
    fn keeps_separate_urls() {
        let sel = "https://a.dev/x\nhttps://b.dev/y".to_string();
        assert_eq!(term_join_wrapped_links(sel.clone(), vec![], 15), sel);
    }
}

#[uniffi::export]
pub fn term_row_hash(text: String) -> u64 {
    host_core::facade::row_hash(&text)
}

#[uniffi::export]
pub fn term_relocate_row(hash: u64, old: i64, first_abs: i64, hashes: Vec<u64>) -> Option<i64> {
    host_core::facade::relocate_row(hash, old, first_abs, &hashes)
}
