use regex::Regex;
use std::sync::LazyLock;

use super::parse::{flat, NUMBERED, STRONG_FOOTER, TAB_NAV};
use super::text::{re, TAB_BAR};

static ESC_FOOTER: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)(?-u:\b)Esc to (?:cancel|exit)(?-u:\b)"));
static MARKED_NUMBER: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*[❯›]\s*[0-9]{1,2}\.\s"));
static YES_NO_ASK: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)[\[(]y(?:es)?/no?[\])]"));

const HINT_SPAN: usize = 6;

pub fn menu_hint(input: &[String]) -> bool {
    let lines: Vec<String> = input.iter().map(|l| flat(l)).collect();
    let named = |l: &String| {
        STRONG_FOOTER.is_match(l)
            || ESC_FOOTER.is_match(l)
            || TAB_NAV.is_match(l)
            || TAB_BAR.is_match(l)
            || YES_NO_ASK.is_match(l)
    };
    if lines.iter().any(named) {
        return true;
    }
    lines.iter().enumerate().any(|(at, line)| {
        MARKED_NUMBER.is_match(line) && {
            let from = at.saturating_sub(HINT_SPAN);
            let to = (at + HINT_SPAN).min(lines.len() - 1);
            (from..=to).any(|i| i != at && NUMBERED.is_match(&lines[i]))
        }
    })
}
