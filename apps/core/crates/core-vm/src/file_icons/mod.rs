use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::OnceLock;

use serde::Serialize;

use crate::js_re::Re;

const TABLE: &str = include_str!("rules.tsv");
const MEMO_MAX: usize = 5000;

struct Rule {
    re: Re,
    icon: &'static str,
    path: bool,
}

struct Tables {
    file: Vec<Rule>,
    folder: Vec<Rule>,
    default_file: &'static str,
    default_folder: &'static str,
    dark: HashSet<&'static str>,
    themed_file: HashSet<&'static str>,
    themed_folder: HashSet<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AtomIcon {
    pub src: String,
    pub themed: bool,
}

fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = Tables { file: Vec::new(), folder: Vec::new(), default_file: "default", default_folder: "folder", dark: HashSet::new(), themed_file: HashSet::new(), themed_folder: HashSet::new() };
        for line in TABLE.lines() {
            let f: Vec<&'static str> = line.split('\t').collect();
            match f.as_slice() {
                ["F", re, icon] => t.file.push(Rule { re: Re::new(re, "i"), icon, path: re.contains('/') }),
                ["D", re, icon] => t.folder.push(Rule { re: Re::new(re, "i"), icon, path: false }),
                ["DEFAULT_FILE", v] => t.default_file = v,
                ["DEFAULT_FOLDER", v] => t.default_folder = v,
                ["DARK_FILE_ICONS", v] => t.dark = v.split(',').collect(),
                ["THEMED_FILE_ICONS", v] => t.themed_file = v.split(',').collect(),
                ["THEMED_FOLDER_ICONS", v] => t.themed_folder = v.split(',').collect(),
                _ => {}
            }
        }
        t
    })
}

thread_local! {
    static NAME_MEMO: RefCell<HashMap<String, (&'static str, usize)>> = RefCell::new(HashMap::new());
    static FOLDER_MEMO: RefCell<HashMap<String, &'static str>> = RefCell::new(HashMap::new());
}

pub fn file_icon_name(name: &str, path: &str) -> &'static str {
    let t = tables();
    let lower = name.to_lowercase();
    let cached = NAME_MEMO.with(|m| m.borrow().get(&lower).copied());
    let (icon, at) = cached.unwrap_or_else(|| {
        let chars: Vec<char> = name.chars().collect();
        let hit = t.file.iter().enumerate().find(|(_, r)| !r.path && r.re.is_match_chars(&chars)).map_or((t.default_file, usize::MAX), |(i, r)| (r.icon, i));
        NAME_MEMO.with(|m| {
            let mut m = m.borrow_mut();
            if m.len() >= MEMO_MAX {
                m.clear();
            }
            m.insert(lower, hit);
        });
        hit
    });
    let full: Vec<char> = path.replace('\\', "/").chars().collect();
    t.file.iter().enumerate().take_while(|(i, _)| *i < at).find(|(_, r)| r.path && r.re.is_match_chars(&full)).map_or(icon, |(_, r)| r.icon)
}

pub fn folder_icon_name(name: &str) -> &'static str {
    let t = tables();
    let lower = name.to_lowercase();
    if let Some(i) = FOLDER_MEMO.with(|m| m.borrow().get(&lower).copied()) {
        return i;
    }
    let chars: Vec<char> = name.chars().collect();
    let icon = t.folder.iter().find(|r| r.re.is_match_chars(&chars)).map_or(t.default_folder, |r| r.icon);
    FOLDER_MEMO.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() >= MEMO_MAX {
            m.clear();
        }
        m.insert(lower, icon);
    });
    icon
}

pub fn file_icon(name: &str, path: &str, dark: bool) -> AtomIcon {
    let t = tables();
    let icon = file_icon_name(name, path);
    if t.themed_file.contains(icon) {
        return AtomIcon { src: format!("/file-icons/files/{icon}.svg"), themed: true };
    }
    let suffix = if dark && t.dark.contains(icon) { "_dark" } else { "" };
    AtomIcon { src: format!("/file-icons/files/{icon}{suffix}.svg"), themed: false }
}

pub fn folder_icon(name: &str, open: bool) -> AtomIcon {
    let icon = folder_icon_name(name);
    let dir = if open { "foldersOpen" } else { "folders" };
    AtomIcon { src: format!("/file-icons/{dir}/{icon}.svg"), themed: tables().themed_folder.contains(icon) }
}

pub fn open_directories<'a>(files: impl IntoIterator<Item = &'a str>, key: impl Fn(&str) -> String) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for file in files {
        let mut p = file.trim_end_matches(['\\', '/']).to_string();
        while let Some(cut) = p.rfind(['\\', '/']).filter(|c| *c > 0) {
            p.truncate(cut);
            let k = key(&p);
            if !out.insert(k) {
                break;
            }
        }
    }
    out
}
