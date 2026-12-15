use std::cmp::Ordering;

use super::model::{has_text, range_label, CommentSide, DiffComment, PROMPT_MAX};
use crate::collate::locale_compare;
use crate::js::js_trim;

pub struct PromptLabels<'a> {
    pub head: &'a str,
    pub removed: &'a str,
    pub more: &'a dyn Fn(usize) -> String,
}

fn indent(text: &str, pad: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut it = text.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '\r' if it.peek() == Some(&'\n') => {
                it.next();
                lines.push(std::mem::take(&mut cur));
            }
            '\n' => lines.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    lines.push(cur);
    lines.into_iter().map(|l| if l.is_empty() { l } else { format!("{pad}{l}") }).collect::<Vec<_>>().join("\n")
}

pub fn prompt_item(c: &DiffComment, n: usize, labels: &PromptLabels) -> String {
    let removed = if c.side == CommentSide::Old { format!(" {}", labels.removed) } else { String::new() };
    let head = format!("{n}. {}{removed}", range_label(&c.path, c.from, c.to));
    let code = if c.code.is_empty() { String::new() } else { format!("\n   ```\n{}\n   ```", indent(&c.code, "   ")) };
    format!("{head}{code}\n{}", indent(js_trim(&c.text), "   "))
}

fn side_rank(s: CommentSide) -> i32 {
    i32::from(s == CommentSide::Old)
}

pub fn sort_comments(list: &[DiffComment]) -> Vec<DiffComment> {
    let mut out = list.to_vec();
    out.sort_by(|a, b| {
        locale_compare(&a.path, &b.path)
            .then_with(|| side_rank(a.side).cmp(&side_rank(b.side)))
            .then_with(|| a.from.cmp(&b.from))
            .then_with(|| a.at.partial_cmp(&b.at).unwrap_or(Ordering::Equal))
    });
    out
}

pub fn build_prompt(list: &[DiffComment], labels: &PromptLabels) -> String {
    let filtered: Vec<DiffComment> = list.iter().filter(|c| has_text(c)).cloned().collect();
    let items = sort_comments(&filtered);
    if items.is_empty() {
        return String::new();
    }
    let mut out = labels.head.to_string();
    let mut out_len = out.encode_utf16().count();
    for (i, item) in items.iter().enumerate() {
        let part = format!("\n\n{}", prompt_item(item, i + 1, labels));
        let part_len = part.encode_utf16().count();
        if out_len + part_len > PROMPT_MAX {
            out.push_str(&format!("\n\n{}", (labels.more)(items.len() - i)));
            break;
        }
        out.push_str(&part);
        out_len += part_len;
    }
    out
}
