use super::inline::safe_href;

const DEST_MAX: usize = 2048;
const PAREN_MAX: usize = 32;

pub struct LocalLink {
    pub close: usize,
    pub end: usize,
    pub href: Option<String>,
}

pub fn bracket_pairs(src: &[char]) -> Vec<u32> {
    if !src.contains(&'[') {
        return Vec::new();
    }
    let mut pairs = vec![0; src.len()];
    let mut open: Vec<usize> = Vec::new();
    let mut i = 0;
    while i < src.len() {
        match src[i] {
            '\\' => i += 1,
            '[' => open.push(i),
            ']' => {
                if let Some(o) = open.pop() {
                    pairs[o] = u32::try_from(i).unwrap_or(0);
                }
            }
            _ => {}
        }
        i += 1;
    }
    pairs
}

fn skip_space(src: &[char], mut i: usize, stop: usize) -> usize {
    while i < stop && src[i].is_whitespace() {
        i += 1;
    }
    i
}

fn quoted_end(src: &[char], from: usize, stop: usize) -> Option<usize> {
    let close = match src.get(from)? {
        '"' => '"',
        '\'' => '\'',
        '(' => ')',
        _ => return None,
    };
    let mut i = from + 1;
    while i < stop {
        if src[i] == '\\' {
            i += 1;
        } else if src[i] == close {
            return Some(i + 1);
        }
        i += 1;
    }
    None
}

fn destination(src: &[char], from: usize) -> Option<(String, usize)> {
    let stop = src.len().min(from + DEST_MAX);
    let mut i = skip_space(src, from, stop);
    let angle = src.get(i) == Some(&'<');
    if angle {
        i += 1;
    }
    let (mut out, mut depth) = (String::new(), 0usize);
    while i < stop {
        let c = src[i];
        if c == '\\' && i + 1 < stop && src[i + 1].is_ascii_punctuation() {
            out.push(src[i + 1]);
            i += 2;
            continue;
        }
        if angle {
            match c {
                '>' => break,
                '<' | '\n' => return None,
                _ => {}
            }
        } else if c.is_whitespace() || (c == ')' && depth == 0) {
            break;
        } else if c == '(' {
            depth += 1;
            if depth > PAREN_MAX {
                return None;
            }
        } else if c == ')' {
            depth -= 1;
        }
        out.push(c);
        i += 1;
    }
    if i >= stop || depth > 0 {
        return None;
    }
    if angle {
        i += 1;
    }
    let after = skip_space(src, i, stop);
    let end = if after > i { quoted_end(src, after, stop).map_or(after, |t| skip_space(src, t, stop)) } else { after };
    (src.get(end) == Some(&')')).then_some((out, end + 1))
}

pub fn local_href(raw: &str) -> Option<String> {
    let t = raw.trim();
    if t.is_empty() || t.starts_with(['#', '?']) || t.starts_with("//") || t.contains(char::is_control) {
        return None;
    }
    if let Some(web) = safe_href(t) {
        return Some(web);
    }
    let path = t.split(['/', '\\', '?', '#']).next().unwrap_or("");
    (!t.starts_with("\\\\") && !path.contains(':')).then(|| t.to_string())
}

pub fn link_at(src: &[char], at: usize, pairs: &[u32]) -> Option<LocalLink> {
    let close = pairs.get(at).copied().filter(|c| *c > 0)? as usize;
    if src.get(close + 1) != Some(&'(') {
        return None;
    }
    let (raw, end) = destination(src, close + 2)?;
    Some(LocalLink { close, end, href: local_href(&raw) })
}

#[cfg(test)]
mod tests {
    use super::super::inline::{parse_inline_with, Inline, LinkRule};

    fn links(src: &str) -> Vec<(String, String)> {
        parse_inline_with(src, LinkRule::Local)
            .into_iter()
            .filter_map(|i| match i {
                Inline::Link { href, c } => Some((href, c.iter().map(|x| if let Inline::Text { v } = x { v.as_str() } else { "?" }).collect())),
                _ => None,
            })
            .collect()
    }

    fn text(src: &str) -> String {
        parse_inline_with(src, LinkRule::Local).iter().map(|i| if let Inline::Text { v } = i { v.clone() } else { "?".into() }).collect()
    }

    fn one(src: &str) -> (String, String) {
        let all = links(src);
        assert_eq!(all.len(), 1, "{src}");
        all[0].clone()
    }

    #[test]
    fn destinations_keep_parens_angles_and_drop_titles() {
        assert_eq!(one("[a](x(1).md)"), ("x(1).md".into(), "a".into()));
        assert_eq!(one("[a](<my file.md>)"), ("my file.md".into(), "a".into()));
        assert_eq!(one("[a](docs/n.md \"The title\")"), ("docs/n.md".into(), "a".into()));
        assert_eq!(one("[a](https://a.dev/x_(y))"), ("https://a.dev/x_(y)".into(), "a".into()));
        assert_eq!(one("[a\\]b](c.md)"), ("c.md".into(), "a]b".into()));
        assert_eq!(text("[a](my file.md)"), "[a](my file.md)");
        assert_eq!(text("[a](open"), "[a](open");
    }

    #[test]
    fn unsafe_targets_and_images_are_plain_text() {
        for bad in ["javascript:alert(1)", "file:///c:/x", "#top", "//host/x", "\\\\\\\\host\\\\x", "C:/x.md", "data:text/html,x"] {
            assert_eq!(text(&format!("[t]({bad})")), "t", "{bad}");
        }
        assert_eq!(text("![alt](p.png)"), "alt");
        assert_eq!(one("[![badge](b.svg)](docs/ci.md)"), ("docs/ci.md".into(), "badge".into()));
    }

    #[test]
    fn code_is_never_a_link() {
        assert!(links("`[a](b.md)`").is_empty());
    }

    #[test]
    fn nested_labels_stop_at_a_fixed_depth() {
        let n = 100_000;
        let src = format!("{}a{}", "[".repeat(n), "](x)".repeat(n));
        assert_eq!(links(&src).len(), 1);
    }
}
