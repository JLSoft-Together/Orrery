use core_vm::http_file::HttpFile;
use std::collections::BTreeMap;

pub const ENV_PREFIX: &str = "ccm.http.env:";
pub const ENV_KEEP: usize = 100;

pub fn folder_of(path: &str) -> &str {
    path.rsplit_once(['/', '\\']).map_or("", |(d, _)| d)
}

pub fn env_key(path: &str) -> String {
    format!("{ENV_PREFIX}{}", folder_of(path))
}

pub fn remembered(map: &BTreeMap<String, String>, path: &str) -> Option<String> {
    map.get(&env_key(path)).filter(|v| !v.is_empty()).cloned()
}

pub fn remember(map: &mut BTreeMap<String, String>, path: &str, env: Option<&str>) {
    let key = env_key(path);
    match env {
        Some(name) => {
            map.insert(key.clone(), name.to_owned());
            let mine: Vec<String> = map.keys().filter(|k| k.starts_with(ENV_PREFIX) && **k != key).cloned().collect();
            let extra = (mine.len() + 1).saturating_sub(ENV_KEEP);
            for k in mine.into_iter().take(extra) {
                map.remove(&k);
            }
        }
        None => {
            map.remove(&key);
        }
    }
}

pub fn request_at(file: &HttpFile, line: usize) -> Option<usize> {
    file.requests.iter().position(|r| r.start_line <= line && line <= r.end_line)
}

pub fn pick_env(current: Option<&str>, remembered: Option<&str>, names: &[String]) -> Option<String> {
    [current, remembered].into_iter().flatten().find(|n| names.iter().any(|x| x == n)).map(str::to_owned).or_else(|| names.first().cloned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_vm::http_file::parse_http_file;

    #[test]
    fn env_is_keyed_by_the_folder_and_pruned() {
        let mut m = BTreeMap::new();
        remember(&mut m, "/r/api/a.http", Some("dev"));
        assert_eq!(remembered(&m, "/r/api/b.rest").as_deref(), Some("dev"));
        assert_eq!(remembered(&m, "/r/other/a.http"), None);
        remember(&mut m, "C:\\r\\api\\a.http", Some("prod"));
        assert_eq!(remembered(&m, "C:\\r\\api\\z.http").as_deref(), Some("prod"));
        remember(&mut m, "/r/api/a.http", None);
        assert_eq!(remembered(&m, "/r/api/a.http"), None);
        for i in 0..(ENV_KEEP + 20) {
            remember(&mut m, &format!("/d{i}/x.http"), Some("e"));
        }
        assert_eq!(m.keys().filter(|k| k.starts_with(ENV_PREFIX)).count(), ENV_KEEP);
        assert!(m.contains_key(&env_key(&format!("/d{}/x.http", ENV_KEEP + 19))));
    }

    #[test]
    fn pick_prefers_current_then_remembered_then_first() {
        let names = vec!["dev".to_owned(), "prod".to_owned()];
        assert_eq!(pick_env(Some("prod"), Some("dev"), &names).as_deref(), Some("prod"));
        assert_eq!(pick_env(Some("gone"), Some("prod"), &names).as_deref(), Some("prod"));
        assert_eq!(pick_env(None, Some("gone"), &names).as_deref(), Some("dev"));
        assert_eq!(pick_env(None, None, &[]), None);
    }

    #[test]
    fn request_at_covers_the_whole_block() {
        let text = "### one\nGET http://a\n\n###\nPOST http://b\n\nbody\n";
        let f = parse_http_file(text);
        assert_eq!(f.requests.len(), 2);
        assert_eq!(request_at(&f, 1), Some(0));
        assert_eq!(request_at(&f, 3), Some(0));
        assert_eq!(request_at(&f, 4), Some(1));
        assert_eq!(request_at(&f, 7), Some(1));
        assert_eq!(request_at(&f, 99), None);
    }
}
