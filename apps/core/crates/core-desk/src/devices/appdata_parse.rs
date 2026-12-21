use super::parse::{err, err_detail};
use crate::apk::analyze::locale_cmp;
use crate::js;
use crate::run::android::jsre::{g, Js};
use serde_json::{json, Value};

pub fn is_data_file_name(v: &str) -> bool {
    static NAME: Js = Js::new(r"^(?![.-])[A-Za-z0-9._+-]{1,128}$", "");
    NAME.test(v)
}

pub fn parse_data_list(out: &str) -> (Vec<Value>, Vec<Value>, u64) {
    static LINE: Js = Js::new(r"^\s*(\d+)\s+(databases|shared_prefs)\/(.+?)\s*$", "");
    static SIDE: Js = Js::new(r"-(wal|shm|journal)$", "");
    let mut db_names: Vec<(String, u64)> = Vec::new();
    let mut prefs: Vec<(String, u64)> = Vec::new();
    let mut skipped = 0;
    for line in out.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let Some(m) = LINE.exec(line) else { continue };
        let (size, dir, name) = (g(&m, 1).unwrap_or("0").parse::<u64>().unwrap_or(0), g(&m, 2).unwrap_or(""), g(&m, 3).unwrap_or("").to_string());
        if !is_data_file_name(&name) {
            skipped += 1;
            continue;
        }
        if dir == "databases" {
            match db_names.iter_mut().find(|(n, _)| *n == name) {
                Some(e) => e.1 = size,
                None => db_names.push((name, size)),
            }
        } else if name.ends_with(".xml") {
            prefs.push((name, size));
        }
    }
    let mut databases: Vec<(String, u64, bool)> = db_names.iter().filter(|(n, _)| !SIDE.test(n)).map(|(n, s)| (n.clone(), *s, db_names.iter().any(|(o, _)| *o == format!("{n}-wal")))).collect();
    databases.sort_by(|a, b| locale_cmp(&a.0, &b.0));
    prefs.sort_by(|a, b| locale_cmp(&a.0, &b.0));
    let dbs = databases.into_iter().map(|(n, s, w)| if w { json!({"name": n, "size": s, "wal": true}) } else { json!({"name": n, "size": s}) }).collect();
    (dbs, prefs.into_iter().map(|(n, s)| json!({"name": n, "size": s})).collect(), skipped)
}

pub fn run_as_failure(out: &str) -> Option<Value> {
    static NOT_DEBUG: Js = Js::new(r"not debuggable", "i");
    static UNKNOWN: Js = Js::new(r"unknown package|is unknown|not an application|package .* not found", "i");
    static RUNAS: Js = Js::new(r"run-as:", "i");
    static WS: Js = Js::new(r"\s+", "g");
    if NOT_DEBUG.test(out) {
        return Some(err("not-debuggable"));
    }
    if UNKNOWN.test(out) {
        return Some(err("unknown-package"));
    }
    if RUNAS.test(out) {
        return Some(err_detail("denied", &js::slice(WS.replace_all(out, " ").trim(), 200)));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_databases_with_wal_and_prefs() {
        let out = "100 databases/a.db\n20 databases/a.db-wal\n5 databases/a.db-shm\n9 shared_prefs/p.xml\n3 shared_prefs/bad name.xml\n7 databases/.hidden\n";
        let (dbs, prefs, skipped) = parse_data_list(out);
        assert_eq!(dbs, vec![json!({"name": "a.db", "size": 100, "wal": true})]);
        assert_eq!(prefs, vec![json!({"name": "p.xml", "size": 9})]);
        assert_eq!(skipped, 2);
        assert_eq!(run_as_failure("run-as: package not debuggable: x").unwrap()["error"], json!("not-debuggable"));
    }
}
