use super::*;

pub trait CanonicalIo {
    fn is_link(&self, p: &str) -> std::io::Result<bool>;
    fn realpath(&self, p: &str) -> std::io::Result<String>;
}

pub struct RealIo;

impl CanonicalIo for RealIo {
    fn is_link(&self, p: &str) -> std::io::Result<bool> {
        std::fs::symlink_metadata(p).map(|m| m.file_type().is_symlink())
    }

    fn realpath(&self, p: &str) -> std::io::Result<String> {
        std::fs::canonicalize(Path::new(p)).map(|p| p.to_string_lossy().into_owned())
    }
}

pub(super) fn not_found(e: &std::io::Error) -> bool {
    e.kind() == std::io::ErrorKind::NotFound
}

pub fn canonical_of(p: &str, plat: Plat, io: &dyn CanonicalIo) -> Option<Canonical> {
    let n = normalize(p, plat);
    let link = match io.is_link(&n) {
        Ok(l) => l,
        Err(e) if not_found(&e) => {
            return match io.realpath(&parent(&n, plat)) {
                Ok(up) => plain_canonical(&up, plat).map(|base| Canonical { path: normalize(&join(&base, &base_name(&n, plat), plat), plat), link: false, missing: true }),
                Err(e) if not_found(&e) => Some(Canonical { path: n, link: false, missing: true }),
                Err(_) => None,
            };
        }
        Err(_) => return None,
    };
    let raw = if link { join(&io.realpath(&parent(&n, plat)).ok()?, &base_name(&n, plat), plat) } else { io.realpath(&n).ok()? };
    let plain = plain_canonical(&raw, plat)?;
    Some(Canonical { path: normalize(&plain, plat), link, missing: false })
}

pub(super) fn canonical_verdict(c: &Canonical, ctx: &GuardContext, plat: Plat) -> Option<&'static str> {
    if !is_absolute(&c.path, plat) {
        return Some("invalid");
    }
    if plat == Plat::Win {
        if win_lexical_bad(&c.path) {
            return Some("invalid");
        }
        let segs = segments(&c.path, plat);
        let checked = if c.link || c.missing { &segs[..segs.len().saturating_sub(1)] } else { &segs[..] };
        if checked.iter().any(|s| short_name(s)) {
            return Some("invalid");
        }
    }
    verdict(&c.path, ctx, plat, false)
}

pub fn resolve_deletable(p: &str, ctx: &GuardContext, plat: Plat, io: &dyn CanonicalIo) -> Result<Canonical, &'static str> {
    if let Some(reason) = check_deletable(p, ctx, plat) {
        return Err(reason);
    }
    let c = canonical_of(p, plat, io).ok_or("invalid")?;
    match canonical_verdict(&c, ctx, plat) {
        Some(reason) => Err(reason),
        None => Ok(c),
    }
}

pub fn same_canonical(a: &Canonical, b: &Canonical, plat: Plat) -> bool {
    a.link == b.link && a.missing == b.missing && key_of(&a.path, plat) == key_of(&b.path, plat)
}

pub fn top_level(paths: &[String], plat: Plat) -> Vec<String> {
    let mut seen: Vec<(String, String)> = Vec::new();
    for p in paths {
        let k = key_of(p, plat);
        if !seen.iter().any(|(sk, _)| *sk == k) {
            seen.push((k, normalize(p, plat)));
        }
    }
    let list: Vec<String> = seen.into_iter().map(|(_, p)| p).collect();
    list.iter().filter(|p| !list.iter().any(|q| q != *p && key_of(q, plat) != key_of(p, plat) && is_under(p, q, plat))).cloned().collect()
}

pub fn path_key(p: &str, plat: Plat) -> String {
    let t = p.trim_end_matches(['\\', '/']);
    if plat == Plat::Linux {
        t.to_owned()
    } else {
        t.to_lowercase()
    }
}
