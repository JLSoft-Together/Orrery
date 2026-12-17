use serde::{Deserialize, Serialize};

use super::inline::{parse_inline_with, Inline, LinkRule};
use crate::js::{js_space, js_trim};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "lowercase")]
pub enum Block {
    P { c: Vec<Inline> },
    H { level: usize, c: Vec<Inline> },
    Code { lang: String, text: String },
    List { ordered: bool, start: u64, items: Vec<Vec<Inline>> },
    Quote { c: Vec<Inline> },
    Hr,
    Table { head: Vec<Vec<Inline>>, rows: Vec<Vec<Vec<Inline>>> },
}

fn is_line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

fn no_end(s: &str) -> bool {
    !s.chars().any(is_line_end)
}

fn skip_ws(s: &str) -> &str {
    s.trim_start_matches(js_space)
}

fn indent_up_to_3(line: &str) -> Option<&str> {
    let rest = skip_ws(line);
    let used = line[..line.len() - rest.len()].chars().count();
    (used <= 3).then_some(rest)
}

fn fence(line: &str) -> Option<(String, String)> {
    let rest = indent_up_to_3(line)?;
    let m = rest.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let n = rest.chars().take_while(|c| *c == m).count();
    if n < 3 {
        return None;
    }
    let after = skip_ws(&rest[n..]);
    let lang: String = after.chars().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '#' | '.' | '-')).collect();
    Some((m.to_string().repeat(n), lang))
}

fn heading(line: &str) -> Option<(usize, String)> {
    let rest = indent_up_to_3(line)?;
    let k = rest.chars().take_while(|c| *c == '#').count();
    if !(1..=6).contains(&k) {
        return None;
    }
    let after = &rest[k..];
    let body = skip_ws(after);
    if body.len() == after.len() {
        return None;
    }
    let t = body.trim_end_matches(js_space);
    let t = t.trim_end_matches('#');
    let t = t.trim_end_matches(js_space);
    no_end(t).then(|| (k, t.to_string()))
}

fn bullet(line: &str) -> Option<String> {
    let rest = skip_ws(line);
    let mut cs = rest.chars();
    let c = cs.next().filter(|c| matches!(c, '-' | '*' | '+'))?;
    let after = &rest[c.len_utf8()..];
    let body = skip_ws(after);
    (body.len() != after.len() && no_end(body)).then(|| body.to_string())
}

fn ordered(line: &str) -> Option<(u64, String)> {
    let rest = skip_ws(line);
    let n = rest.chars().take_while(char::is_ascii_digit).count();
    if !(1..=9).contains(&n) {
        return None;
    }
    let after = rest[n..].strip_prefix(['.', ')'])?;
    let body = skip_ws(after);
    (body.len() != after.len() && no_end(body)).then(|| (rest[..n].parse().unwrap_or(0), body.to_string()))
}

fn quote(line: &str) -> Option<String> {
    let rest = indent_up_to_3(line)?.strip_prefix('>')?;
    let mut cs = rest.chars();
    let body = match cs.next() {
        Some(c) if js_space(c) => cs.as_str(),
        _ => rest,
    };
    no_end(body).then(|| body.to_string())
}

fn rule(line: &str) -> bool {
    let Some(rest) = indent_up_to_3(line) else { return false };
    let Some(m) = rest.chars().next().filter(|c| matches!(c, '-' | '*' | '_')) else { return false };
    rest.chars().all(|c| c == m || js_space(c)) && rest.chars().filter(|c| *c == m).count() >= 3
}

fn table_sep(line: &str) -> bool {
    let mut s = skip_ws(line);
    s = skip_ws(s.strip_prefix('|').unwrap_or(s));
    fn cell(s: &str) -> Option<&str> {
        let s = s.strip_prefix(':').unwrap_or(s);
        let n = s.chars().take_while(|c| *c == '-').count();
        if n == 0 {
            return None;
        }
        let s = &s[n..];
        Some(skip_ws(s.strip_prefix(':').unwrap_or(s)))
    }
    let Some(mut s) = cell(s) else { return false };
    while let Some(next) = s.strip_prefix('|').and_then(|after| cell(skip_ws(after))) {
        s = next;
    }
    skip_ws(s.strip_prefix('|').unwrap_or(s)).is_empty()
}

fn cells(line: &str) -> Vec<String> {
    let mut body = js_trim(line);
    if let Some(b) = body.strip_prefix('|') {
        body = b;
    }
    if body.ends_with('|') && !body.ends_with("\\|") {
        body = &body[..body.len() - 1];
    }
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut prev = '\0';
    for c in body.chars() {
        if c == '|' && prev != '\\' {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
        prev = c;
    }
    out.push(cur);
    out.into_iter().map(|c| js_trim(&c).replace("\\|", "|")).collect()
}

fn table_at(line: &str, next: Option<&str>) -> bool {
    line.contains('|') && next.is_some_and(|n| table_sep(n) && n.contains('-'))
}

fn starts_block(line: &str, next: Option<&str>) -> bool {
    fence(line).is_some() || heading(line).is_some() || bullet(line).is_some() || ordered(line).is_some() || quote(line).is_some() || rule(line) || table_at(line, next)
}

fn two_space_indent(s: &str) -> bool {
    s.chars().take(2).filter(|c| js_space(*c)).count() == 2
}

fn norm_lines(src: &str) -> Vec<String> {
    src.replace("\r\n", "\n").replace('\r', "\n").split('\n').map(String::from).collect()
}

pub fn parse_markdown(src: &str) -> Vec<Block> {
    parse_markdown_with(src, LinkRule::Web)
}

pub fn parse_markdown_with(src: &str, links: LinkRule) -> Vec<Block> {
    let lines = norm_lines(src);
    let get = |i: usize| lines.get(i).map(String::as_str);
    let mut blocks = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = &lines[i];
        if js_trim(line).is_empty() {
            i += 1;
            continue;
        }
        if let Some((marker, lang)) = fence(line) {
            let mut body = Vec::new();
            i += 1;
            while i < lines.len() && !lines[i].trim_start_matches(js_space).starts_with(&marker) {
                body.push(lines[i].as_str());
                i += 1;
            }
            i += 1;
            blocks.push(Block::Code { lang, text: body.join("\n") });
            continue;
        }
        if rule(line) {
            blocks.push(Block::Hr);
            i += 1;
            continue;
        }
        if let Some((level, text)) = heading(line) {
            blocks.push(Block::H { level, c: parse_inline_with(&text, links) });
            i += 1;
            continue;
        }
        if line.contains('|') && i + 1 < lines.len() && table_sep(&lines[i + 1]) && lines[i + 1].contains('-') {
            let head = cells(line).iter().map(|c| parse_inline_with(c, links)).collect();
            let mut rows = Vec::new();
            i += 2;
            while i < lines.len() && lines[i].contains('|') && !js_trim(&lines[i]).is_empty() {
                rows.push(cells(&lines[i]).iter().map(|c| parse_inline_with(c, links)).collect());
                i += 1;
            }
            blocks.push(Block::Table { head, rows });
            continue;
        }
        if quote(line).is_some() {
            let mut body = Vec::new();
            while i < lines.len() {
                let Some(q) = quote(&lines[i]) else { break };
                body.push(q);
                i += 1;
            }
            blocks.push(Block::Quote { c: parse_inline_with(&body.join(" "), links) });
            continue;
        }
        let is_bullet = bullet(line).is_some();
        let first_ordered = ordered(line);
        if is_bullet || first_ordered.is_some() {
            let start = first_ordered.as_ref().map_or(1, |o| o.0);
            let mut items: Vec<String> = Vec::new();
            while i < lines.len() {
                let cur = &lines[i];
                let b = bullet(cur);
                let o = ordered(cur);
                let same = if is_bullet { b.is_some() } else { o.is_some() };
                if (b.is_some() || o.is_some()) && (same || two_space_indent(cur)) {
                    items.push(js_trim(&b.or(o.map(|o| o.1)).unwrap_or_default()).to_string());
                    i += 1;
                    continue;
                }
                if !js_trim(cur).is_empty() && two_space_indent(cur) && !items.is_empty() {
                    if let Some(last) = items.last_mut() {
                        last.push(' ');
                        last.push_str(js_trim(cur));
                    }
                    i += 1;
                    continue;
                }
                break;
            }
            blocks.push(Block::List { ordered: !is_bullet, start, items: items.iter().map(|x| parse_inline_with(x, links)).collect() });
            continue;
        }
        let mut para = vec![js_trim(line).to_string()];
        i += 1;
        while i < lines.len() && !js_trim(&lines[i]).is_empty() && !starts_block(&lines[i], get(i + 1)) {
            para.push(js_trim(&lines[i]).to_string());
            i += 1;
        }
        blocks.push(Block::P { c: parse_inline_with(&para.join("\n"), links) });
    }
    blocks
}
