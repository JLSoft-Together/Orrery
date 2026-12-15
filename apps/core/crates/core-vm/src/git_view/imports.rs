use std::sync::OnceLock;

use crate::diff::{change_blocks, Block, DiffFile, DiffHunk, DiffLine, LineType};
use crate::js::js_trim;
use crate::js_re::Re;

pub struct ImportSyntax {
    line: Re,
    item: Option<Re>,
    opener: Option<Re>,
}

impl ImportSyntax {
    pub fn has_list(&self) -> bool {
        self.item.is_some() && self.opener.is_some()
    }

    pub fn has_item(&self) -> bool {
        self.item.is_some()
    }

    pub fn has_opener(&self) -> bool {
        self.opener.is_some()
    }
}

struct Table {
    js: ImportSyntax,
    kotlin: ImportSyntax,
    java: ImportSyntax,
    dart: ImportSyntax,
    python: ImportSyntax,
}

fn syn(line: &str, item: Option<&str>, opener: Option<&str>) -> ImportSyntax {
    ImportSyntax { line: Re::new(line, ""), item: item.map(|s| Re::new(s, "")), opener: opener.map(|s| Re::new(s, "")) }
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| Table {
        js: syn(
            r#"^\s*(import\b.*|export\s+(type\s+)?(\*|\{[^}]*\})\s*(as\s+[\w$]+\s*)?from\s*['"][^'"]+['"]\s*;?|(const|let|var)\s+[\w${},\s]+=\s*require\(\s*['"][^'"]+['"]\s*\)\s*;?|\}\s*from\s*['"][^'"]+['"]\s*;?)\s*$"#,
            Some(r"^\s*(type\s+)?[\w$]+(\s+as\s+[\w$]+)?\s*,?\s*$"),
            Some(r#"^\s*(import|export)\b[^'"]*\{[^}]*$"#),
        ),
        kotlin: syn(r"^\s*import\s+[\w.`*]+(\s+as\s+\w+)?\s*;?\s*$", None, None),
        java: syn(r"^\s*import\s+(static\s+)?[\w.]+(\.\*)?\s*;\s*$", None, None),
        dart: syn(
            r#"^\s*(import|export|part)\s+['"][^'"]+['"].*$"#,
            Some(r"^\s*(show|hide|as|deferred\s+as)\b[^;{}()]*;?\s*$"),
            Some(r#"^\s*(import|export)\s+['"][^'"]+['"][^;]*$"#),
        ),
        python: syn(
            r"^\s*(import\s+[\w.]+(\s+as\s+\w+)?(\s*,\s*[\w.]+(\s+as\s+\w+)?)*|from\s+[.\w]+\s+import\s+.+)\s*$",
            Some(r"^\s*([\w.]+(\s+as\s+\w+)?\s*,?|\))\s*$"),
            Some(r"^\s*from\s+[.\w]+\s+import\s*\([\w\s,]*$"),
        ),
    })
}

pub fn import_syntax(path: &str) -> Option<&'static ImportSyntax> {
    let dot = path.rfind('.')?;
    let ext = &path[dot + 1..];
    if ext.is_empty() || ext.contains(['/', '\\']) {
        return None;
    }
    let t = table();
    match ext.to_lowercase().as_str() {
        "ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs" | "vue" | "svelte" => Some(&t.js),
        "kt" | "kts" => Some(&t.kotlin),
        "java" => Some(&t.java),
        "dart" => Some(&t.dart),
        "py" | "pyi" => Some(&t.python),
        _ => None,
    }
}

fn blank(s: &str) -> bool {
    js_trim(s).is_empty()
}

fn inside_list(lines: &[DiffLine], from: usize, syn: &ImportSyntax) -> bool {
    let (Some(item), Some(opener)) = (&syn.item, &syn.opener) else {
        return false;
    };
    for l in lines[..from.min(lines.len())].iter().rev() {
        if l.kind == LineType::Note || blank(&l.text) {
            continue;
        }
        if opener.is_match(&l.text) {
            return true;
        }
        if !item.is_match(&l.text) {
            return false;
        }
    }
    false
}

pub fn import_only(block: &Block, lines: &[DiffLine], syn: &ImportSyntax) -> bool {
    let texts: Vec<&str> = block.dels.iter().chain(&block.adds).map(|l| l.text.as_str()).filter(|t| !blank(t)).collect();
    if texts.is_empty() {
        return false;
    }
    let opener = |t: &str| syn.opener.as_ref().is_some_and(|o| o.is_match(t));
    let opens = texts.iter().any(|t| opener(t));
    let mut listed: Option<bool> = None;
    texts.iter().all(|t| {
        if syn.line.is_match(t) || opener(t) {
            return true;
        }
        if !syn.item.as_ref().is_some_and(|i| i.is_match(t)) {
            return false;
        }
        *listed.get_or_insert_with(|| opens || inside_list(lines, block.from, syn))
    })
}

fn hunk_of(lines: Vec<DiffLine>, old_no: i64, new_no: i64, section: &str) -> DiffHunk {
    let old_count = lines.iter().filter(|l| matches!(l.kind, LineType::Ctx | LineType::Del)).count() as i64;
    let new_count = lines.iter().filter(|l| matches!(l.kind, LineType::Ctx | LineType::Add)).count() as i64;
    let old_start = if old_count > 0 { old_no } else { old_no - 1 };
    let new_start = if new_count > 0 { new_no } else { new_no - 1 };
    DiffHunk {
        header: format!("@@ -{old_start},{old_count} +{new_start},{new_count} @@"),
        old_start,
        old_count,
        new_start,
        new_count,
        section: section.to_string(),
        lines,
    }
}

pub fn hide_import_changes(file: &DiffFile) -> (DiffFile, usize) {
    let Some(syn) = import_syntax(&file.path) else {
        return (file.clone(), 0);
    };
    if file.is_new || file.is_deleted {
        return (file.clone(), 0);
    }
    let drop: Vec<Block> = change_blocks(file).into_iter().filter(|b| file.hunks.get(b.hunk).is_some_and(|h| import_only(b, &h.lines, syn))).collect();
    if drop.is_empty() {
        return (file.clone(), 0);
    }
    let mut hunks = Vec::new();
    for (hi, h) in file.hunks.iter().enumerate() {
        let cuts: Vec<&Block> = drop.iter().filter(|b| b.hunk == hi).collect();
        if cuts.is_empty() {
            hunks.push(h.clone());
            continue;
        }
        let mut old_no = if h.old_count == 0 { h.old_start + 1 } else { h.old_start };
        let mut new_no = if h.new_count == 0 { h.new_start + 1 } else { h.new_start };
        let mut part: Vec<DiffLine> = Vec::new();
        let (mut part_old, mut part_new) = (old_no, new_no);
        let flush = |part: &mut Vec<DiffLine>, po: i64, pn: i64, hunks: &mut Vec<DiffHunk>| {
            if part.iter().any(|l| l.kind != LineType::Note) {
                hunks.push(hunk_of(std::mem::take(part), po, pn, &h.section));
            }
            part.clear();
        };
        for (i, l) in h.lines.iter().enumerate() {
            let cut = cuts.iter().find(|b| i >= b.from && i < b.to);
            if cut.is_some_and(|b| i == b.from) {
                flush(&mut part, part_old, part_new, &mut hunks);
            }
            if cut.is_none() {
                if part.is_empty() {
                    part_old = old_no;
                    part_new = new_no;
                }
                part.push(l.clone());
            }
            if matches!(l.kind, LineType::Ctx | LineType::Del) {
                old_no += 1;
            }
            if matches!(l.kind, LineType::Ctx | LineType::Add) {
                new_no += 1;
            }
        }
        flush(&mut part, part_old, part_new, &mut hunks);
    }
    let added = hunks.iter().map(|h| h.lines.iter().filter(|l| l.kind == LineType::Add).count() as i64).sum();
    let removed = hunks.iter().map(|h| h.lines.iter().filter(|l| l.kind == LineType::Del).count() as i64).sum();
    let hidden = drop.len();
    (DiffFile { hunks, added, removed, ..file.clone() }, hidden)
}
