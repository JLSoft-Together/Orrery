use core_vm::diff::{DiffFile, TEXT_DIFF_CONTEXT, text_diff};

pub const MAX_BYTES: usize = 512 * 1024;
pub const MAX_LINES: usize = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    Left,
    Right,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TextResult {
    TooLarge(Which),
    Identical,
    Differs(DiffFile),
}

pub fn too_large(text: &str) -> bool {
    text.len() > MAX_BYTES || text.split('\n').take(MAX_LINES + 2).count() > MAX_LINES + 1
}

pub fn compare(left: &str, right: &str) -> TextResult {
    if too_large(left) {
        return TextResult::TooLarge(Which::Left);
    }
    if too_large(right) {
        return TextResult::TooLarge(Which::Right);
    }
    let d = text_diff(left, right, "text", TEXT_DIFF_CONTEXT);
    if d.identical { TextResult::Identical } else { TextResult::Differs(d.file) }
}
