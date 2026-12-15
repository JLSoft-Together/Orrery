use serde::{Deserialize, Serialize};

use super::model::{DiffFile, DiffLine, LineType};
use super::opts::DiffHighlight;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BlockType {
    Added,
    Deleted,
    Modified,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Block {
    pub hunk: usize,
    pub from: usize,
    pub to: usize,
    pub line1: i64,
    pub line2: i64,
    pub vcs_line1: i64,
    pub vcs_line2: i64,
    #[serde(rename = "type")]
    pub kind: BlockType,
    pub dels: Vec<DiffLine>,
    pub adds: Vec<DiffLine>,
}

fn close(run: &mut Option<Block>, at: usize, old_no: i64, new_no: i64, out: &mut Vec<Block>) {
    if let Some(mut b) = run.take() {
        b.to = at;
        b.line2 = new_no - 1;
        b.vcs_line2 = old_no - 1;
        b.kind = match (b.adds.is_empty(), b.dels.is_empty()) {
            (false, false) => BlockType::Modified,
            (false, true) => BlockType::Added,
            _ => BlockType::Deleted,
        };
        out.push(b);
    }
}

pub fn change_blocks(file: &DiffFile) -> Vec<Block> {
    let mut out = Vec::new();
    for (hi, h) in file.hunks.iter().enumerate() {
        let mut old_no = if h.old_count == 0 { h.old_start + 1 } else { h.old_start };
        let mut new_no = if h.new_count == 0 { h.new_start + 1 } else { h.new_start };
        let mut run: Option<Block> = None;
        for (i, l) in h.lines.iter().enumerate() {
            match l.kind {
                LineType::Ctx => {
                    close(&mut run, i, old_no, new_no, &mut out);
                    old_no += 1;
                    new_no += 1;
                }
                LineType::Note => {}
                LineType::Del | LineType::Add => {
                    let b = run.get_or_insert_with(|| Block {
                        hunk: hi,
                        from: i,
                        to: i,
                        line1: new_no - 1,
                        line2: new_no - 1,
                        vcs_line1: old_no - 1,
                        vcs_line2: old_no - 1,
                        kind: BlockType::Modified,
                        dels: Vec::new(),
                        adds: Vec::new(),
                    });
                    if l.kind == LineType::Del {
                        b.dels.push(l.clone());
                        old_no += 1;
                    } else {
                        b.adds.push(l.clone());
                        new_no += 1;
                    }
                }
            }
        }
        close(&mut run, h.lines.len(), old_no, new_no, &mut out);
    }
    out
}

pub fn split_modified(file: &DiffFile, blocks: &[Block]) -> Vec<Block> {
    let mut out = Vec::new();
    for b in blocks {
        if b.kind != BlockType::Modified {
            out.push(b.clone());
            continue;
        }
        let lines = &file.hunks[b.hunk].lines;
        let first_add = lines.iter().enumerate().position(|(i, l)| i >= b.from && i < b.to && l.kind == LineType::Add);
        let Some(first_add) = first_add else {
            out.push(b.clone());
            continue;
        };
        if lines[first_add..b.to.min(lines.len()).max(first_add)].iter().any(|l| l.kind == LineType::Del) {
            out.push(b.clone());
            continue;
        }
        out.push(Block { to: first_add, line2: b.line1, kind: BlockType::Deleted, adds: Vec::new(), ..b.clone() });
        out.push(Block { from: first_add, vcs_line1: b.vcs_line2, kind: BlockType::Added, dels: Vec::new(), ..b.clone() });
    }
    out
}

pub fn view_blocks(file: &DiffFile, highlight: DiffHighlight) -> Vec<Block> {
    if highlight == DiffHighlight::Split {
        split_modified(file, &change_blocks(file))
    } else {
        change_blocks(file)
    }
}

pub fn block_at(blocks: &[Block], line: i64) -> i64 {
    blocks
        .iter()
        .position(|b| if b.line1 == b.line2 { b.line1 == line } else { line >= b.line1 && line < b.line2 })
        .map_or(-1, |i| i as i64)
}

fn as_context(l: &DiffLine) -> Option<String> {
    match l.kind {
        LineType::Ctx => Some(l.raw.clone()),
        LineType::Add => Some(format!(" {}", l.raw.get(1..).unwrap_or(""))),
        _ => None,
    }
}

pub fn block_patch(file: &DiffFile, block: &Block, context: usize) -> String {
    let lines = &file.hunks[block.hunk].lines;
    let mut before: Vec<String> = Vec::new();
    let mut i = block.from as isize - 1;
    while i >= 0 && before.len() < context {
        if let Some(c) = as_context(&lines[i as usize]) {
            before.insert(0, c);
        }
        i -= 1;
    }
    let mut after: Vec<String> = Vec::new();
    let mut i = block.to;
    while i < lines.len() && after.len() < context {
        let l = &lines[i];
        if l.kind == LineType::Note {
            let prev_del = i > 0 && lines[i - 1].kind == LineType::Del;
            if !after.is_empty() && !prev_del {
                after.push(l.raw.clone());
            }
            i += 1;
            continue;
        }
        if let Some(c) = as_context(l) {
            after.push(c);
        }
        i += 1;
    }
    let body = lines.iter().skip(block.from).take(block.to.saturating_sub(block.from)).map(|l| l.raw.as_str());
    let ctx_count = (before.len() + after.iter().filter(|l| !l.starts_with('\\')).count()) as i64;
    let old_count = ctx_count + block.dels.len() as i64;
    let new_count = ctx_count + block.adds.len() as i64;
    let first_new = block.line1 - before.len() as i64 + 1;
    let new_start = if new_count != 0 { first_new } else { block.line1 };
    let old_start = if new_count != 0 {
        if old_count != 0 {
            first_new
        } else {
            first_new - 1
        }
    } else {
        block.line1 + 1
    };
    let a = file.old_path.as_deref().unwrap_or(&file.path);
    let b = file.new_path.as_deref().unwrap_or(&file.path);
    let mut out = format!("diff --git a/{a} b/{b}\n--- a/{a}\n+++ b/{b}\n@@ -{old_start},{old_count} +{new_start},{new_count} @@\n");
    for l in before.iter().map(String::as_str).chain(body).chain(after.iter().map(String::as_str)) {
        out.push_str(l);
        out.push('\n');
    }
    out
}
