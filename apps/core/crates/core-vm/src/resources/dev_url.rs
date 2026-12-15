use crate::js::js_space;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevUrl {
    pub scheme: String,
    pub hostname: String,
    pub port: u16,
    pub rest: String,
}

impl DevUrl {
    pub fn host(&self) -> String {
        format!("{}:{}", self.hostname, self.port)
    }

    pub fn href(&self) -> String {
        format!("{}://{}:{}{}", self.scheme, self.hostname, self.port, self.rest)
    }
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn starts_ci(chars: &[char], at: usize, lit: &str) -> bool {
    lit.chars().enumerate().all(|(k, l)| chars.get(at + k).is_some_and(|c| c.to_ascii_lowercase() == l))
}

fn run(chars: &[char], at: usize) -> usize {
    chars[at.min(chars.len())..].iter().take_while(|c| c.is_ascii_digit()).count()
}

fn lan_octets(chars: &[char], mut at: usize, count: usize) -> Option<usize> {
    for _ in 0..count {
        if chars.get(at) != Some(&'.') {
            return None;
        }
        let n = run(chars, at + 1);
        if !(1..=3).contains(&n) {
            return None;
        }
        at += 1 + n;
    }
    Some(at)
}

fn host_end(chars: &[char], at: usize) -> Option<usize> {
    for lit in ["localhost", "127.0.0.1", "0.0.0.0", "[::1]", "[::]"] {
        if starts_ci(chars, at, lit) && chars.get(at + lit.chars().count()) == Some(&':') {
            return Some(at + lit.chars().count());
        }
    }
    let end = if starts_ci(chars, at, "10") {
        lan_octets(chars, at + 2, 3)
    } else if starts_ci(chars, at, "192.168") {
        lan_octets(chars, at + 7, 2)
    } else if starts_ci(chars, at, "172.") {
        let second: String = chars.get(at + 4..at + 6)?.iter().collect();
        let ok = matches!(second.as_str(), "16" | "17" | "18" | "19") || (second.starts_with('2') && second.as_bytes()[1].is_ascii_digit()) || matches!(second.as_str(), "30" | "31");
        if ok { lan_octets(chars, at + 6, 2) } else { None }
    } else {
        None
    };
    end.filter(|e| chars.get(*e) == Some(&':'))
}

fn match_at(chars: &[char], at: usize) -> Option<usize> {
    if at > 0 && is_word(chars[at - 1]) {
        return None;
    }
    if !starts_ci(chars, at, "http") {
        return None;
    }
    let mut i = at + 4;
    if chars.get(i).is_some_and(|c| c.eq_ignore_ascii_case(&'s')) {
        i += 1;
    }
    if !(chars.get(i) == Some(&':') && chars.get(i + 1) == Some(&'/') && chars.get(i + 2) == Some(&'/')) {
        return None;
    }
    let mut i = host_end(chars, i + 3)? + 1;
    let n = run(chars, i);
    if n < 2 {
        return None;
    }
    i += n.min(5);
    if chars.get(i) == Some(&'/') {
        i += 1;
        while chars.get(i).is_some_and(|c| !js_space(*c) && !matches!(c, '\'' | '"' | '<' | '>' | ')' | ']' | '}')) {
            i += 1;
        }
    }
    Some(i)
}

pub fn scan_urls(line: &str) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        match match_at(&chars, at) {
            Some(end) => {
                out.push(chars[at..end].iter().collect());
                at = end;
            }
            None => at += 1,
        }
    }
    out
}

fn ipv4(host: &str) -> Option<String> {
    let mut parts = Vec::new();
    for p in host.split('.') {
        let v = if p.len() > 1 && p.starts_with('0') { u32::from_str_radix(p, 8).ok()? } else { p.parse::<u32>().ok()? };
        if v > 255 {
            return None;
        }
        parts.push(v.to_string());
    }
    (parts.len() == 4).then(|| parts.join("."))
}

fn enc(out: &mut String, c: char, set: fn(char) -> bool) {
    if c.is_control() || set(c) || !c.is_ascii() {
        let mut buf = [0u8; 4];
        for b in c.encode_utf8(&mut buf).bytes() {
            out.push_str(&format!("%{b:02X}"));
        }
    } else {
        out.push(c);
    }
}

fn path_set(c: char) -> bool {
    matches!(c, ' ' | '"' | '#' | '<' | '>' | '?' | '`' | '{' | '}')
}

fn query_set(c: char) -> bool {
    matches!(c, ' ' | '"' | '#' | '<' | '>' | '\'')
}

fn frag_set(c: char) -> bool {
    matches!(c, ' ' | '"' | '<' | '>' | '`')
}

fn normalize_path(path: &str) -> String {
    let mut segs: Vec<String> = Vec::new();
    let body = path.strip_prefix('/').unwrap_or(path);
    let parts: Vec<&str> = body.split('/').collect();
    for (i, p) in parts.iter().enumerate() {
        let last = i + 1 == parts.len();
        let lower = p.to_ascii_lowercase();
        let dot = matches!(lower.as_str(), "." | "%2e");
        let dots = matches!(lower.as_str(), ".." | ".%2e" | "%2e." | "%2e%2e");
        if dots {
            segs.pop();
            if last {
                segs.push(String::new());
            }
        } else if dot {
            if last {
                segs.push(String::new());
            }
        } else {
            let mut s = String::new();
            for c in p.chars() {
                enc(&mut s, c, path_set);
            }
            segs.push(s);
        }
    }
    format!("/{}", segs.join("/"))
}

pub fn parse_dev_url(text: &str) -> Option<DevUrl> {
    let (scheme, after) = text.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let after = after.replace('\\', "/");
    let end = after.find(['/', '?', '#']).unwrap_or(after.len());
    let (authority, tail) = after.split_at(end);
    let (host, port) = authority.rsplit_once(':')?;
    let host = host.to_ascii_lowercase();
    let port_val: u32 = port.parse().ok()?;
    if port_val > 65535 || port.is_empty() {
        return None;
    }
    let hostname = if host.starts_with('[') {
        match host.as_str() {
            "[::]" | "[::1]" | "[::0]" => "localhost".to_string(),
            _ => return None,
        }
    } else if host == "localhost" {
        host
    } else if host == "0.0.0.0" {
        "localhost".to_string()
    } else {
        let ip = ipv4(&host)?;
        if ip == "0.0.0.0" { "localhost".to_string() } else { ip }
    };
    let default = if scheme == "http" { 80 } else { 443 };
    let port = if port_val == default { 0 } else { port_val } as u16;
    let (path_q, frag) = match tail.split_once('#') {
        Some((a, b)) => (a, Some(b)),
        None => (tail, None),
    };
    let (path, query) = match path_q.split_once('?') {
        Some((a, b)) => (a, Some(b)),
        None => (path_q, None),
    };
    let mut rest = normalize_path(if path.is_empty() { "/" } else { path });
    if let Some(q) = query {
        rest.push('?');
        q.chars().for_each(|c| enc(&mut rest, c, query_set));
    }
    if let Some(f) = frag {
        rest.push('#');
        f.chars().for_each(|c| enc(&mut rest, c, frag_set));
    }
    Some(DevUrl { scheme, hostname, port, rest })
}

pub fn normalize_dev_url(raw: &str) -> Option<String> {
    let text = raw.trim_end_matches(['.', ',', ';', ':', '!', '?']);
    let u = parse_dev_url(text)?;
    (u.port != 0).then(|| u.href())
}
