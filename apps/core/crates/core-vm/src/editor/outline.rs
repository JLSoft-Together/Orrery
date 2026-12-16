use serde::Serialize;

use crate::js::js_trim;
use crate::js_re::Re;

const MAX_LINES: usize = 5000;
const MAX_ITEMS: usize = 2000;
const KEYWORDS: [&str; 18] = ["if", "for", "while", "switch", "catch", "return", "function", "else", "do", "try", "new", "throw", "await", "typeof", "super", "this", "when", "synchronized"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SymbolKind {
    Class,
    Function,
    Method,
    Type,
    Heading,
    Key,
    Selector,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OutlineItem {
    pub name: String,
    pub kind: SymbolKind,
    pub line: usize,
    pub depth: usize,
}

#[derive(Clone, Copy)]
enum Kind {
    Fixed(SymbolKind),
    PythonDef,
}

struct Rule {
    re: Re,
    kind: Kind,
    name: Option<usize>,
}

fn rule(src: &str, kind: SymbolKind) -> Rule {
    Rule { re: Re::new(src, ""), kind: Kind::Fixed(kind), name: None }
}

fn js_rules() -> Vec<Rule> {
    vec![
        rule(r"^\s*(?:export\s+)?(?:default\s+)?(?:abstract\s+)?class\s+([A-Za-z_$][\w$]*)", SymbolKind::Class),
        rule(r"^\s*(?:export\s+)?(?:default\s+)?(?:async\s+)?function\s*\*?\s*([A-Za-z_$][\w$]*)", SymbolKind::Function),
        rule(r"^\s*(?:export\s+)?(?:const|let|var)\s+([A-Za-z_$][\w$]*)\s*(?::[^=]+)?=\s*(?:async\s+)?(?:\([^)]*\)|[A-Za-z_$][\w$]*)\s*(?::[^=]+)?=>", SymbolKind::Function),
        rule(r"^\s*(?:export\s+)?(?:declare\s+)?(?:interface|type|enum)\s+([A-Za-z_$][\w$]*)", SymbolKind::Type),
        rule(r"^\s+(?:(?:public|private|protected|static|async|readonly|override|get|set)\s+)*\*?([A-Za-z_$][\w$]*)\s*(?:<[^>]*>)?\s*\([^)]*\)\s*(?::[^{]+)?\{\s*$", SymbolKind::Method),
    ]
}

fn python_rules() -> Vec<Rule> {
    vec![rule(r"^\s*class\s+([A-Za-z_]\w*)", SymbolKind::Class), Rule { re: Re::new(r"^(\s*)(?:async\s+)?def\s+([A-Za-z_]\w*)", ""), kind: Kind::PythonDef, name: Some(2) }]
}

fn jvm_rules() -> Vec<Rule> {
    vec![
        rule(r"^\s*(?:@\w+\s+)*(?:(?:public|private|protected|internal|static|final|abstract|sealed|open|data|enum|inner|annotation|value|partial)\s+)*(?:class|interface|enum|object|struct|record|trait|mixin|extension)\s+([A-Za-z_]\w*)", SymbolKind::Class),
        rule(r"^\s*(?:(?:public|private|protected|internal|override|open|suspend|inline|operator|infix|tailrec|static|final|abstract)\s+)*fun\s+(?:<[^>]*>\s*)?(?:[\w.]+\.)?([A-Za-z_]\w*)\s*\(", SymbolKind::Function),
        rule(r"^\s*(?:(?:public|private|fileprivate|internal|open|override|static|class|mutating)\s+)*func\s+([A-Za-z_]\w*)", SymbolKind::Function),
        rule(r"^func\s+(?:\([^)]*\)\s*)?([A-Za-z_]\w*)", SymbolKind::Function),
        rule(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?(?:unsafe\s+)?fn\s+([A-Za-z_]\w*)", SymbolKind::Function),
        rule(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:impl(?:<[^>]*>)?\s+([\w:<>]+)|type\s+([A-Za-z_]\w*)\s+(?:struct|interface))", SymbolKind::Type),
        rule(
            r"^\s+(?:(?:public|private|protected|internal|static|final|abstract|synchronized|override|async|virtual|native|Future<[^>]*>)\s+)*[\w<>[\],.?]+\s+([A-Za-z_]\w*)\s*\([^;]*$",
            SymbolKind::Method,
        ),
    ]
}

fn css_rules() -> Vec<Rule> {
    vec![rule(r"^([^\s@}/][^{]*?)\s*\{", SymbolKind::Selector), rule(r"^(@(?:media|supports|keyframes|layer)[^{]*?)\s*\{", SymbolKind::Selector)]
}

fn yaml_rules() -> Vec<Rule> {
    vec![rule(r#"^([A-Za-z_"'][^:#]*?):(?:\s|$)"#, SymbolKind::Key)]
}

fn markdown_rules() -> Vec<Rule> {
    vec![Rule { re: Re::new(r"^(#{1,6})\s+(.+?)\s*#*\s*$", ""), kind: Kind::Fixed(SymbolKind::Heading), name: Some(2) }]
}

fn rules_for(grammar: &str) -> Option<Vec<Rule>> {
    Some(match grammar {
        "javascript" | "jsx" | "typescript" | "tsx" | "vue" | "svelte" => js_rules(),
        "python" => python_rules(),
        "java" | "kotlin" | "dart" | "csharp" | "swift" | "go" | "rust" | "groovy" | "scala" => jvm_rules(),
        "css" | "scss" | "less" => css_rules(),
        "yaml" => yaml_rules(),
        "markdown" => markdown_rules(),
        _ => return None,
    })
}

fn split_lines(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() && out.len() < MAX_LINES {
        match bytes[i] {
            b'\n' => {
                out.push(&text[start..i]);
                i += 1;
                start = i;
            }
            b'\r' => {
                out.push(&text[start..i]);
                i += if bytes.get(i + 1) == Some(&b'\n') { 2 } else { 1 };
                start = i;
            }
            _ => i += 1,
        }
    }
    if out.len() < MAX_LINES {
        out.push(&text[start..]);
    }
    out
}

fn indent_of(line: &str) -> usize {
    line.chars().take_while(|c| matches!(c, '\t' | ' ')).map(|c| if c == '\t' { 4 } else { 1 }).sum()
}

fn trim_quotes(name: &str) -> String {
    let n = name.strip_prefix(['"', '\'']).unwrap_or(name);
    n.strip_suffix(['"', '\'']).unwrap_or(n).to_string()
}

fn is_comment_line(line: &str) -> bool {
    let t = line.trim_start_matches(crate::js::js_space);
    t.starts_with("//") || t.starts_with('*')
}

fn opens_block_comment(line: &str) -> bool {
    line.trim_start_matches(crate::js::js_space).starts_with("/*") && !line.contains("*/")
}

pub fn outline(text: &str, grammar: Option<&str>) -> Option<Vec<OutlineItem>> {
    if matches!(grammar, Some("json" | "jsonc")) {
        return Some(json_keys(text));
    }
    let g = grammar?;
    let rules = rules_for(g)?;
    let lines = split_lines(text);
    let mut out: Vec<OutlineItem> = Vec::new();
    let mut indents: Vec<usize> = Vec::new();
    let mut in_comment = false;
    let c_like = !matches!(g, "markdown" | "yaml" | "python");
    for (i, line) in lines.iter().enumerate() {
        if out.len() >= MAX_ITEMS {
            break;
        }
        if c_like {
            if in_comment {
                if line.contains("*/") {
                    in_comment = false;
                }
                continue;
            }
            if opens_block_comment(line) {
                in_comment = true;
                continue;
            }
            if is_comment_line(line) {
                continue;
            }
        }
        for r in &rules {
            let Some(m) = r.re.exec(line) else { continue };
            let raw = match r.name {
                Some(n) => m.get(n).cloned().flatten(),
                None => m.get(1).cloned().flatten().or_else(|| m.get(2).cloned().flatten()),
            };
            let name = raw.map(|n| trim_quotes(js_trim(&n))).unwrap_or_default();
            if name.is_empty() || KEYWORDS.contains(&name.as_str()) {
                break;
            }
            let kind = match r.kind {
                Kind::Fixed(k) => k,
                Kind::PythonDef => {
                    if m.get(1).and_then(|x| x.as_deref()).is_some_and(|s| !s.is_empty()) {
                        SymbolKind::Method
                    } else {
                        SymbolKind::Function
                    }
                }
            };
            let depth = if g == "markdown" {
                m[1].as_deref().map_or(0, |h| h.chars().count()) - 1
            } else {
                let ind = indent_of(line);
                while indents.last().is_some_and(|l| *l >= ind) {
                    indents.pop();
                }
                let d = indents.len();
                indents.push(ind);
                d
            };
            out.push(OutlineItem { name, kind, line: i + 1, depth });
            break;
        }
    }
    Some(out)
}

fn json_keys(text: &str) -> Vec<OutlineItem> {
    let re = Re::new(r#"^(\s*)"((?:[^"\\]|\\.)+)"\s*:"#, "");
    let keyed: Vec<(usize, usize, String)> = split_lines(text)
        .iter()
        .enumerate()
        .filter_map(|(i, l)| re.exec(l).map(|m| (i, m[1].as_deref().map_or(0, |s| s.encode_utf16().count()), m[2].clone().unwrap_or_default())))
        .collect();
    let Some(top) = keyed.iter().map(|k| k.1).min() else {
        return Vec::new();
    };
    keyed.into_iter().filter(|k| k.1 == top).take(MAX_ITEMS).map(|(i, _, name)| OutlineItem { name, kind: SymbolKind::Key, line: i + 1, depth: 0 }).collect()
}

pub fn declaration_query(word: &str) -> String {
    let mut w = String::new();
    for c in word.chars() {
        if ".*+?^${}()|[]\\".contains(c) {
            w.push('\\');
        }
        w.push(c);
    }
    format!("\\b(?:function|class|def|fun|func|fn|const|let|var|val|interface|type|enum|struct)\\s+{w}\\b")
}
