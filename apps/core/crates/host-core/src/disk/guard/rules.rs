use super::*;

pub(super) fn is_volume_root(n: &str, plat: Plat) -> bool {
    if plat != Plat::Win {
        return n == "/";
    }
    let b = n.as_bytes();
    if drive_at(b) && (b.len() == 2 || (b.len() == 3 && b[2] == b'\\')) {
        return true;
    }
    root_of(n, plat).trim_end_matches('\\').to_lowercase() == n.trim_end_matches('\\').to_lowercase()
}

pub(super) fn is_drive_root(root: &str) -> bool {
    let b = root.as_bytes();
    b.len() == 3 && drive_at(b) && b[2] == b'\\'
}

pub(super) fn system_reason(n: &str, plat: Plat) -> bool {
    if plat == Plat::Win {
        let root = root_of(n, plat);
        if !is_drive_root(&root) {
            return false;
        }
        if WIN_SUBTREE.iter().any(|d| is_under(n, &format!("{root}{d}"), plat)) {
            return true;
        }
        return WIN_SELF.iter().any(|d| key_of(n, plat) == key_of(&format!("{root}{d}"), plat));
    }
    let (sub, own): (&[&str], &[&str]) = if plat == Plat::Mac { (&MAC_SUBTREE, &MAC_SELF) } else { (&UNIX_SUBTREE, &UNIX_SELF) };
    if sub.iter().any(|d| is_under(n, d, plat)) {
        return true;
    }
    own.iter().any(|d| key_of(n, plat) == key_of(d, plat))
}

pub(super) fn segments(n: &str, plat: Plat) -> Vec<String> {
    let (_, rest) = split_root(n, plat);
    rest.split(|c| if plat == Plat::Win { is_sep(c) } else { c == '/' }).filter(|s| !s.is_empty()).map(str::to_owned).collect()
}

pub(super) fn bad_segment(s: &str) -> bool {
    s.ends_with('.') || s.ends_with(' ') || s.chars().any(|c| matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|'))
}

pub(super) fn win_lexical_bad(n: &str) -> bool {
    segments(n, Plat::Win).iter().any(|s| bad_segment(s))
}

pub fn short_name(s: &str) -> bool {
    let Some(tilde) = s.find('~') else { return false };
    let head = &s[..tilde];
    let n = head.chars().count();
    if !(1..=6).contains(&n) {
        return false;
    }
    let tail = &s[tilde + 1..];
    let digits = tail.chars().take_while(char::is_ascii_digit).count();
    if !(1..=6).contains(&digits) {
        return false;
    }
    let ext = &tail[digits..];
    if ext.is_empty() {
        return true;
    }
    let Some(e) = ext.strip_prefix('.') else { return false };
    !e.contains('.') && e.chars().count() <= 3
}

pub(super) fn aliases(n: &str, plat: Plat) -> Vec<String> {
    if plat != Plat::Win {
        return vec![n.to_owned()];
    }
    let b = n.as_bytes();
    if b.len() >= 2 && b[0] == b'\\' && b[1] == b'\\' {
        let body = &n[2..];
        let mut parts = body.splitn(3, '\\');
        let host = parts.next().unwrap_or("");
        let share = parts.next().unwrap_or("");
        let rest = parts.next().unwrap_or("");
        let sb = share.as_bytes();
        if !host.is_empty() && sb.len() == 2 && sb[0].is_ascii_alphabetic() && sb[1] == b'$' {
            let letter = (sb[0] as char).to_ascii_uppercase();
            return vec![n.to_owned(), normalize(&format!("{letter}:\\{rest}"), plat)];
        }
    }
    vec![n.to_owned()]
}

pub(super) fn home_lists(plat: Plat) -> (&'static [&'static str], &'static [&'static str]) {
    match plat {
        Plat::Win => (&HOME_SELF_WIN, &HOME_TREE_WIN),
        Plat::Mac => (&HOME_SELF_MAC, &HOME_TREE_MAC),
        Plat::Linux => (&HOME_SELF_UNIX, &HOME_TREE_UNIX),
    }
}

pub(super) fn user_parents(n: &str, home: &str, plat: Plat) -> Vec<String> {
    let mut out = Vec::new();
    if !home.is_empty() {
        out.push(parent(home, plat));
    }
    match plat {
        Plat::Win => {
            let root = root_of(n, plat);
            if is_drive_root(&root) {
                out.push(format!("{root}Users"));
            }
        }
        Plat::Mac => out.extend(["/Users".to_owned(), "/Volumes".to_owned()]),
        Plat::Linux => out.extend(["/home".to_owned(), "/mnt".to_owned(), "/media".to_owned()]),
    }
    out
}

pub(super) fn is_protected(n: &str, ctx: &GuardContext, plat: Plat) -> bool {
    let home = if ctx.home.is_empty() { String::new() } else { normalize(&ctx.home, plat) };
    let (own, tree) = home_lists(plat);
    let mut keep: Vec<String> = vec![home.clone()];
    keep.extend(ctx.keep.iter().cloned());
    keep.extend(ctx.volumes.iter().cloned());
    if !home.is_empty() {
        keep.extend(own.iter().map(|s| join(&home, s, plat)));
    }
    if keep.iter().any(|k| !k.is_empty() && is_under(k, n, plat)) {
        return true;
    }
    let trees: Vec<String> = if home.is_empty() { Vec::new() } else { tree.iter().map(|s| join(&home, s, plat)).collect() };
    if trees.iter().any(|k| !k.is_empty() && (is_under(n, k, plat) || is_under(k, n, plat))) {
        return true;
    }
    let up = parent(n, plat);
    if up != n && user_parents(n, &home, plat).iter().any(|u| key_of(u, plat) == key_of(&up, plat)) {
        return true;
    }
    if plat == Plat::Linux && key_of(&parent(&up, plat), plat) == "/media" {
        return true;
    }
    !home.is_empty() && key_of(&up, plat) == key_of(&home, plat) && base_name(n, plat).to_lowercase().starts_with("onedrive")
}

pub(super) fn verdict(n: &str, ctx: &GuardContext, plat: Plat, need_root: bool) -> Option<&'static str> {
    for a in aliases(n, plat) {
        if is_volume_root(&a, plat) {
            return Some("root");
        }
        if system_reason(&a, plat) {
            return Some("system");
        }
        if is_protected(&a, ctx, plat) {
            return Some("protected");
        }
    }
    if need_root && !ctx.roots.iter().any(|r| is_under(n, r, plat)) {
        return Some("outside");
    }
    None
}

pub fn check_deletable(p: &str, ctx: &GuardContext, plat: Plat) -> Option<&'static str> {
    if p.is_empty() || p.contains('\0') || p.chars().count() > MAX_PATH_CHARS {
        return Some("invalid");
    }
    if !is_absolute(p, plat) {
        return Some("relative");
    }
    let n = normalize(p, plat);
    if plat == Plat::Win && win_lexical_bad(&n) {
        return Some("invalid");
    }
    verdict(&n, ctx, plat, true)
}

pub fn plain_canonical(raw: &str, plat: Plat) -> Option<String> {
    if plat != Plat::Win {
        return Some(raw.to_owned());
    }
    let b = raw.as_bytes();
    let prefixed = b.len() >= 4 && is_sep(b[0] as char) && is_sep(b[1] as char) && (b[2] == b'?' || b[2] == b'.') && is_sep(b[3] as char);
    if !prefixed {
        return Some(raw.to_owned());
    }
    let rest = &raw[4..];
    let rb = rest.as_bytes();
    if drive_at(rb) && rb.len() >= 3 && is_sep(rb[2] as char) {
        return Some(rest.to_owned());
    }
    if rest.len() >= 4 && rest[..3].eq_ignore_ascii_case("UNC") && is_sep(rb[3] as char) {
        return Some(format!("\\\\{}", &rest[4..]));
    }
    None
}
