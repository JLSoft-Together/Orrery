use regex::Regex;
use std::sync::LazyLock;

use super::text::{
    blank, first_non_ws, index_of, js_trim, js_trim_end, re, unframe, BORDER, TAB_BAR,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TermMenuKind {
    Ask,
    AskMulti,
    Permission,
    Plan,
    Picker,
    CodexApproval,
}

impl TermMenuKind {
    pub fn as_str(self) -> &'static str {
        match self {
            TermMenuKind::Ask => "ask",
            TermMenuKind::AskMulti => "ask-multi",
            TermMenuKind::Permission => "permission",
            TermMenuKind::Plan => "plan",
            TermMenuKind::Picker => "picker",
            TermMenuKind::CodexApproval => "codex-approval",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermMenuItem {
    pub index: u32,
    pub label: String,
    pub row: usize,
    pub selected: bool,
    pub checked: Option<bool>,
    pub is_other: bool,
    pub is_submit: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermMenu {
    pub kind: TermMenuKind,
    pub agent: &'static str,
    pub items: Vec<TermMenuItem>,
    pub highlighted: Option<u32>,
    pub numbered: bool,
    pub confident: bool,
    pub first_row: usize,
    pub last_row: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TermCursor {
    pub x: i64,
    pub y: i64,
}

pub(super) static STRONG_FOOTER: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)(?-u:\b)(?:Enter to (?:select|confirm|set)|enter (?:select|confirm)|Press enter to (?:confirm|select))(?-u:\b)",
    )
});
static WEAK_FOOTER: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)(?-u:\b)(?:Esc to (?:cancel|exit)|esc (?:back|exit|cancel)|ctrl[-+]?[a-z] to |Tab to amend|shift\+tab to)",
    )
});
pub(super) static NUMBERED: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(\s*)([❯›↑↓])?\s*([0-9]{1,2})\.\s+(\[[ ✔✓xX]\]\s+)?(\S.*?)\s*$"));
static MARKED: LazyLock<Regex> = LazyLock::new(|| re(r"^(\s*)([❯›])\s+(\S.*?)\s*$"));
static PLAIN: LazyLock<Regex> = LazyLock::new(|| re(r"^(\s*)(\S.*?)\s*$"));
static SUBMIT: LazyLock<Regex> = LazyLock::new(|| re(r"^(\s*)([❯›])?\s*Submit\s*$"));
static OTHER: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^(?:Type something|Other)(?-u:\b)"));
static QUESTION: LazyLock<Regex> = LazyLock::new(|| re(r"\?\s*$"));
static PLAN: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)Ready to code|Would you like to proceed|auto-accept edits|keep planning")
});
static PLAN_LABEL: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)auto-accept edits|keep planning"));
pub(super) static TAB_NAV: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)Tab/Arrow keys to navigate"));
static CHECK_MARK: LazyLock<Regex> = LazyLock::new(|| re(r"[✔✓xX]"));
static SHORT_SPLIT: LazyLock<Regex> = LazyLock::new(|| re(r"\s{2,}"));
static TRAIL_TICK: LazyLock<Regex> = LazyLock::new(|| re(r"\s*✔$"));
static YES: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^Yes(?-u:\b)"));
static NO: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^No(?-u:\b)"));
static CODEX: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)Codex"));

const TITLE_SPAN: usize = 14;

struct Raw {
    row: usize,
    number: Option<u32>,
    label: String,
    selected: bool,
    checked: Option<bool>,
    col: usize,
}

pub(super) fn flat(line: &str) -> String {
    js_trim_end(&unframe(line)).to_string()
}

fn is_description(line: &str, col: usize) -> bool {
    !blank(line) && first_non_ws(line).is_some_and(|c| c > col)
}

fn is_footer(line: &str) -> bool {
    STRONG_FOOTER.is_match(line) || WEAK_FOOTER.is_match(line)
}

fn short_label(text: &str) -> String {
    let head = SHORT_SPLIT.split(text).next().unwrap_or(text);
    js_trim(&TRAIL_TICK.replace(head, "")).to_string()
}

fn numbered_run(lines: &[String], from: usize, slack: usize) -> Option<(Vec<Raw>, Option<usize>)> {
    let mut items: Vec<Raw> = Vec::new();
    let mut submit: Option<usize> = None;
    let mut col: Option<usize> = None;
    let mut skipped = 0usize;
    for i in (0..=from).rev() {
        let line = &lines[i];
        if let Some(m) = NUMBERED.captures(line) {
            let digits = &m[3];
            let num_col = index_of(line, &format!("{digits}.")).unwrap_or(0);
            if col.is_some_and(|c| c != num_col) {
                break;
            }
            col = Some(num_col);
            items.push(Raw {
                row: i,
                number: digits.parse().ok(),
                label: short_label(&m[5]),
                selected: matches!(m.get(2).map(|g| g.as_str()), Some("❯") | Some("›")),
                checked: m.get(4).map(|g| CHECK_MARK.is_match(g.as_str())),
                col: num_col,
            });
            continue;
        }
        if blank(line)
            || BORDER.is_match(line)
            || line
                .trim_start_matches(super::text::is_js_ws)
                .starts_with('…')
        {
            continue;
        }
        if submit.is_none() && SUBMIT.is_match(line) {
            submit = Some(i);
            continue;
        }
        if let Some(c) = col {
            if is_description(line, c) {
                continue;
            }
        } else if is_footer(line) || {
            let s = skipped;
            skipped += 1;
            s < slack
        } {
            continue;
        }
        break;
    }
    if items.is_empty() {
        return None;
    }
    items.reverse();
    Some((items, submit))
}

fn plain_run(lines: &[String], from: i64) -> Option<Vec<Raw>> {
    let mut last = from;
    while last >= 0 && (blank(&lines[last as usize]) || BORDER.is_match(&lines[last as usize])) {
        last -= 1;
    }
    if last < 0 {
        return None;
    }
    let last_line = &lines[last as usize];
    PLAIN.captures(last_line)?;
    let marked = MARKED.captures(last_line);
    let base = match &marked {
        Some(m) => index_of(last_line, &m[3]),
        None => first_non_ws(last_line),
    };
    let mut items: Vec<Raw> = Vec::new();
    for i in (0..=last as usize).rev() {
        let line = &lines[i];
        if blank(line) {
            break;
        }
        let mk = MARKED.captures(line);
        let col = match &mk {
            Some(m) => index_of(line, &m[3]),
            None => first_non_ws(line),
        };
        if col != base {
            break;
        }
        let text = match &mk {
            Some(m) => m[3].to_string(),
            None => js_trim(line).to_string(),
        };
        items.push(Raw {
            row: i,
            number: None,
            label: short_label(&text),
            selected: mk.is_some(),
            checked: None,
            col: col.unwrap_or(0),
        });
    }
    if items.is_empty() {
        return None;
    }
    items.reverse();
    Some(items)
}

pub fn parse_term_menu(input: &[String], cursor: Option<TermCursor>) -> Option<TermMenu> {
    let lines: Vec<String> = input.iter().map(|l| flat(l)).collect();
    let mut bottom = lines.len() as i64 - 1;
    while bottom >= 0 && blank(&lines[bottom as usize]) {
        bottom -= 1;
    }
    if bottom < 0 {
        return None;
    }
    let bottom = bottom as usize;

    let footers: Vec<&String> = lines[bottom.saturating_sub(3)..=bottom]
        .iter()
        .filter(|l| is_footer(l))
        .collect();
    let strong = footers.iter().any(|l| STRONG_FOOTER.is_match(l));
    let weak = !footers.is_empty();

    let mut items: Vec<Raw> = Vec::new();
    let mut submit_row: Option<usize> = None;
    let run = numbered_run(&lines, bottom, if strong { 3 } else { 0 });
    match run {
        Some((found, submit)) if found.len() >= 2 => {
            items = found;
            submit_row = submit;
        }
        _ if strong => {
            let from = bottom as i64 - i64::from(is_footer(&lines[bottom]));
            items = plain_run(&lines, from).unwrap_or_default();
        }
        _ => {}
    }
    if items.len() < 2 {
        return None;
    }

    let first_row = items[0].row;
    let last_row_raw = items[items.len() - 1].row;
    let last_col = items[items.len() - 1].col;
    let numbered = items[0].number.is_some();
    let has_trailing = lines[last_row_raw + 1..=bottom].iter().any(|l| {
        !blank(l)
            && !BORDER.is_match(l)
            && !is_footer(l)
            && !is_description(l, last_col)
            && !(submit_row.is_some() && SUBMIT.is_match(l))
    });
    if has_trailing && !strong {
        return None;
    }

    let mut q = first_row as i64 - 1;
    while q >= 0 && (blank(&lines[q as usize]) || BORDER.is_match(&lines[q as usize])) {
        q -= 1;
    }
    let question = if q >= 0 {
        js_trim(&lines[q as usize])
    } else {
        ""
    };
    let above = lines[first_row.saturating_sub(TITLE_SPAN)..first_row].join("\n");

    if !strong
        && !weak
        && !(numbered && items.iter().any(|i| i.selected) && QUESTION.is_match(question))
    {
        return None;
    }
    if !numbered && !strong {
        return None;
    }

    let multi = items.iter().any(|i| i.checked.is_some());
    let mut out: Vec<TermMenuItem> = items
        .iter()
        .enumerate()
        .map(|(n, r)| TermMenuItem {
            index: r.number.unwrap_or(n as u32 + 1),
            label: r.label.clone(),
            row: r.row,
            selected: r.selected,
            checked: r.checked,
            is_other: OTHER.is_match(&r.label),
            is_submit: false,
        })
        .collect();
    if multi {
        if let Some(sr) = submit_row {
            let sel = SUBMIT
                .captures(&lines[sr])
                .is_some_and(|m| m.get(2).is_some());
            out.push(TermMenuItem {
                index: out.len() as u32 + 1,
                label: "Submit".into(),
                row: sr,
                selected: sel,
                checked: None,
                is_other: false,
                is_submit: true,
            });
        }
    }

    let mut highlighted = out.iter().position(|i| i.selected);
    let mut from_cursor = false;
    if highlighted.is_none() {
        if let Some(c) = cursor {
            highlighted = out.iter().position(|i| i.row as i64 == c.y);
            if let Some(h) = highlighted {
                out[h].selected = true;
                from_cursor = true;
            }
        }
    }

    let marker_row = items
        .iter()
        .find(|i| i.selected)
        .map(|i| i.row)
        .unwrap_or(first_row);
    let agent = match lines[marker_row].chars().find(|c| *c == '❯' || *c == '›') {
        Some('›') => "codex",
        Some('❯') => "claude",
        _ => "unknown",
    };
    let labels: Vec<&str> = items.iter().map(|i| i.label.as_str()).collect();
    let yes_no = YES.is_match(labels[0]) && NO.is_match(labels[labels.len() - 1]);

    let kind = if multi {
        TermMenuKind::AskMulti
    } else if TAB_BAR.is_match(&above) || footers.iter().any(|l| TAB_NAV.is_match(l)) {
        TermMenuKind::Ask
    } else if PLAN.is_match(&above) || labels.iter().any(|l| PLAN_LABEL.is_match(l)) {
        TermMenuKind::Plan
    } else if yes_no && (agent == "codex" || CODEX.is_match(labels[labels.len() - 1])) {
        TermMenuKind::CodexApproval
    } else if yes_no {
        TermMenuKind::Permission
    } else {
        TermMenuKind::Picker
    };

    let first_number = items[0].number;
    let sequential = !numbered
        || items
            .iter()
            .enumerate()
            .all(|(n, r)| r.number == first_number.map(|f| f + n as u32));
    let confident = highlighted.is_some() && !from_cursor && sequential && (strong || numbered);

    let highlighted = highlighted.map(|h| out[h].index);
    let last_row = out[out.len() - 1].row;
    Some(TermMenu {
        kind,
        agent,
        highlighted,
        items: out,
        numbered,
        confident,
        first_row,
        last_row,
    })
}
