use super::fold_table::{BASE, MARKS};

fn is_mark(cp: u32) -> bool {
    MARKS
        .binary_search_by(|&(a, b)| {
            if b < cp {
                std::cmp::Ordering::Less
            } else if a > cp {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

fn push_base(out: &mut String, c: char) {
    let cp = c as u32;
    if is_mark(cp) {
        return;
    }
    if (0xAC00..=0xD7A3).contains(&cp) {
        let s = cp - 0xAC00;
        let jamo = [0x1100 + s / 588, 0x1161 + (s % 588) / 28, 0x11A7 + s % 28];
        let n = if s.is_multiple_of(28) { 2 } else { 3 };
        out.extend(jamo[..n].iter().filter_map(|&j| char::from_u32(j)));
        return;
    }
    match BASE.binary_search_by_key(&cp, |&(k, _)| k) {
        Ok(i) => out.push_str(BASE[i].1),
        Err(_) => out.push(c),
    }
}

pub fn strip_marks(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        push_base(&mut out, c);
    }
    out
}

pub fn fold(s: &str) -> String {
    strip_marks(&s.to_lowercase()).replace('đ', "d")
}
