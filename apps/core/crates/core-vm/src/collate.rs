mod latin;

use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strength {
    Base,
    Variant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Collator {
    pub strength: Strength,
    pub numeric: bool,
}

pub const DEFAULT: Collator = Collator { strength: Strength::Variant, numeric: false };
pub const NAME: Collator = Collator { strength: Strength::Base, numeric: true };

const VAR_ORDER: &str = " _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Prim {
    Var(u32),
    Num(usize, String),
    Letter(u32),
}

#[derive(Debug, Default)]
struct Keys {
    primary: Vec<Prim>,
    secondary: Vec<u32>,
    tertiary: Vec<u8>,
}

fn is_mark(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F)
}

fn fold_latin(c: char) -> Option<(&'static str, u32)> {
    latin::LATIN.binary_search_by(|(k, _, _)| k.cmp(&c)).ok().map(|i| (latin::LATIN[i].1, latin::LATIN[i].2))
}

fn var_rank(c: char) -> u32 {
    if c.is_whitespace() {
        return 0;
    }
    match VAR_ORDER.chars().position(|v| v == c) {
        Some(i) => i as u32 + 1,
        None => 1_000 + c as u32,
    }
}

impl Keys {
    fn push(&mut self, p: Prim, sec: u32, upper: bool) {
        self.primary.push(p);
        self.secondary.push(sec);
        self.tertiary.push(u8::from(upper));
    }

    fn build(s: &str, numeric: bool) -> Keys {
        let mut k = Keys::default();
        let chars: Vec<char> = s.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if is_mark(c) {
                if let Some(last) = k.secondary.last_mut() {
                    if *last == 0 {
                        *last = c as u32;
                    }
                }
                i += 1;
                continue;
            }
            if c.is_ascii_digit() {
                if numeric {
                    let start = i;
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                    let run: String = chars[start..i].iter().collect();
                    let trimmed = run.trim_start_matches('0');
                    let digits = if trimmed.is_empty() { "0" } else { trimmed };
                    k.push(Prim::Num(digits.len(), digits.to_string()), 0, false);
                    continue;
                }
                k.push(Prim::Num(1, c.to_string()), 0, false);
                i += 1;
                continue;
            }
            if c.is_alphabetic() {
                let upper = c.is_uppercase();
                if let Some((base, sec)) = fold_latin(c) {
                    for (n, b) in base.chars().enumerate() {
                        k.push(Prim::Letter(b as u32), if n == 0 { sec } else { 0 }, upper);
                    }
                } else {
                    let lower = c.to_lowercase().next().unwrap_or(c);
                    k.push(Prim::Letter(lower as u32), 0, upper);
                }
                i += 1;
                continue;
            }
            k.push(Prim::Var(var_rank(c)), 0, false);
            i += 1;
        }
        k
    }
}

impl Collator {
    pub fn compare(&self, a: &str, b: &str) -> Ordering {
        if a == b {
            return Ordering::Equal;
        }
        let x = Keys::build(a, self.numeric);
        let y = Keys::build(b, self.numeric);
        let primary = x.primary.cmp(&y.primary);
        if primary != Ordering::Equal || self.strength == Strength::Base {
            return primary;
        }
        x.secondary.cmp(&y.secondary).then_with(|| x.tertiary.cmp(&y.tertiary))
    }
}

pub fn locale_compare(a: &str, b: &str) -> Ordering {
    DEFAULT.compare(a, b)
}
