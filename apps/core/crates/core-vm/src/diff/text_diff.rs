use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::model::DiffFile;
use super::parse::parse_unified_diff;

pub const TEXT_DIFF_CONTEXT: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EditOp {
    Equal,
    Delete,
    Insert,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextDiff {
    pub file: DiffFile,
    pub unified: String,
    pub identical: bool,
}

fn split_lines(text: &str) -> (Vec<&str>, bool) {
    if text.is_empty() {
        return (Vec::new(), true);
    }
    let mut parts: Vec<&str> = text.split('\n').collect();
    let eol = parts.last() == Some(&"");
    if eol {
        parts.pop();
    }
    (parts, eol)
}

fn ids<'a>(a: &[&'a str], a_eol: bool, b: &[&'a str], b_eol: bool) -> (Vec<u32>, Vec<u32>) {
    let mut table: HashMap<(&'a str, bool), u32> = HashMap::new();
    let mut map = |lines: &[&'a str], eol: bool| {
        let mut out = Vec::with_capacity(lines.len());
        for (i, s) in lines.iter().enumerate() {
            let n = table.len() as u32;
            out.push(*table.entry((*s, !eol && i + 1 == lines.len())).or_insert(n));
        }
        out
    };
    let x = map(a, a_eol);
    let y = map(b, b_eol);
    (x, y)
}

fn bisect(a: &[u32], b: &[u32]) -> Option<(usize, usize)> {
    let (n, m) = (a.len() as isize, b.len() as isize);
    let max_d = (n + m + 1) / 2;
    let off = max_d;
    let len = (2 * max_d + 2) as usize;
    let mut v1 = vec![-1isize; len];
    let mut v2 = vec![-1isize; len];
    v1[(off + 1) as usize] = 0;
    v2[(off + 1) as usize] = 0;
    let delta = n - m;
    let front = delta % 2 != 0;
    let (mut k1s, mut k1e, mut k2s, mut k2e) = (0isize, 0isize, 0isize, 0isize);
    for d in 0..max_d {
        let mut k1 = -d + k1s;
        while k1 <= d - k1e {
            let k1o = (off + k1) as usize;
            let mut x1 = if k1 == -d || (k1 != d && v1[k1o - 1] < v1[k1o + 1]) { v1[k1o + 1] } else { v1[k1o - 1] + 1 };
            let mut y1 = x1 - k1;
            while x1 < n && y1 < m && a[x1 as usize] == b[y1 as usize] {
                x1 += 1;
                y1 += 1;
            }
            v1[k1o] = x1;
            if x1 > n {
                k1e += 2;
            } else if y1 > m {
                k1s += 2;
            } else if front {
                let k2o = off + delta - k1;
                if k2o >= 0 && (k2o as usize) < len && v2[k2o as usize] != -1 {
                    let x2 = n - v2[k2o as usize];
                    if x1 >= x2 {
                        return Some((x1 as usize, y1 as usize));
                    }
                }
            }
            k1 += 2;
        }
        let mut k2 = -d + k2s;
        while k2 <= d - k2e {
            let k2o = (off + k2) as usize;
            let mut x2 = if k2 == -d || (k2 != d && v2[k2o - 1] < v2[k2o + 1]) { v2[k2o + 1] } else { v2[k2o - 1] + 1 };
            let mut y2 = x2 - k2;
            while x2 < n && y2 < m && a[(n - x2 - 1) as usize] == b[(m - y2 - 1) as usize] {
                x2 += 1;
                y2 += 1;
            }
            v2[k2o] = x2;
            if x2 > n {
                k2e += 2;
            } else if y2 > m {
                k2s += 2;
            } else if !front {
                let k1o = off + delta - k2;
                if k1o >= 0 && (k1o as usize) < len && v1[k1o as usize] != -1 {
                    let x1 = v1[k1o as usize];
                    let y1 = off + x1 - k1o;
                    if x1 >= n - x2 {
                        return Some((x1 as usize, y1 as usize));
                    }
                }
            }
            k2 += 2;
        }
    }
    None
}

fn diff_ids(a: &[u32], b: &[u32], out: &mut Vec<EditOp>) {
    let pre = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[pre..], &b[pre..]);
    let suf = a.iter().rev().zip(b.iter().rev()).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[..a.len() - suf], &b[..b.len() - suf]);
    out.extend(std::iter::repeat_n(EditOp::Equal, pre));
    if a.is_empty() || b.is_empty() {
        out.extend(std::iter::repeat_n(EditOp::Delete, a.len()));
        out.extend(std::iter::repeat_n(EditOp::Insert, b.len()));
    } else {
        match bisect(a, b) {
            Some((x, y)) => {
                diff_ids(&a[..x], &b[..y], out);
                diff_ids(&a[x..], &b[y..], out);
            }
            None => {
                out.extend(std::iter::repeat_n(EditOp::Delete, a.len()));
                out.extend(std::iter::repeat_n(EditOp::Insert, b.len()));
            }
        }
    }
    out.extend(std::iter::repeat_n(EditOp::Equal, suf));
}

pub fn line_ops(old: &str, new: &str) -> Vec<EditOp> {
    let (a, a_eol) = split_lines(old);
    let (b, b_eol) = split_lines(new);
    let (x, y) = ids(&a, a_eol, &b, b_eol);
    let mut out = Vec::with_capacity(x.len().max(y.len()));
    diff_ids(&x, &y, &mut out);
    out
}

fn range(start: usize, count: usize) -> String {
    let s = if count == 0 { start } else { start + 1 };
    if count == 1 {
        format!("{s}")
    } else {
        format!("{s},{count}")
    }
}

fn section_of<'a>(a: &[&'a str], start: usize) -> &'a str {
    for line in a[..start.min(a.len())].iter().rev() {
        let first = line.as_bytes().first().copied();
        if first.is_some_and(|c| c.is_ascii_alphabetic() || c == b'_' || c == b'$') {
            let t = line.trim_end();
            let mut end = t.len().min(80);
            while !t.is_char_boundary(end) {
                end -= 1;
            }
            return &t[..end];
        }
    }
    ""
}

pub fn text_diff(old: &str, new: &str, path: &str, context: usize) -> TextDiff {
    let (a, a_eol) = split_lines(old);
    let (b, b_eol) = split_lines(new);
    let ops = line_ops(old, new);
    let identical = ops.iter().all(|o| *o == EditOp::Equal);
    let mut text = format!("diff --git a/{path} b/{path}\n--- a/{path}\n+++ b/{path}\n");
    if !identical {
        let mut at = Vec::with_capacity(ops.len());
        let (mut i, mut j) = (0usize, 0usize);
        for op in &ops {
            at.push((i, j));
            match op {
                EditOp::Equal => {
                    i += 1;
                    j += 1;
                }
                EditOp::Delete => i += 1,
                EditOp::Insert => j += 1,
            }
        }
        let changes: Vec<usize> = (0..ops.len()).filter(|k| ops[*k] != EditOp::Equal).collect();
        let mut groups: Vec<(usize, usize)> = Vec::new();
        for &k in &changes {
            match groups.last_mut() {
                Some(g) if k - g.1 <= 2 * context + 1 => g.1 = k,
                _ => groups.push((k, k)),
            }
        }
        for (first, last) in groups {
            let s = first.saturating_sub(context);
            let e = (last + context + 1).min(ops.len());
            let (os, ns) = at[s];
            let oc = ops[s..e].iter().filter(|o| **o != EditOp::Insert).count();
            let nc = ops[s..e].iter().filter(|o| **o != EditOp::Delete).count();
            let func = section_of(&a, os);
            let sp = if func.is_empty() { "" } else { " " };
            text.push_str(&format!("@@ -{} +{} @@{sp}{func}\n", range(os, oc), range(ns, nc)));
            for k in s..e {
                let (oi, nj) = at[k];
                let (mark, line, open) = match ops[k] {
                    EditOp::Equal => (' ', a[oi], !a_eol && oi + 1 == a.len()),
                    EditOp::Delete => ('-', a[oi], !a_eol && oi + 1 == a.len()),
                    EditOp::Insert => ('+', b[nj], !b_eol && nj + 1 == b.len()),
                };
                text.push(mark);
                text.push_str(line);
                text.push('\n');
                if open {
                    text.push_str("\\ No newline at end of file\n");
                }
            }
        }
    }
    let file = parse_unified_diff(&text).into_iter().next().unwrap_or_else(|| DiffFile { path: path.to_string(), ..DiffFile::default() });
    TextDiff { file, unified: text, identical }
}
