use super::{HttpFile, HttpFileRequest, Vars};
use crate::js::{js_space, js_trim};
use crate::js_re::Re;

const METHODS: [&str; 9] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS", "TRACE", "CONNECT"];

struct Block {
    name: Option<String>,
    line: usize,
    method: String,
    url: String,
    headers: Vec<(String, String)>,
    body: String,
}

struct Res {
    request_line: Re,
    bare_url: Re,
    file_var: Re,
    name_tag: Re,
    header: Re,
    trailing_http: Re,
}

fn res() -> Res {
    Res {
        request_line: Re::new(r"^([A-Z]+)\s+(\S.*?)(?:\s+HTTP\/\d(?:\.\d)?)?\s*$", ""),
        bare_url: Re::new(r"^(?:https?:\/\/|\{\{)\S*", ""),
        file_var: Re::new(r"^@([A-Za-z_$][\w.$-]*)\s*=\s*(.*?)\s*$", ""),
        name_tag: Re::new(r"^(?:#|\/\/)\s*@name\s*[=\s]\s*(\S.*?)\s*$", ""),
        header: Re::new(r"^([!#$%&'*+.^_`|~0-9A-Za-z-]+)\s*:\s*(.*?)\s*$", ""),
        trailing_http: Re::new(r"\s+HTTP\/\d(?:\.\d)?\s*$", ""),
    }
}

fn is_comment(l: &str) -> bool {
    let t = l.trim_start_matches(js_space);
    t.starts_with('#') || t.starts_with("//")
}

fn group(m: &[Option<String>], i: usize) -> String {
    m.get(i).cloned().flatten().unwrap_or_default()
}

fn is_handler(l: &str) -> bool {
    if let Some(rest) = l.strip_prefix("<>") {
        return rest.chars().next().is_some_and(js_space);
    }
    match l.strip_prefix('>') {
        Some(rest) => !rest.trim_start_matches(js_space).is_empty(),
        None => false,
    }
}

fn continues(l: &str) -> bool {
    let mut it = l.chars();
    matches!(it.next(), Some(c) if js_space(c)) && it.find(|c| !js_space(*c)).is_some_and(|c| c == '?' || c == '&' || c == '/')
}

fn parse_block(r: &Res, lines: &[&str], from: usize, to: usize, vars: &mut Vars) -> Option<Block> {
    let mut name: Option<String> = None;
    let mut i = from;
    let mut req_line: Option<usize> = None;
    let mut method = "GET".to_string();
    let mut url = String::new();
    while i < to {
        let l = js_trim(lines[i]);
        if l.is_empty() {
            i += 1;
            continue;
        }
        if let Some(tag) = r.name_tag.exec(l) {
            name = Some(group(&tag, 1));
            i += 1;
            continue;
        }
        if is_comment(l) {
            i += 1;
            continue;
        }
        if let Some(v) = r.file_var.exec(l) {
            vars.insert(group(&v, 1), group(&v, 2));
            i += 1;
            continue;
        }
        let rl = r.request_line.exec(l).filter(|m| METHODS.contains(&group(m, 1).as_str()));
        if let Some(m) = rl {
            method = group(&m, 1);
            url = group(&m, 2);
        } else if r.bare_url.is_match(l) {
            url = strip_http(r, l);
        } else {
            return None;
        }
        req_line = Some(i);
        i += 1;
        break;
    }
    let req_line = req_line?;
    while i < to && continues(lines[i]) {
        url.push_str(js_trim(lines[i]));
        i += 1;
    }
    let mut headers: Vec<(String, String)> = Vec::new();
    while i < to {
        let raw = lines[i];
        if js_trim(raw).is_empty() {
            i += 1;
            break;
        }
        if is_comment(raw) {
            i += 1;
            continue;
        }
        match r.header.exec(js_trim(raw)) {
            Some(h) => headers.push((group(&h, 1), group(&h, 2))),
            None => break,
        }
        i += 1;
    }
    let body_lines: &[&str] = if i < to { &lines[i..to] } else { &[] };
    let cut = body_lines.iter().position(|l| is_handler(l)).unwrap_or(body_lines.len());
    let mut kept: Vec<&str> = body_lines[..cut].to_vec();
    while kept.last().is_some_and(|l| js_trim(l).is_empty()) {
        kept.pop();
    }
    Some(Block { name, line: req_line + 1, method, url, headers, body: kept.join("\n") })
}

fn strip_http(r: &Res, l: &str) -> String {
    let t: Vec<char> = l.chars().collect();
    match r.trailing_http.find_all(l).first() {
        Some((start, _)) => t[..*start].iter().collect(),
        None => l.to_string(),
    }
}

pub fn parse_http_file(text: &str) -> HttpFile {
    let r = res();
    let normalized = text.replace("\r\n", "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();
    let mut requests = Vec::new();
    let mut vars = Vars::new();
    let mut i = 0;
    while i < lines.len() {
        let mut name: Option<String> = None;
        let start_line = i + 1;
        if lines[i].starts_with("###") {
            let n = js_trim(lines[i].trim_start_matches('#'));
            name = if n.is_empty() { None } else { Some(n.to_string()) };
            i += 1;
        }
        let mut end = i;
        while end < lines.len() && !lines[end].starts_with("###") {
            end += 1;
        }
        if let Some(b) = parse_block(&r, &lines, i, end, &mut vars) {
            requests.push(HttpFileRequest { name: b.name.or(name), line: b.line, start_line, end_line: end, method: b.method, url: b.url, headers: b.headers, body: b.body });
        }
        i = end;
    }
    HttpFile { requests, vars }
}
