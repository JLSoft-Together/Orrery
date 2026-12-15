use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::collate::locale_compare;
use crate::js::js_trim;
use crate::js_re::Re;
use crate::remote::ser_num;

pub const PLAN_MAX_FILES: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlanState {
    Todo,
    Done,
    Partial,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanItem {
    pub line: usize,
    pub depth: usize,
    pub state: PlanState,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanFile {
    pub path: String,
    pub name: String,
    #[serde(serialize_with = "ser_num")]
    pub mtime_ms: f64,
    pub items: Vec<PlanItem>,
}

fn item_re() -> &'static Re {
    static R: OnceLock<Re> = OnceLock::new();
    R.get_or_init(|| Re::new(r"^([ \t]*)(?:[-*+]|\d+[.)])[ \t]+\[([ xX~])\][ \t]+(.*)$", ""))
}

fn fence_re() -> &'static Re {
    static R: OnceLock<Re> = OnceLock::new();
    R.get_or_init(|| Re::new(r"^[ \t]*(```|~~~)", ""))
}

fn plan_file_re() -> &'static Re {
    static R: OnceLock<Re> = OnceLock::new();
    R.get_or_init(|| Re::new(r"^(?:PLAN|PROGRESS|SPEC|TODO)-.*\.md$", "i"))
}

pub fn is_plan_file(name: &str) -> bool {
    plan_file_re().is_match(name)
}

fn state_of(mark: &str) -> PlanState {
    match mark {
        " " => PlanState::Todo,
        "~" => PlanState::Partial,
        _ => PlanState::Done,
    }
}

fn columns(indent: &str) -> usize {
    indent.chars().fold(0, |n, c| if c == '\t' { n + 4 - (n % 4) } else { n + 1 })
}

fn split_keep(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let b = text.as_bytes();
    let mut start = 0;
    let mut i = 0;
    while i < b.len() {
        let sep = match b[i] {
            b'\r' if b.get(i + 1) == Some(&b'\n') => 2,
            b'\r' | b'\n' => 1,
            _ => 0,
        };
        if sep == 0 {
            i += 1;
            continue;
        }
        out.push(&text[start..i]);
        out.push(&text[i..i + sep]);
        i += sep;
        start = i;
    }
    out.push(&text[start..]);
    out
}

pub fn split_lines(text: &str) -> Vec<String> {
    split_keep(text).into_iter().step_by(2).map(String::from).collect()
}

pub fn parse_plan_items(text: &str) -> Vec<PlanItem> {
    let mut items = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut fence: Option<String> = None;
    for (i, raw) in split_lines(text).iter().enumerate() {
        if let Some(f) = fence_re().exec(raw) {
            let mark = f.get(1).cloned().flatten().unwrap_or_default();
            match &fence {
                None => fence = Some(mark),
                Some(open) if *open == mark => fence = None,
                Some(_) => {}
            }
            continue;
        }
        if fence.is_some() {
            continue;
        }
        let Some(m) = item_re().exec(raw) else { continue };
        let get = |k: usize| m.get(k).cloned().flatten().unwrap_or_default();
        let col = columns(&get(1));
        while stack.last().is_some_and(|top| *top >= col) {
            stack.pop();
        }
        items.push(PlanItem { line: i + 1, depth: stack.len(), state: state_of(&get(2)), text: js_trim(&get(3)).to_string() });
        stack.push(col);
    }
    items
}

pub fn next_state(state: PlanState) -> PlanState {
    if state == PlanState::Done {
        PlanState::Todo
    } else {
        PlanState::Done
    }
}

pub fn toggle_item(text: &str, line: usize, item_text: &str, state: PlanState) -> Option<String> {
    let mut parts: Vec<String> = split_keep(text).into_iter().map(String::from).collect();
    let at = line.checked_sub(1)? * 2;
    let raw = parts.get(at)?.clone();
    let m = item_re().exec(&raw)?;
    let get = |k: usize| m.get(k).cloned().flatten().unwrap_or_default();
    if js_trim(&get(3)) != item_text || state_of(&get(2)) != state {
        return None;
    }
    let mark = if next_state(state) == PlanState::Done { 'x' } else { ' ' };
    let indent = get(1).len();
    let open = raw[indent..].find('[')? + indent;
    parts[at] = format!("{}{mark}{}", &raw[..open + 1], &raw[open + 2..]);
    Some(parts.concat())
}

pub fn pending_items(items: &[PlanItem]) -> Vec<PlanItem> {
    items.iter().filter(|x| x.state != PlanState::Done).cloned().collect()
}

pub fn plan_counts(items: &[PlanItem]) -> (usize, usize) {
    (items.iter().filter(|x| x.state == PlanState::Done).count(), items.len())
}

pub fn sort_plan_files(files: &[PlanFile]) -> Vec<PlanFile> {
    let mut out = files.to_vec();
    out.sort_by(|a, b| b.mtime_ms.partial_cmp(&a.mtime_ms).unwrap_or(std::cmp::Ordering::Equal).then_with(|| locale_compare(&a.name, &b.name)));
    out
}
