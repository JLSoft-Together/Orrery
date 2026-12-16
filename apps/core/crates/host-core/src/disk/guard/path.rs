use super::*;

pub(super) fn win_root(p: &str) -> (String, &str) {
    let b = p.as_bytes();
    if drive_at(b) {
        let letter = (b[0] as char).to_ascii_uppercase();
        let rest = &p[2..];
        if rest.starts_with(is_sep) {
            return (format!("{letter}:\\"), &rest[1..]);
        }
        return (format!("{letter}:"), rest);
    }
    if p.len() >= 2 && p.starts_with(is_sep) && p[1..].starts_with(is_sep) {
        let body = &p[2..];
        let mut parts = body.splitn(3, is_sep);
        let a = parts.next().unwrap_or("");
        let c = parts.next();
        let rest = parts.next().unwrap_or("");
        if !a.is_empty() {
            if let Some(c) = c.filter(|c| !c.is_empty()) {
                return (format!("\\\\{a}\\{c}\\"), rest);
            }
        }
        return ("\\".into(), body);
    }
    if p.starts_with(is_sep) {
        return ("\\".into(), &p[1..]);
    }
    (String::new(), p)
}

pub(super) fn split_root(p: &str, plat: Plat) -> (String, &str) {
    if plat == Plat::Win {
        return win_root(p);
    }
    if let Some(rest) = p.strip_prefix('/') {
        return ("/".into(), rest);
    }
    (String::new(), p)
}

pub fn root_of(p: &str, plat: Plat) -> String {
    split_root(p, plat).0
}

pub fn normalize(p: &str, plat: Plat) -> String {
    let (root, rest) = split_root(p, plat);
    let mut segs: Vec<&str> = Vec::new();
    let split: Box<dyn Iterator<Item = &str>> = if plat == Plat::Win { Box::new(rest.split(is_sep)) } else { Box::new(rest.split('/')) };
    for s in split {
        match s {
            "" | "." => {}
            ".." => {
                if segs.last().is_some_and(|l| *l != "..") {
                    segs.pop();
                } else if root.is_empty() {
                    segs.push("..");
                }
            }
            other => segs.push(other),
        }
    }
    let body = segs.join(&plat.sep().to_string());
    if root.is_empty() && body.is_empty() {
        return ".".into();
    }
    format!("{root}{body}")
}

pub(super) fn key_of(p: &str, plat: Plat) -> String {
    let n = normalize(p, plat);
    if plat == Plat::Linux {
        n
    } else {
        n.to_lowercase()
    }
}

pub fn join(base: &str, child: &str, plat: Plat) -> String {
    normalize(&format!("{base}{}{child}", plat.sep()), plat)
}

pub fn parent(n: &str, plat: Plat) -> String {
    let (root, rest) = split_root(n, plat);
    let trimmed = rest.trim_end_matches(|c| if plat == Plat::Win { is_sep(c) } else { c == '/' });
    match trimmed.rfind(|c| if plat == Plat::Win { is_sep(c) } else { c == '/' }) {
        Some(i) => format!("{root}{}", &trimmed[..i]),
        None if !root.is_empty() => root,
        None => ".".into(),
    }
}

pub fn base_name(n: &str, plat: Plat) -> String {
    let (_, rest) = split_root(n, plat);
    rest.split(|c| if plat == Plat::Win { is_sep(c) } else { c == '/' }).rfind(|s| !s.is_empty()).unwrap_or("").to_owned()
}

pub fn is_under(child: &str, base: &str, plat: Plat) -> bool {
    let c = key_of(child, plat);
    let b = key_of(base, plat);
    if c == b {
        return true;
    }
    let sep = plat.sep();
    let prefix = if b.ends_with(sep) { b } else { format!("{b}{sep}") };
    c.starts_with(&prefix)
}
