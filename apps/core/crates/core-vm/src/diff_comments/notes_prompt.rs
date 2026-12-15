use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::model::{range_label, CommentSide, SNIPPET_COLS, SNIPPET_LINES};
use crate::collate::locale_compare;
use crate::js::js_trim;
use crate::prompts::insert::{refusal_of, InsertRefusal, InsertTarget};
use crate::text::mask_secrets;

pub const NOTES_MAX: usize = 100;
pub const NOTES_PROMPT_MAX: usize = 8000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiffNote {
    pub id: String,
    pub path: String,
    pub side: CommentSide,
    pub line: i64,
    #[serde(default)]
    pub hunk: Option<String>,
    #[serde(default)]
    pub code: String,
    pub text: String,
    pub at: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct NotesStore {
    pub by_checkpoint: BTreeMap<String, Vec<DiffNote>>,
}

impl NotesStore {
    pub fn notes(&self, checkpoint: &str) -> &[DiffNote] {
        self.by_checkpoint.get(checkpoint).map_or(&[], Vec::as_slice)
    }

    pub fn put(&mut self, checkpoint: &str, note: DiffNote) {
        let list = self.by_checkpoint.entry(checkpoint.to_string()).or_default();
        match list.iter_mut().find(|n| n.id == note.id) {
            Some(slot) => *slot = note,
            None => list.push(note),
        }
        if list.len() > NOTES_MAX {
            list.drain(..list.len() - NOTES_MAX);
        }
    }

    pub fn remove(&mut self, checkpoint: &str, id: &str) -> bool {
        let Some(list) = self.by_checkpoint.get_mut(checkpoint) else { return false };
        let before = list.len();
        list.retain(|n| n.id != id);
        let removed = list.len() != before;
        if list.is_empty() {
            self.by_checkpoint.remove(checkpoint);
        }
        removed
    }

    pub fn clear(&mut self, checkpoint: &str) {
        self.by_checkpoint.remove(checkpoint);
    }
}

pub struct NotesLabels<'a> {
    pub head: &'a str,
    pub removed: &'a str,
    pub more: &'a dyn Fn(usize) -> String,
    pub home: &'a str,
    pub platform: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NotesPrompt {
    pub text: String,
    pub omitted: usize,
}

fn units(s: &str) -> usize {
    s.encode_utf16().count()
}

fn clip_line(s: &str) -> String {
    if units(s) > SNIPPET_COLS { format!("{}…", crate::js::cut_utf16(s, SNIPPET_COLS)) } else { s.to_string() }
}

fn indent(text: &str, pad: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n").split('\n').map(|l| if l.is_empty() { String::new() } else { format!("{pad}{l}") }).collect::<Vec<_>>().join("\n")
}

fn side_rank(s: CommentSide) -> u8 {
    u8::from(s == CommentSide::Old)
}

fn sorted(list: &[DiffNote]) -> Vec<&DiffNote> {
    let mut out: Vec<&DiffNote> = list.iter().filter(|n| !js_trim(&n.text).is_empty()).collect();
    out.sort_by(|a, b| {
        locale_compare(&a.path, &b.path).then_with(|| side_rank(a.side).cmp(&side_rank(b.side))).then_with(|| a.line.cmp(&b.line)).then_with(|| a.at.partial_cmp(&b.at).unwrap_or(Ordering::Equal))
    });
    out
}

fn snippet(code: &str) -> String {
    code.split('\n').take(SNIPPET_LINES).map(|l| clip_line(l.strip_suffix('\r').unwrap_or(l))).collect::<Vec<_>>().join("\n")
}

fn item(n: usize, note: &DiffNote, labels: &NotesLabels<'_>) -> String {
    let removed = if note.side == CommentSide::Old { format!(" {}", labels.removed) } else { String::new() };
    let hunk = note.hunk.as_deref().filter(|h| !h.is_empty()).map(|h| format!(" {h}")).unwrap_or_default();
    let head = format!("{n}. {}{removed}{hunk}", range_label(&note.path, note.line, note.line));
    let code = if js_trim(&note.code).is_empty() { String::new() } else { format!("\n   ```\n{}\n   ```", indent(&snippet(&note.code), "   ")) };
    format!("{head}{code}\n{}", indent(js_trim(&note.text), "   "))
}

pub fn notes_prompt(list: &[DiffNote], labels: &NotesLabels<'_>) -> NotesPrompt {
    let items = sorted(list);
    if items.is_empty() {
        return NotesPrompt { text: String::new(), omitted: 0 };
    }
    let mask = |s: &str| mask_secrets(s, labels.home, labels.platform);
    let parts: Vec<String> = items.iter().enumerate().map(|(i, n)| format!("\n\n{}", mask(&item(i + 1, n, labels)))).collect();
    let head = mask(labels.head);
    let mut kept = parts.len();
    loop {
        let omitted = parts.len() - kept;
        let tail = if omitted > 0 { format!("\n\n{}", mask(&(labels.more)(omitted))) } else { String::new() };
        let total = units(&head) + parts[..kept].iter().map(|p| units(p)).sum::<usize>() + units(&tail);
        if total <= NOTES_PROMPT_MAX || kept == 0 {
            let mut text = head;
            parts[..kept].iter().for_each(|p| text.push_str(p));
            text.push_str(&tail);
            return NotesPrompt { text, omitted };
        }
        kept -= 1;
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotesPrefill {
    pub pane_key: String,
    pub text: String,
    pub submit: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum PrefillPlan {
    Fill(NotesPrefill),
    Refused { reason: InsertRefusal },
    Empty,
}

pub fn prefill_plan(pane_key: &str, target: Option<&InsertTarget>, prompt: &NotesPrompt) -> PrefillPlan {
    if prompt.text.is_empty() {
        return PrefillPlan::Empty;
    }
    match refusal_of(target) {
        Some(reason) => PrefillPlan::Refused { reason },
        None => PrefillPlan::Fill(NotesPrefill { pane_key: pane_key.to_string(), text: prompt.text.clone(), submit: false }),
    }
}
