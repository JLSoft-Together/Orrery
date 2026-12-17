use std::ops::Range;

use super::hint::menu_hint;
use super::parse::{flat, parse_term_menu, NUMBERED};
use super::screen::Screen;
use super::text::blank;

const RULE_MIN: usize = 10;
const CLAUDE_TAIL: usize = 8;
const CODEX_TAIL: usize = 2;
const LIST_SPAN: usize = 6;
const PLACEHOLDER_ROW: &str = "❯";

#[derive(Clone, PartialEq, Eq)]
pub struct Composer {
    pub rows: Range<usize>,
    text: String,
}

impl Composer {
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
}

fn squeeze(s: impl Iterator<Item = char>) -> String {
    s.filter(|c| !c.is_whitespace() && *c != '\u{feff}')
        .collect()
}

fn rule_width(line: &str) -> Option<usize> {
    let line = line.trim();
    let n = line.chars().count();
    (n >= RULE_MIN && line.chars().all(|c| c == '─')).then_some(n)
}

fn marked(line: &str, marks: &[char]) -> bool {
    let mut chars = line.chars();
    chars.next().is_some_and(|c| marks.contains(&c)) && chars.next().is_none_or(char::is_whitespace)
}

fn tail_rows(lines: &[String], from: usize) -> usize {
    lines[from..].iter().filter(|l| !blank(l)).count()
}

fn content(screen: &Screen, rows: &Range<usize>) -> String {
    rows.clone()
        .map(|i| {
            let skip = usize::from(i == rows.start);
            let row = screen.solid.get(i).map(String::as_str).unwrap_or_default();
            squeeze(row.chars().skip(skip))
        })
        .collect()
}

fn ruled(screen: &Screen) -> Option<Composer> {
    let mut rules = (0..screen.lines.len())
        .rev()
        .filter_map(|i| rule_width(&screen.lines[i]).map(|w| (i, w)));
    let (low, low_width) = rules.next()?;
    let (top, top_width) = rules.next()?;
    let rows = top + 1..low;
    let fits = low_width == top_width
        && !rows.is_empty()
        && marked(&screen.lines[rows.start], &['❯'])
        && tail_rows(&screen.lines, low + 1) <= CLAUDE_TAIL;
    fits.then(|| Composer {
        text: content(screen, &rows),
        rows,
    })
}

fn framed(line: &str, left: char, right: char) -> Option<(usize, usize)> {
    let chars: Vec<char> = line.chars().collect();
    let first = chars.iter().position(|c| !c.is_whitespace())?;
    let last = chars.iter().rposition(|c| !c.is_whitespace())?;
    (last > first && chars[first] == left && chars[last] == right).then_some((first, last))
}

fn boxed(screen: &Screen) -> Option<Composer> {
    let lines = &screen.lines;
    let low = (0..lines.len())
        .rev()
        .find(|i| framed(&lines[*i], '╰', '╯').is_some())?;
    let mut top = low;
    while top > 0 && framed(&lines[top - 1], '│', '│').is_some() {
        top -= 1;
    }
    let rows = top..low;
    if rows.is_empty() || top == 0 || tail_rows(lines, low + 1) > CLAUDE_TAIL {
        return None;
    }
    framed(&lines[top - 1], '╭', '╮')?;
    let mut text = String::new();
    for i in rows.clone() {
        let (left, right) = framed(&lines[i], '│', '│')?;
        let mut from = left + 1;
        if i == top {
            let inner: Vec<char> = lines[i].chars().take(right).skip(from).collect();
            let at = inner.iter().position(|c| !c.is_whitespace())?;
            let rest: String = inner[at..].iter().collect();
            if !marked(&rest, &['>', '❯']) {
                return None;
            }
            from += at + 1;
        }
        let row = screen.solid.get(i).map(String::as_str).unwrap_or_default();
        text.push_str(&squeeze(row.chars().take(right).skip(from)));
    }
    Some(Composer { rows, text })
}

fn codex(screen: &Screen) -> Option<Composer> {
    let lines = &screen.lines;
    let start = (0..lines.len())
        .rev()
        .find(|i| marked(&lines[*i], &['›']))?;
    let end = (start..lines.len())
        .find(|i| blank(&lines[*i]))
        .unwrap_or(lines.len());
    let rows = start..end;
    let here = usize::try_from(screen.cursor.y).is_ok_and(|y| rows.contains(&y));
    if !here || tail_rows(lines, end) > CODEX_TAIL {
        return None;
    }
    if NUMBERED.is_match(&lines[start]) {
        let from = start.saturating_sub(LIST_SPAN);
        let to = (start + LIST_SPAN + 1).min(lines.len());
        if (from..to).any(|i| i != start && NUMBERED.is_match(&lines[i])) {
            return None;
        }
    }
    Some(Composer {
        text: content(screen, &rows),
        rows,
    })
}

pub fn find_composer(screen: &Screen) -> Option<Composer> {
    let found = ruled(screen)
        .or_else(|| boxed(screen))
        .or_else(|| codex(screen))?;
    let numbered = screen.lines[found.rows.clone()]
        .iter()
        .filter(|l| NUMBERED.is_match(&flat(l)))
        .count();
    (numbered < 2).then_some(found)
}

pub fn without_composer(screen: &Screen, composer: &Composer) -> Option<Vec<String>> {
    let mut lines = screen.lines.clone();
    for row in &mut lines[composer.rows.clone()] {
        *row = PLACEHOLDER_ROW.to_owned();
    }
    (!menu_hint(&lines)).then_some(lines)
}

pub fn holds_only(screen: &Screen, typed: &str) -> bool {
    let want = squeeze(typed.chars());
    let Some(composer) = find_composer(screen).filter(|c| !want.is_empty() && c.text == want)
    else {
        return false;
    };
    without_composer(screen, &composer)
        .is_some_and(|rest| parse_term_menu(&rest, Some(screen.cursor)).is_none())
}
