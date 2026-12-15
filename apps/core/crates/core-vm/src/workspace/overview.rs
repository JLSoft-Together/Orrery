use serde::{Deserialize, Serialize};

use crate::js::{cut_utf16, js_space, js_trim};
use crate::text::fold;

pub const OVERVIEW_VISIBLE: usize = 12;
pub const OVERVIEW_LINES: usize = 3;
pub const OVERVIEW_LINE_MAX: usize = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OverviewState {
    Failed,
    Asked,
    Working,
    Done,
    Idle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GridDir {
    Left,
    Right,
    Up,
    Down,
}

pub fn state_rank(s: OverviewState) -> u8 {
    match s {
        OverviewState::Failed | OverviewState::Asked => 0,
        OverviewState::Working => 1,
        OverviewState::Done => 2,
        OverviewState::Idle => 3,
    }
}

pub fn overview_state(rail: &str) -> OverviewState {
    match rail {
        "failed" => OverviewState::Failed,
        "asked" => OverviewState::Asked,
        "working" | "subagents" | "starting" => OverviewState::Working,
        "done" => OverviewState::Done,
        _ => OverviewState::Idle,
    }
}

pub fn sort_cards<T: Clone>(cards: &[T], state: impl Fn(&T) -> OverviewState) -> Vec<T> {
    let mut out: Vec<(usize, &T)> = cards.iter().enumerate().collect();
    out.sort_by_key(|(i, c)| (state_rank(state(c)), *i));
    out.into_iter().map(|(_, c)| c.clone()).collect()
}

pub fn tail_lines(text: &str, n: usize) -> Vec<String> {
    let rows: Vec<String> = text
        .split('\n')
        .map(|r| r.strip_suffix('\r').unwrap_or(r).trim_end_matches(js_space))
        .filter(|r| !js_trim(r).is_empty())
        .map(String::from)
        .collect();
    let skip = if n == 0 { 0 } else { rows.len().saturating_sub(n) };
    rows[skip..].iter().map(|r| cut_utf16(r, OVERVIEW_LINE_MAX).to_string()).collect()
}

#[derive(Debug, Clone, Deserialize)]
pub struct CardText {
    pub project: String,
    pub title: String,
    pub kind: String,
}

pub fn match_cards(cards: &[CardText], query: &str) -> Vec<bool> {
    let q = fold(query);
    let terms: Vec<&str> = q.split(js_space).filter(|t| !t.is_empty()).collect();
    if terms.is_empty() {
        return cards.iter().map(|_| true).collect();
    }
    cards
        .iter()
        .map(|c| {
            let hay = fold(&format!("{} {} {}", c.project, c.title, c.kind));
            terms.iter().all(|t| hay.contains(t))
        })
        .collect()
}

pub fn step_match(matches: &[bool], from: i64, step: i64) -> i64 {
    let n = matches.len() as i64;
    for i in 1..=n {
        let at = (from + step * i).rem_euclid(n);
        if matches[at as usize] {
            return at;
        }
    }
    from
}

pub fn settle(matches: &[bool], index: i64) -> i64 {
    if index >= 0 && matches.get(index as usize).copied().unwrap_or(false) {
        return index;
    }
    matches.iter().position(|m| *m).map_or(index, |p| p as i64)
}

pub fn move_grid(matches: &[bool], from: i64, dir: GridDir, cols: i64) -> i64 {
    match dir {
        GridDir::Left => step_match(matches, from, -1),
        GridDir::Right => step_match(matches, from, 1),
        GridDir::Up | GridDir::Down => {
            let step = (if dir == GridDir::Down { 1 } else { -1 }) * cols.max(1);
            let mut at = from + step;
            while at >= 0 && (at as usize) < matches.len() {
                if matches[at as usize] {
                    return at;
                }
                at += step;
            }
            from
        }
    }
}

pub fn start_index(keys: &[String], current: Option<&str>, previous: Option<&str>, step: i64) -> i64 {
    let n = keys.len() as i64;
    if n == 0 {
        return 0;
    }
    let find = |k: Option<&str>| k.filter(|k| !k.is_empty()).and_then(|k| keys.iter().position(|x| x == k)).map_or(-1, |p| p as i64);
    let prev = find(previous);
    if prev >= 0 {
        return prev;
    }
    let cur = find(current);
    if cur < 0 {
        return if step > 0 { 0 } else { n - 1 };
    }
    (cur + step).rem_euclid(n)
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TypedKey {
    pub key: String,
    pub alt_key: bool,
    pub meta_key: bool,
}

pub fn typed_char(e: &TypedKey) -> Option<String> {
    (!e.alt_key && !e.meta_key && e.key.encode_utf16().count() == 1).then(|| e.key.clone())
}

pub fn next_query(query: &str, e: &TypedKey) -> Option<String> {
    if e.key == "Backspace" {
        let mut q = query.to_string();
        q.pop();
        return Some(q);
    }
    let ch = typed_char(e)?;
    if ch == " " {
        return (!query.is_empty() && !query.ends_with(' ')).then(|| format!("{query} "));
    }
    Some(format!("{query}{ch}"))
}
