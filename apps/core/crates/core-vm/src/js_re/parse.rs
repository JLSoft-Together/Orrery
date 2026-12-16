use super::*;

pub(super) struct Parser<'a> {
    pub(super) s: &'a [char],
    pub(super) i: usize,
    pub(super) groups: usize,
}

impl Parser<'_> {
    pub(super) fn peek(&self) -> Option<char> {
        self.s.get(self.i).copied()
    }

    pub(super) fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    pub(super) fn alt(&mut self) -> Node {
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

    pub(super) fn concat(&mut self) -> Node {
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

    pub(super) fn number(&mut self) -> Option<usize> {
        let start = self.i;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.i += 1;
        }
        self.s[start..self.i].iter().collect::<String>().parse().ok()
    }

    pub(super) fn quant(&mut self, atom: Node) -> Node {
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

    pub(super) fn escape_char(&mut self, c: char) -> char {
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

    pub(super) fn class_escape(c: char) -> Option<Item> {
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

    pub(super) fn atom(&mut self) -> Node {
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

    pub(super) fn class_char(&mut self) -> (char, Option<Item>) {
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

    pub(super) fn class(&mut self) -> Node {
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
