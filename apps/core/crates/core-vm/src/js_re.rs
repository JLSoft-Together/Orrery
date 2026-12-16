use crate::js::js_space;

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

struct Parser<'a> {
    s: &'a [char],
    i: usize,
    groups: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<char> {
        self.s.get(self.i).copied()
    }

    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn alt(&mut self) -> Node {
        let mut alts = vec![self.concat()];
        while self.eat('|') {
            alts.push(self.concat());
        }
        if alts.len() == 1 {
            alts.pop().unwrap_or(Node::Concat(Vec::new()))
        } else {
            Node::Alt(alts)
        }
    }

    fn concat(&mut self) -> Node {
        let mut out = Vec::new();
        while let Some(c) = self.peek() {
            if c == '|' || c == ')' {
                break;
            }
            let atom = self.atom();
            out.push(self.quant(atom));
        }
        Node::Concat(out)
    }

    fn number(&mut self) -> Option<usize> {
        let start = self.i;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.i += 1;
        }
        self.s[start..self.i].iter().collect::<String>().parse().ok()
    }

    fn quant(&mut self, atom: Node) -> Node {
        let (min, max) = match self.peek() {
            Some('*') => (0, None),
            Some('+') => (1, None),
            Some('?') => (0, Some(1)),
            Some('{') => {
                let save = self.i;
                self.i += 1;
                let Some(min) = self.number() else {
                    self.i = save;
                    return atom;
                };
                let max = if self.eat(',') { self.number() } else { Some(min) };
                if !self.eat('}') {
                    self.i = save;
                    return atom;
                }
                self.i -= 1;
                (min, max)
            }
            _ => return atom,
        };
        self.i += 1;
        let greedy = !self.eat('?');
        Node::Repeat { node: Box::new(atom), min, max, greedy }
    }

    fn escape_char(&mut self, c: char) -> char {
        match c {
            't' => '\t',
            'n' => '\n',
            'r' => '\r',
            'v' => '\u{b}',
            'f' => '\u{c}',
            '0' => '\0',
            'u' | 'x' => {
                let n = if c == 'u' { 4 } else { 2 };
                let hex: String = self.s.get(self.i..self.i + n).map(|h| h.iter().collect()).unwrap_or_default();
                match u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                    Some(ch) if hex.len() == n => {
                        self.i += n;
                        ch
                    }
                    _ => c,
                }
            }
            other => other,
        }
    }

    fn class_escape(c: char) -> Option<Item> {
        match c {
            's' => Some(Item::Space(false)),
            'S' => Some(Item::Space(true)),
            'w' => Some(Item::Word(false)),
            'W' => Some(Item::Word(true)),
            'd' => Some(Item::Digit(false)),
            'D' => Some(Item::Digit(true)),
            _ => None,
        }
    }

    fn atom(&mut self) -> Node {
        let c = self.s[self.i];
        self.i += 1;
        match c {
            '.' => Node::Any,
            '^' => Node::Start,
            '$' => Node::End,
            '(' => {
                let mut cap = true;
                let mut look = None;
                if self.eat('?') {
                    cap = false;
                    if self.eat('=') {
                        look = Some(true);
                    } else if self.eat('!') {
                        look = Some(false);
                    } else {
                        self.eat(':');
                    }
                }
                let idx = if cap {
                    self.groups += 1;
                    Some(self.groups)
                } else {
                    None
                };
                let inner = self.alt();
                self.eat(')');
                match look {
                    Some(pos) => Node::Look(Box::new(inner), pos),
                    None => Node::Group(Box::new(inner), idx),
                }
            }
            '[' => self.class(),
            '\\' => {
                let e = self.s[self.i];
                self.i += 1;
                if let Some(item) = Self::class_escape(e) {
                    return Node::Class(Class { neg: false, items: vec![item] });
                }
                match e {
                    'b' => Node::WordB(true),
                    'B' => Node::WordB(false),
                    _ => Node::Char(self.escape_char(e)),
                }
            }
            other => Node::Char(other),
        }
    }

    fn class_char(&mut self) -> (char, Option<Item>) {
        let c = self.s[self.i];
        self.i += 1;
        if c != '\\' {
            return (c, None);
        }
        let e = self.s[self.i];
        self.i += 1;
        if let Some(item) = Self::class_escape(e) {
            return (e, Some(item));
        }
        if e == 'b' {
            return ('\u{8}', None);
        }
        (self.escape_char(e), None)
    }

    fn class(&mut self) -> Node {
        let neg = self.eat('^');
        let mut items = Vec::new();
        while let Some(c) = self.peek() {
            if c == ']' {
                self.i += 1;
                break;
            }
            let (lo, special) = self.class_char();
            if let Some(item) = special {
                items.push(item);
                continue;
            }
            if self.peek() == Some('-') && self.s.get(self.i + 1).is_some_and(|n| *n != ']') {
                self.i += 1;
                let (hi, sp) = self.class_char();
                if let Some(item) = sp {
                    items.push(Item::Range(lo, lo));
                    items.push(Item::Range('-', '-'));
                    items.push(item);
                } else {
                    items.push(Item::Range(lo, hi));
                }
            } else {
                items.push(Item::Range(lo, lo));
            }
        }
        Node::Class(Class { neg, items })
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
mod tests {
    use super::Re;

    #[test]
    fn basics() {
        let r = Re::new(r"^<{7}(?: (.*))?$", "");
        assert_eq!(r.exec("<<<<<<< HEAD").unwrap()[1].as_deref(), Some("HEAD"));
        assert_eq!(r.exec("<<<<<<<").unwrap()[1], None);
        assert!(!r.is_match("<<<<<<<< x"));
        let w = Re::new(r"^([\w-]+)\s*=\s*(\w+)$", "");
        let c = w.exec("repo = read").unwrap();
        assert_eq!((c[1].as_deref(), c[2].as_deref()), (Some("repo"), Some("read")));
        assert!(Re::new(r"\.(?:png|jpe?g)$", "i").is_match("A.JPG"));
        assert!(!Re::new(r"\.(?:png|jpe?g)$", "i").is_match("a.png.txt"));
        assert!(Re::new(r"^(a+)+$", "").is_match("aaaa"));
        assert!(Re::new(r"x*?y", "").is_match("xxy"));
        assert!(Re::new(r"^\s*$", "").is_match(" \u{feff}\t"));
        assert!(Re::new(r"\bfoo\b", "").is_match("a foo b"));
        assert!(!Re::new(r"\bfoo\b", "").is_match("afoo"));
        assert!(Re::new(r"^(?:a|ab)c$", "").is_match("abc"));
        assert!(Re::new(r"^[^'\x22]+$", "").is_match("abc"));
        assert!(!Re::new(r"^a.b$", "").is_match("a\rb"));
    }
}
