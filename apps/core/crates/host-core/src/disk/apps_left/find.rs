use super::*;

pub fn read_entries(dir: &str) -> Vec<Entry> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    rd.flatten().filter_map(|e| e.file_type().ok().map(|ft| Entry { name: e.file_name().to_string_lossy().into_owned(), dir: ft.is_dir() && !ft.is_symlink(), link: ft.is_symlink() })).collect()
}

pub struct Query<'a> {
    pub app: &'a LeftApp,
    pub installed: bool,
    pub others: &'a [LeftApp],
}

pub fn find_leftovers(q: &Query, roots: &[Root], plat: Plat, readdir: &dyn Fn(&str) -> Vec<Entry>, exists: &dyn Fn(&str) -> bool) -> Vec<Hit> {
    let key = app_key(&q.app.name);
    let publisher = publisher_key(q.app.publisher.as_deref());
    let bundle = q.app.bundle_id.as_ref().map(|b| b.to_lowercase());
    let bundle_key = bundle.as_deref().map(norm).unwrap_or_default();
    let usable = |k: &str, min: usize| k.chars().count() >= min && !generic(k);
    let other_keys: HashSet<String> = q.others.iter().map(|o| app_key(&o.name)).filter(|k| !k.is_empty() && *k != key).collect();
    let other_bundles: HashSet<String> = q.others.iter().filter_map(|o| o.bundle_id.as_ref().map(|b| b.to_lowercase())).filter(|b| Some(b) != bundle.as_ref()).collect();
    let pub_shared = !publisher.is_empty() && q.others.iter().any(|o| publisher_key(o.publisher.as_deref()) == publisher);
    let mut locations: Vec<String> = q.others.iter().filter_map(|o| o.location.clone()).collect();
    if q.installed {
        if let Some(l) = &q.app.location {
            locations.push(l.clone());
        }
    }
    let owned = |p: &str| locations.iter().any(|l| lexical_under(p, l, plat) || lexical_under(l, p, plat));
    let mut order: Vec<String> = Vec::new();
    let mut hits: HashMap<String, Hit> = HashMap::new();
    let mut add = |p: String, base: &'static str, exact: bool, file: bool| {
        let k = p.to_lowercase();
        if let Some(prev) = hits.get(&k) {
            if prev.exact || !exact {
                return;
            }
        }
        if owned(&p) {
            return;
        }
        if !hits.contains_key(&k) {
            order.push(k.clone());
        }
        hits.insert(k, Hit { path: p, base, exact, file, size: None });
    };
    let strip_ext = |s: &str| -> String {
        let l = s.to_lowercase();
        for ext in [".plist", ".savedstate"] {
            if l.ends_with(ext) {
                return s[..s.len() - ext.len()].to_owned();
            }
        }
        s.to_owned()
    };
    let name_match = |raw: &str| -> Option<bool> {
        let lower = raw.to_lowercase();
        let n = norm(&strip_ext(raw));
        if n.is_empty() || other_keys.contains(&n) {
            return None;
        }
        if bundle.is_some() && other_bundles.contains(&strip_ext(&lower)) {
            return None;
        }
        if let Some(b) = &bundle {
            if lower == *b || lower == format!("{b}.plist") || lower == format!("{b}.savedstate") {
                return Some(true);
            }
            if lower.starts_with(&format!("{b}.")) {
                return Some(false);
            }
        }
        if generic(&n) {
            return None;
        }
        if usable(&key, 3) && n == key {
            return Some(true);
        }
        if usable(&bundle_key, 6) && n == bundle_key {
            return Some(true);
        }
        if usable(&key, 4) && n.chars().count() >= 4 && (n.starts_with(&key) || key.starts_with(&n)) {
            if other_keys.iter().any(|o| o.chars().count() >= 4 && (o.starts_with(&n) || n.starts_with(o.as_str()))) {
                return None;
            }
            return Some(false);
        }
        None
    };
    for root in roots {
        for e in readdir(&root.dir) {
            if e.link || (!e.dir && !root.files) {
                continue;
            }
            let full = guard::join(&root.dir, &e.name, plat);
            let n = norm(&e.name);
            if e.dir && !publisher.is_empty() && n == publisher && usable(&publisher, 3) {
                let mut any = false;
                for c in readdir(&full) {
                    if c.link || !c.dir {
                        continue;
                    }
                    if let Some(exact) = name_match(&c.name) {
                        any = true;
                        add(guard::join(&full, &c.name, plat), root.base, exact, false);
                    }
                }
                if !any && !pub_shared && n != key {
                    add(full.clone(), root.base, false, false);
                }
                if n != key {
                    continue;
                }
            }
            if let Some(exact) = name_match(&e.name) {
                add(full, root.base, exact, !e.dir);
            }
        }
    }
    if !q.installed {
        if let Some(l) = q.app.location.as_ref().filter(|l| exists(l)) {
            add(l.clone(), "location", true, false);
        }
    }
    let list: Vec<Hit> = order.into_iter().filter_map(|k| hits.remove(&k)).collect();
    list.iter().filter(|h| !list.iter().any(|o| !std::ptr::eq(*h, o) && lexical_under(&h.path, &o.path, plat) && o.path.to_lowercase() != h.path.to_lowercase())).cloned().collect()
}
