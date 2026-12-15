use super::words::Rules;
use super::{closing, is_digit, is_ident, is_ident_start};

pub(super) fn ident_end(b: &[u8], mut j: usize) -> usize {
    while j < b.len() && is_ident(b[j]) {
        j += 1;
    }
    j
}

pub(super) fn hash_attr_end(b: &[u8], i: usize, r: Rules) -> Option<usize> {
    let mut j = i + 1;
    if r.bracket_attr {
        if b.get(j) == Some(&b'!') {
            j += 1;
        }
        if b.get(j) != Some(&b'[') {
            return None;
        }
        j += 1;
    }
    if b.get(j).is_some_and(|&x| is_ident_start(x)) { Some(ident_end(b, j + 1)) } else { None }
}

pub(super) fn number_end(b: &[u8], i: usize) -> usize {
    let hex = b[i] == b'0' && matches!(b.get(i + 1), Some(b'x' | b'X'));
    let mut j = i + 1;
    while j < b.len() {
        let c = b[j];
        let dot = c == b'.' && b.get(j + 1).is_some_and(|&x| is_digit(x));
        let sign = (c == b'+' || c == b'-') && !hex && matches!(b[j - 1], b'e' | b'E') && b.get(j + 1).is_some_and(|&x| is_digit(x));
        if is_ident(c) || dot || sign {
            j += 1;
        } else {
            break;
        }
    }
    j
}

pub(super) fn char_literal_end(line: &str, i: usize) -> Option<usize> {
    let b = line.as_bytes();
    let next = *b.get(i + 1)?;
    if next == b'\\' {
        let e = closing(b, b'\'', i + 1)?;
        return (e - i <= 12).then_some(e + 1);
    }
    if next == b'\'' {
        return None;
    }
    let ch = line.get(i + 1..)?.chars().next()?;
    let end = i + 1 + ch.len_utf8();
    (b.get(end) == Some(&b'\'')).then_some(end + 1)
}
