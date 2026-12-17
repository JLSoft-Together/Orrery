use serde::{Deserialize, Serialize};

use crate::js_re::Re;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConflictBlock {
    pub line: usize,
    pub ours_label: String,
    pub theirs_label: String,
    pub ours: Vec<String>,
    pub base: Option<Vec<String>>,
    pub theirs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Segment {
    Text { lines: Vec<String> },
    Conflict { block: ConflictBlock },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pick {
    Ours,
    Theirs,
    Both,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conflicts {
    pub segments: Vec<Segment>,
    pub count: usize,
    pub eol: String,
}

struct Marks {
    open: Re,
    base: Re,
    mid: Re,
    close: Re,
}

fn marks() -> &'static Marks {
    static M: std::sync::OnceLock<Marks> = std::sync::OnceLock::new();
    M.get_or_init(|| Marks { open: Re::new(r"^<{7}(?: (.*))?$", ""), base: Re::new(r"^\|{7}(?: .*)?$", ""), mid: Re::new(r"^={7}$", ""), close: Re::new(r"^>{7}(?: (.*))?$", "") })
}

fn split_lines(text: &str) -> Vec<String> {
    let parts: Vec<&str> = text.split('\n').collect();
    let last = parts.len() - 1;
    parts.iter().enumerate().map(|(i, l)| if i < last { l.strip_suffix('\r').unwrap_or(l) } else { l }.to_string()).collect()
}

fn find_block_end(lines: &[String], start: usize, m: &Marks) -> Option<usize> {
    let mut mid = false;
    for (j, l) in lines.iter().enumerate().skip(start + 1) {
        if m.open.is_match(l) {
            return None;
        }
        if m.mid.is_match(l) {
            if mid {
                return None;
            }
            mid = true;
        } else if m.close.is_match(l) {
            return mid.then_some(j);
        }
    }
    None
}

pub fn parse_conflicts(text: &str) -> Conflicts {
    let m = marks();
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let lines = split_lines(text);
    let mut segments = Vec::new();
    let mut plain: Vec<String> = Vec::new();
    let mut count = 0;
    let mut i = 0;
    while i < lines.len() {
        let open = m.open.exec(&lines[i]);
        let end = if open.is_some() { find_block_end(&lines, i, m) } else { None };
        let (Some(open), Some(end)) = (open, end) else {
            plain.push(lines[i].clone());
            i += 1;
            continue;
        };
        if !plain.is_empty() {
            segments.push(Segment::Text { lines: std::mem::take(&mut plain) });
        }
        let mut block = ConflictBlock { line: i + 1, ours_label: open.get(1).cloned().flatten().unwrap_or_default(), theirs_label: String::new(), ours: Vec::new(), base: None, theirs: Vec::new() };
        let mut part = 0u8;
        for l in &lines[i + 1..end] {
            if part == 0 && m.base.is_match(l) {
                part = 1;
                block.base = Some(Vec::new());
            } else if part != 2 && m.mid.is_match(l) {
                part = 2;
            } else if part == 1 {
                if let Some(b) = block.base.as_mut() {
                    b.push(l.clone());
                }
            } else if part == 0 {
                block.ours.push(l.clone());
            } else {
                block.theirs.push(l.clone());
            }
        }
        block.theirs_label = m.close.exec(&lines[end]).and_then(|c| c.get(1).cloned().flatten()).unwrap_or_default();
        segments.push(Segment::Conflict { block });
        count += 1;
        i = end + 1;
    }
    if !plain.is_empty() {
        segments.push(Segment::Text { lines: plain });
    }
    Conflicts { segments, count, eol: eol.to_string() }
}

fn marker_lines(b: &ConflictBlock) -> Vec<String> {
    let mut out = Vec::new();
    out.push(if b.ours_label.is_empty() { "<<<<<<<".to_string() } else { format!("<<<<<<< {}", b.ours_label) });
    out.extend(b.ours.iter().cloned());
    if let Some(base) = &b.base {
        out.push("|||||||".into());
        out.extend(base.iter().cloned());
    }
    out.push("=======".into());
    out.extend(b.theirs.iter().cloned());
    out.push(if b.theirs_label.is_empty() { ">>>>>>>".to_string() } else { format!(">>>>>>> {}", b.theirs_label) });
    out
}

pub fn resolve_conflict(text: &str, index: usize, pick: Pick) -> String {
    let parsed = parse_conflicts(text);
    let mut n = 0;
    let mut out: Vec<String> = Vec::new();
    for s in &parsed.segments {
        match s {
            Segment::Text { lines } => out.extend(lines.iter().cloned()),
            Segment::Conflict { block } => {
                if n == index {
                    match pick {
                        Pick::Ours => out.extend(block.ours.iter().cloned()),
                        Pick::Theirs => out.extend(block.theirs.iter().cloned()),
                        Pick::Both => {
                            out.extend(block.ours.iter().cloned());
                            out.extend(block.theirs.iter().cloned());
                        }
                    }
                } else {
                    out.extend(marker_lines(block));
                }
                n += 1;
            }
        }
    }
    out.join(&parsed.eol)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_with_two_separators_is_left_alone() {
        let odd = "<<<<<<< HEAD\nTitle\n=======\nmine\n=======\ntheirs\n>>>>>>> side\n";
        let good = "<<<<<<< HEAD\na\n=======\nb\n>>>>>>> side\n";
        assert_eq!(parse_conflicts(odd).count, 0);
        for pick in [Pick::Ours, Pick::Theirs, Pick::Both] {
            assert_eq!(resolve_conflict(odd, 0, pick), odd);
        }
        let both = format!("{odd}mid\n{good}");
        assert_eq!(parse_conflicts(&both).count, 1);
        assert_eq!(resolve_conflict(&both, 0, Pick::Theirs), format!("{odd}mid\nb\n"));
    }
}
