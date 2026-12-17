use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkAction {
    External(String),
    Open(String),
    Ignore,
}

const SEP: [char; 2] = ['/', '\\'];

fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let hex = |x: u8| char::from(x).to_digit(16);
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let (Some(h), Some(l)) = (hex(b[i + 1]), hex(b[i + 2]))
        {
            out.push((h * 16 + l) as u8);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn same_char(a: char, b: char, windows: bool) -> bool {
    a == b || (windows && ((SEP.contains(&a) && SEP.contains(&b)) || a.to_lowercase().eq(b.to_lowercase())))
}

fn below_with<'a>(root: &str, path: &'a str, windows: bool) -> Option<&'a str> {
    let mut rest = path.chars();
    for r in root.trim_end_matches(SEP).chars() {
        if !same_char(r, rest.next()?, windows) {
            return None;
        }
    }
    let rest = rest.as_str();
    (rest.is_empty() || rest.starts_with(SEP)).then(|| rest.trim_start_matches(SEP))
}

pub fn below<'a>(root: &str, path: &'a str) -> Option<&'a str> {
    below_with(root, path, cfg!(windows))
}

pub fn under_root(root: &str, segs: &[&str]) -> String {
    let mut p = PathBuf::from(if root.trim_end_matches(SEP).is_empty() || root.trim_end_matches(SEP).ends_with(':') { root } else { root.trim_end_matches(SEP) });
    p.extend(segs);
    p.to_string_lossy().into_owned()
}

pub fn in_root_spelling(root: &str, path: &str) -> String {
    match below(root, path) {
        Some(rest) if !rest.is_empty() => under_root(root, &rest.split(SEP).filter(|s| !s.is_empty()).collect::<Vec<_>>()),
        _ => path.to_owned(),
    }
}

pub fn resolve_in_root(root: &str, file: &str, rel: &str) -> Option<String> {
    let mut segs: Vec<&str> = below(root, file)?.split(SEP).filter(|s| !s.is_empty()).collect();
    segs.pop();
    if rel.starts_with(SEP) {
        segs.clear();
    }
    for part in rel.split(SEP) {
        match part {
            "" | "." => {}
            ".." => {
                segs.pop()?;
            }
            p if p.contains(':') || p.contains(char::is_control) => return None,
            p => segs.push(p),
        }
    }
    (!segs.is_empty()).then(|| under_root(root, &segs))
}

pub fn link_action(root: &str, file: &str, href: &str) -> LinkAction {
    let lower = href.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return LinkAction::External(href.to_owned());
    }
    let path = href.split(['#', '?']).next().unwrap_or("");
    if path.is_empty() || path.starts_with("//") || path.starts_with("\\\\") {
        return LinkAction::Ignore;
    }
    resolve_in_root(root, file, &decode(path)).map_or(LinkAction::Ignore, LinkAction::Open)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slashed(a: LinkAction) -> LinkAction {
        match a {
            LinkAction::Open(p) => LinkAction::Open(p.replace('\\', "/")),
            other => other,
        }
    }

    #[test]
    fn resolve_stays_inside_the_root() {
        let r = "/r/proj";
        let ok = |rel: &str| resolve_in_root(r, "/r/proj/docs/a.md", rel).map(|p| p.replace('\\', "/"));
        assert_eq!(ok("b.md").as_deref(), Some("/r/proj/docs/b.md"));
        assert_eq!(ok("../src/x.rs").as_deref(), Some("/r/proj/src/x.rs"));
        assert_eq!(ok("/top.md").as_deref(), Some("/r/proj/top.md"));
        assert_eq!(ok("./sub/../c.md").as_deref(), Some("/r/proj/docs/c.md"));
        for bad in ["../../out.md", "../..", "C:/x", "a:b", "..\\..\\x"] {
            assert_eq!(ok(bad), None, "{bad}");
        }
        assert_eq!(resolve_in_root(r, "/elsewhere/a.md", "b.md"), None);
        assert_eq!(resolve_in_root(r, "/r/projx/a.md", "b.md"), None);
    }

    #[test]
    fn windows_roots_match_whatever_the_case_and_slash() {
        assert_eq!(below_with("D:\\Work\\P\\", "d:/work/p/docs/a.md", true), Some("docs/a.md"));
        assert_eq!(below_with("D:\\Work\\P", "d:/work/px/a.md", true), None);
        assert_eq!(below_with("/r/P", "/r/p/a.md", false), None);
        assert_eq!(below_with("/r/p", "/r/p", false), Some(""));
        if cfg!(windows) {
            assert_eq!(resolve_in_root("D:\\Work\\P", "d:/work/p/docs/a.md", "b.md").as_deref(), Some("D:\\Work\\P\\docs\\b.md"));
            assert_eq!(in_root_spelling("D:\\Work\\P", "d:/work/p/docs/a.md"), "D:\\Work\\P\\docs\\a.md");
            assert_eq!(in_root_spelling("D:\\", "d:/a.md"), "D:\\a.md");
        }
        assert_eq!(in_root_spelling("/r/p", "/other/a.md"), "/other/a.md");
    }

    #[test]
    fn links_open_only_http_and_paths_in_the_root() {
        let act = |href: &str| slashed(link_action("/r/p", "/r/p/a.md", href));
        assert_eq!(act("docs/b%20c.md"), LinkAction::Open("/r/p/docs/b c.md".into()));
        assert_eq!(act("docs/x(1).md?v=1#part"), LinkAction::Open("/r/p/docs/x(1).md".into()));
        assert_eq!(act("https://a.dev/x"), LinkAction::External("https://a.dev/x".into()));
        for bad in ["../../x", "%2e%2e/%2e%2e/x", "mailto:a@b", "file:///etc/passwd", "javascript:alert(1)", "#top", "//host/x", "\\\\host\\x", "a%00b", ""] {
            assert_eq!(act(bad), LinkAction::Ignore, "{bad}");
        }
    }
}
