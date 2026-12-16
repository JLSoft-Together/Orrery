use crate::js::js_space;

mod parse;
use parse::*;

#[derive(Debug, Clone)]
enum Item {
    Range(char, char),
    Space(bool),
    Word(bool),
    Digit(bool),
}

#[derive(Debug, Clone)]
struct Class {
    neg: bool,
    items: Vec<Item>,
}

#[derive(Debug, Clone)]
enum Node {
    Char(char),
    Any,
    Class(Class),
    Start,
    End,
    WordB(bool),
    Group(Box<Node>, Option<usize>),
    Look(Box<Node>, bool),
    Concat(Vec<Node>),
    Alt(Vec<Node>),
    Repeat { node: Box<Node>, min: usize, max: Option<usize>, greedy: bool },
}

#[derive(Debug, Clone)]
pub(crate) struct Re {
    node: Node,
    groups: usize,
    icase: bool,
    multi: bool,
}

type Caps = Vec<Option<(usize, usize)>>;

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn fold(c: char) -> char {
    let mut l = c.to_lowercase();
    match (l.next(), l.next()) {
        (Some(x), None) => x,
        _ => c,
    }
}

impl Item {
    fn hit(&self, c: char, icase: bool) -> bool {
        match self {
            Item::Range(a, b) => (*a..=*b).contains(&c) || (icase && ((*a..=*b).contains(&fold(c)) || c.to_uppercase().any(|u| (*a..=*b).contains(&u)))),
            Item::Space(neg) => js_space(c) != *neg,
            Item::Word(neg) => is_word(c) != *neg,
            Item::Digit(neg) => c.is_ascii_digit() != *neg,
        }
    }
}

impl Class {
    fn hit(&self, c: char, icase: bool) -> bool {
        self.items.iter().any(|i| i.hit(c, icase)) != self.neg
    }
}

struct Run<'a> {
    t: &'a [char],
    icase: bool,
    multi: bool,
    steps: usize,
}

fn is_line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

const STEP_LIMIT: usize = 5_000_000;

impl Run<'_> {
    fn eq(&self, a: char, b: char) -> bool {
        a == b || (self.icase && fold(a) == fold(b))
    }

    fn word_at(&self, i: usize) -> bool {
        self.t.get(i).is_some_and(|c| is_word(*c))
    }

    fn m(&mut self, n: &Node, i: usize, caps: &mut Caps, k: &mut dyn FnMut(&mut Self, usize, &mut Caps) -> bool) -> bool {
        self.steps += 1;
        if self.steps > STEP_LIMIT {
            return false;
        }
        match n {
            Node::Char(c) => i < self.t.len() && self.eq(self.t[i], *c) && k(self, i + 1, caps),
            Node::Any => i < self.t.len() && !matches!(self.t[i], '\n' | '\r' | '\u{2028}' | '\u{2029}') && k(self, i + 1, caps),
            Node::Class(cl) => i < self.t.len() && cl.hit(self.t[i], self.icase) && k(self, i + 1, caps),
            Node::Start => (i == 0 || (self.multi && is_line_end(self.t[i - 1]))) && k(self, i, caps),
            Node::End => (i == self.t.len() || (self.multi && is_line_end(self.t[i]))) && k(self, i, caps),
            Node::WordB(want) => {
                let at = (i > 0 && self.word_at(i - 1)) != self.word_at(i);
                at == *want && k(self, i, caps)
            }
            Node::Group(inner, idx) => {
                let Some(g) = *idx else {
                    return self.m(inner, i, caps, k);
                };
                let old = caps[g];
                let ok = self.m(inner, i, caps, &mut |r: &mut Self, j, c: &mut Caps| {
                    let prev = c[g];
                    c[g] = Some((i, j));
                    if k(r, j, c) {
                        return true;
                    }
                    c[g] = prev;
                    false
                });
                if !ok {
                    caps[g] = old;
                }
                ok
            }
            Node::Look(inner, pos) => {
                let mut probe = caps.clone();
                let hit = self.m(inner, i, &mut probe, &mut |_, _, _| true);
                if hit != *pos {
                    return false;
                }
                if hit {
                    let saved = caps.clone();
                    *caps = probe;
                    if k(self, i, caps) {
                        return true;
                    }
                    *caps = saved;
                    false
                } else {
                    k(self, i, caps)
                }
            }
            Node::Concat(list) => self.seq(list, i, caps, k),
            Node::Alt(alts) => alts.iter().any(|a| self.m(a, i, caps, k)),
            Node::Repeat { node, min, max, greedy } => self.rep(node, *min, *max, *greedy, 0, i, usize::MAX, caps, k),
        }
    }

    fn seq(&mut self, list: &[Node], i: usize, caps: &mut Caps, k: &mut dyn FnMut(&mut Self, usize, &mut Caps) -> bool) -> bool {
        match list.split_first() {
            None => k(self, i, caps),
            Some((first, rest)) => self.m(first, i, caps, &mut |r: &mut Self, j, c: &mut Caps| r.seq(rest, j, c, k)),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn rep(&mut self, n: &Node, min: usize, max: Option<usize>, greedy: bool, count: usize, i: usize, last: usize, caps: &mut Caps, k: &mut dyn FnMut(&mut Self, usize, &mut Caps) -> bool) -> bool {
        if count > min && i == last {
            return false;
        }
        let can_more = max.is_none_or(|m| count < m);
        let more = |r: &mut Self, caps: &mut Caps, k: &mut dyn FnMut(&mut Self, usize, &mut Caps) -> bool| {
            can_more && r.m(n, i, caps, &mut |r2: &mut Self, j, c: &mut Caps| r2.rep(n, min, max, greedy, count + 1, j, i, c, k))
        };
        if count < min {
            return more(self, caps, k);
        }
        if !greedy && k(self, i, caps) {
            return true;
        }
        if more(self, caps, k) {
            return true;
        }
        greedy && k(self, i, caps)
    }
}

impl Re {
    pub(crate) fn new(src: &str, flags: &str) -> Re {
        let chars: Vec<char> = src.chars().collect();
        let mut p = Parser { s: &chars, i: 0, groups: 0 };
        let node = p.alt();
        Re { node, groups: p.groups, icase: flags.contains('i'), multi: flags.contains('m') }
    }

    fn run_at(&self, t: &[char], start: usize) -> Option<Caps> {
        let mut caps: Caps = vec![None; self.groups + 1];
        let mut end = None;
        let mut r = Run { t, icase: self.icase, multi: self.multi, steps: 0 };
        let ok = r.m(&self.node, start, &mut caps, &mut |_, j, _| {
            end = Some(j);
            true
        });
        if !ok {
            return None;
        }
        caps[0] = Some((start, end.unwrap_or(start)));
        Some(caps)
    }

    fn search(&self, text: &str) -> Option<(Vec<char>, Caps)> {
        let t: Vec<char> = text.chars().collect();
        for s in 0..=t.len() {
            if let Some(c) = self.run_at(&t, s) {
                return Some((t, c));
            }
        }
        None
    }

    pub(crate) fn find_all(&self, text: &str) -> Vec<(usize, Vec<Option<String>>)> {
        let t: Vec<char> = text.chars().collect();
        let mut out = Vec::new();
        let mut s = 0;
        while s <= t.len() {
            match self.run_at(&t, s) {
                Some(caps) => {
                    let (a, b) = caps[0].unwrap_or((s, s));
                    out.push((a, caps.iter().map(|c| c.map(|(x, y)| t[x..y].iter().collect())).collect()));
                    s = if b > a { b } else { s + 1 };
                }
                None => s += 1,
            }
        }
        out
    }

    pub(crate) fn is_match_chars(&self, t: &[char]) -> bool {
        (0..=t.len()).any(|s| self.run_at(t, s).is_some())
    }

    pub(crate) fn is_match(&self, text: &str) -> bool {
        self.search(text).is_some()
    }

    pub(crate) fn exec(&self, text: &str) -> Option<Vec<Option<String>>> {
        let (t, caps) = self.search(text)?;
        Some(caps.into_iter().map(|c| c.map(|(a, b)| t[a..b].iter().collect())).collect())
    }
}

#[cfg(test)]
mod tests;
