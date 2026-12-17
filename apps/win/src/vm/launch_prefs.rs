use core_vm::entities::dir_key;
use core_vm::shortcuts::mru::mru_order;
use core_vm::workspace::templates::{DEFAULTS_MAX, LaunchTemplate, ProjectDefaults, TEMPLATE_MAX, clean_defaults, clean_templates};
use serde::{Deserialize, Serialize};

pub const MRU_MAX: usize = 60;
pub const RECENT_MAX: usize = 8;
const SEP: char = '\u{1f}';

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MruEntry {
    pub machine: String,
    pub path: String,
    pub at: i64,
}

pub fn mru_key(machine: &str, path: &str) -> String {
    if machine == crate::vm::machines::LOCAL_ID {
        format!("{machine}{SEP}{}", dir_key(path))
    } else {
        format!("{machine}{SEP}{}", path.trim_end_matches(['\\', '/']))
    }
}

pub fn clean_text(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n").chars().filter(|c| *c == '\n' || *c == '\t' || !c.is_control()).collect()
}

pub fn touch(list: &[MruEntry], machine: &str, path: &str, at: i64) -> Vec<MruEntry> {
    if machine.is_empty() || path.is_empty() {
        return list.to_vec();
    }
    let key = mru_key(machine, path);
    let mut out = vec![MruEntry { machine: machine.to_owned(), path: path.to_owned(), at }];
    out.extend(list.iter().filter(|e| mru_key(&e.machine, &e.path) != key).cloned());
    out.truncate(MRU_MAX);
    out
}

pub fn stamp_of(list: &[MruEntry], key: &str) -> f64 {
    list.iter().find(|e| mru_key(&e.machine, &e.path) == key).map_or(0.0, |e| e.at as f64)
}

pub fn order_keys(keys: &[String], current: Option<&str>, list: &[MruEntry]) -> Vec<String> {
    mru_order(keys, current, |k| stamp_of(list, k))
}

pub fn recent_paths(list: &[MruEntry], machine: &str, known: &[&str]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for e in list.iter().filter(|e| e.machine == machine) {
        let Some(path) = known.iter().find(|k| dir_key(k) == dir_key(&e.path)) else { continue };
        if !seen.iter().any(|s| dir_key(s) == dir_key(path)) {
            seen.push((*path).to_owned());
        }
        if seen.len() >= RECENT_MAX {
            break;
        }
    }
    seen
}

pub fn sanitize_mru(list: Vec<MruEntry>) -> Vec<MruEntry> {
    let mut seen = std::collections::HashSet::new();
    let mut out: Vec<MruEntry> = list
        .into_iter()
        .filter(|e| !e.machine.is_empty() && e.machine.len() <= 128 && !e.path.is_empty() && e.path.len() <= 1024 && e.at >= 0)
        .filter(|e| seen.insert(mru_key(&e.machine, &e.path)))
        .collect();
    out.sort_by_key(|e| std::cmp::Reverse(e.at));
    out.truncate(MRU_MAX);
    out
}

pub fn sanitize_templates(list: &[LaunchTemplate]) -> Vec<LaunchTemplate> {
    let cleaned: Vec<LaunchTemplate> = list.iter().cloned().map(|mut t| {
        t.prompt = t.prompt.map(|p| clean_text(&p)).filter(|p| !p.trim().is_empty());
        t
    }).collect();
    let mut out = clean_templates(&serde_json::to_value(cleaned).unwrap_or_default());
    out.truncate(TEMPLATE_MAX);
    out
}

pub fn sanitize_defaults(d: &ProjectDefaults, templates: &[LaunchTemplate]) -> ProjectDefaults {
    let mut out = clean_defaults(&serde_json::to_value(d).unwrap_or_default());
    for (_, v) in &mut out.0 {
        if v.template.as_ref().is_some_and(|id| !templates.iter().any(|t| &t.id == id && t.agent == v.agent)) {
            v.template = None;
        }
    }
    let over = out.0.len().saturating_sub(DEFAULTS_MAX);
    out.0.drain(..over);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(m: &str, p: &str, at: i64) -> MruEntry {
        MruEntry { machine: m.into(), path: p.into(), at }
    }

    #[test]
    fn touch_moves_to_front_dedups_by_dir_key_and_caps() {
        let l = touch(&[e("local", "C:\\w\\a", 1)], "local", "c:/w/a/", 5);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].at, 5);
        let mut l = Vec::new();
        for i in 0..MRU_MAX + 10 {
            l = touch(&l, "local", &format!("/p{i}"), i as i64);
        }
        assert_eq!(l.len(), MRU_MAX);
        assert_eq!(l[0].path, format!("/p{}", MRU_MAX + 9));
        assert_eq!(touch(&l, "", "/x", 1), l);
        assert_eq!(touch(&l, "local", "", 1), l);
    }

    #[test]
    fn same_path_on_two_machines_stays_two_entries_and_only_local_ignores_case() {
        let l = touch(&touch(&[], "local", "/w/a", 1), "peer1", "/w/a", 2);
        assert_eq!(l.len(), 2);
        assert_eq!(touch(&l, "local", "/W/A/", 3).len(), 2);
        assert_eq!(touch(&l, "peer1", "/W/A", 3).len(), 3);
        assert_eq!(touch(&l, "peer1", "/w/a/", 3).len(), 2);
    }

    #[test]
    fn sanitize_caps_a_hand_edited_list_at_sixty() {
        let big: Vec<MruEntry> = (0..100).map(|i| e("local", &format!("/p{i}"), i)).collect();
        let out = sanitize_mru(big);
        assert_eq!((out.len(), out[0].path.as_str()), (MRU_MAX, "/p99"));
    }

    #[test]
    fn templates_lose_control_characters_and_defaults_lose_dead_template_ids() {
        let t = LaunchTemplate { id: "t".into(), name: "n".into(), agent: "claude".into(), model: None, permission_mode: None, effort: None, prompt: Some("a\u{1b}[31m\r\nb\u{7}".into()) };
        let out = sanitize_templates(std::slice::from_ref(&t));
        assert_eq!(out[0].prompt.as_deref(), Some("a[31m\nb"));
        let mut d = ProjectDefaults::default();
        d.0.push(("/a".into(), core_vm::workspace::templates::ProjectDefault { agent: "claude".into(), template: Some("t".into()) }));
        d.0.push(("/b".into(), core_vm::workspace::templates::ProjectDefault { agent: "claude".into(), template: Some("gone".into()) }));
        d.0.push(("/c".into(), core_vm::workspace::templates::ProjectDefault { agent: "codex".into(), template: Some("t".into()) }));
        let out = sanitize_defaults(&d, &[t]);
        assert_eq!(out.0.iter().map(|(_, v)| v.template.clone()).collect::<Vec<_>>(), [Some("t".into()), None, None]);
    }

    #[test]
    fn order_puts_current_first_then_recent_then_tree_order() {
        let list = vec![e("local", "/w/c", 9), e("local", "/w/b", 5)];
        let keys: Vec<String> = ["/w/a", "/w/b", "/w/c", "/w/d"].iter().map(|p| mru_key("local", p)).collect();
        let cur = mru_key("local", "/w/b");
        let out = order_keys(&keys, Some(&cur), &list);
        assert_eq!(out, vec![keys[1].clone(), keys[2].clone(), keys[0].clone(), keys[3].clone()]);
        assert_eq!(order_keys(&keys, None, &list), vec![keys[2].clone(), keys[1].clone(), keys[0].clone(), keys[3].clone()]);
        assert!(order_keys(&[] as &[String], None, &list).is_empty());
    }

    #[test]
    fn recent_paths_only_lists_known_dirs_of_that_machine_max_eight() {
        let mut l = Vec::new();
        for i in 0..12 {
            l = touch(&l, "local", &format!("/w/p{i}"), i);
        }
        l = touch(&l, "peer", "/w/p11", 99);
        let known: Vec<String> = (0..12).map(|i| format!("/w/p{i}")).collect();
        let known_ref: Vec<&str> = known.iter().map(String::as_str).collect();
        let r = recent_paths(&l, "local", &known_ref);
        assert_eq!(r.len(), RECENT_MAX);
        assert_eq!(r[0], "/w/p11");
        assert!(recent_paths(&l, "local", &["/gone"]).is_empty());
        assert!(recent_paths(&[], "local", &known_ref).is_empty());
    }

    #[test]
    fn sanitize_drops_junk_and_orders_by_time() {
        let out = sanitize_mru(vec![e("", "/x", 1), e("local", "", 1), e("local", "/a", 3), e("local", "/a", 4), e("local", "/b", 9), e("local", "/c", -1)]);
        assert_eq!(out.iter().map(|x| x.path.as_str()).collect::<Vec<_>>(), ["/b", "/a"]);
    }
}
