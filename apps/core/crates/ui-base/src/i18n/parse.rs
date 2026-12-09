use std::fmt;

use super::args::Args;
use super::plural;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    Text(Box<str>),
    Arg(Box<str>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub forms: Vec<Vec<Part>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub at: usize,
    pub reason: &'static str,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at byte {}", self.reason, self.at)
    }
}

impl std::error::Error for ParseError {}

fn flush(text: &mut String, form: &mut Vec<Part>) {
    if !text.is_empty() {
        form.push(Part::Text(std::mem::take(text).into_boxed_str()));
    }
}

fn trim_form(form: &mut Vec<Part>) {
    if let Some(Part::Text(t)) = form.first_mut() {
        *t = t.trim_start().into();
    }
    if let Some(Part::Text(t)) = form.last_mut() {
        *t = t.trim_end().into();
    }
    form.retain(|p| !matches!(p, Part::Text(t) if t.is_empty()));
}

fn is_ident(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_') && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub fn parse(src: &str) -> Result<Message, ParseError> {
    let mut forms = Vec::new();
    let mut form = Vec::new();
    let mut text = String::new();
    let mut it = src.char_indices().peekable();
    while let Some((at, c)) = it.next() {
        match c {
            '|' => {
                flush(&mut text, &mut form);
                forms.push(std::mem::take(&mut form));
            }
            '{' => {
                let rest = &src[at + 1..];
                let trimmed = rest.trim_start();
                if let Some(lit) = trimmed.strip_prefix('\'') {
                    let end = lit.find("'}").ok_or(ParseError { at, reason: "unterminated literal" })?;
                    text.push_str(&lit[..end]);
                    let consumed = at + 1 + (rest.len() - trimmed.len()) + 1 + end + 2;
                    while it.peek().is_some_and(|(i, _)| *i < consumed) {
                        it.next();
                    }
                } else {
                    let end = rest.find('}').ok_or(ParseError { at, reason: "unterminated placeholder" })?;
                    let name = rest[..end].trim();
                    if !is_ident(name) {
                        return Err(ParseError { at, reason: "unsupported placeholder" });
                    }
                    flush(&mut text, &mut form);
                    form.push(Part::Arg(name.into()));
                    let consumed = at + 1 + end + 1;
                    while it.peek().is_some_and(|(i, _)| *i < consumed) {
                        it.next();
                    }
                }
            }
            '}' => return Err(ParseError { at, reason: "unbalanced close brace" }),
            '@' => return Err(ParseError { at, reason: "linked message not supported" }),
            _ => text.push(c),
        }
    }
    flush(&mut text, &mut form);
    forms.push(form);
    if forms.len() > 1 {
        forms.iter_mut().for_each(trim_form);
    }
    Ok(Message { forms })
}

impl Message {
    pub fn parse(src: &str) -> Result<Message, ParseError> {
        parse(src)
    }

    pub fn arg_names(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for p in self.forms.iter().flatten() {
            if let Part::Arg(n) = p {
                if !out.contains(&&**n) {
                    out.push(n);
                }
            }
        }
        out.sort_unstable();
        out
    }

    pub fn is_plural(&self) -> bool {
        self.forms.len() > 1
    }

    pub fn render(&self, args: &Args) -> String {
        let default_args;
        let args = if args.plural_count().is_none() && self.is_plural() {
            default_args = args.clone().plural(1);
            &default_args
        } else {
            args
        };
        let form = &self.forms[plural::select(self.forms.len(), args.plural_count())];
        let mut out = String::new();
        for p in form {
            match p {
                Part::Text(t) => out.push_str(t),
                Part::Arg(n) => {
                    if let Some(v) = args.get(n) {
                        out.push_str(&v);
                    }
                }
            }
        }
        out
    }
}
