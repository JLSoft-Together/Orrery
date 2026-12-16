use super::*;

pub(super) fn unquote(s: &str) -> Option<String> {
    let mut chars = s.strip_prefix('"')?.chars();
    let mut out = String::new();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some(n) => out.push(n),
                None => {
                    out.push('\\');
                }
            },
            '"' => return Some(out),
            _ => out.push(c),
        }
    }
    None
}

pub(super) fn name_end(line: &[char]) -> Option<usize> {
    let mut i = 1;
    while i < line.len() {
        if line[i] == '\\' {
            i += 2;
            continue;
        }
        if line[i] == '"' {
            return Some(i);
        }
        i += 1;
    }
    None
}

pub(super) fn hex_bytes(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for p in s.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        if p.len() > 2 || !p.bytes().all(|b| b.is_ascii_hexdigit()) {
            break;
        }
        out.push(u8::from_str_radix(p, 16).unwrap_or(0));
    }
    out
}

pub(super) fn utf16(buf: &[u8]) -> String {
    let units: Vec<u16> = buf.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
    String::from_utf16_lossy(&units)
}

pub fn parse_reg_value(raw: &str) -> Option<RegValue> {
    if raw.starts_with('"') {
        return unquote(raw).map(RegValue::Str);
    }
    if let Some(d) = raw.get(..6).filter(|p| p.eq_ignore_ascii_case("dword:")).map(|_| &raw[6..]) {
        if (1..=8).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_hexdigit()) {
            return u32::from_str_radix(d, 16).ok().map(|n| RegValue::Num(n as f64));
        }
        return None;
    }
    let lower = raw.to_lowercase();
    if !lower.starts_with("hex") {
        return None;
    }
    let rest = &raw[3..];
    let (ty, data) = if let Some(r) = rest.strip_prefix('(') {
        let close = r.find(')')?;
        let ty = &r[..close];
        if ty.is_empty() || !ty.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        (ty.to_lowercase(), r[close + 1..].strip_prefix(':')?)
    } else {
        ("3".to_owned(), rest.strip_prefix(':')?)
    };
    let buf = hex_bytes(data);
    match ty.as_str() {
        "1" | "2" => Some(RegValue::Str(utf16(&buf).trim_end_matches('\0').to_owned())),
        "7" => Some(RegValue::Multi(utf16(&buf).split('\0').filter(|s| !s.is_empty()).map(str::to_owned).collect())),
        "b" if buf.len() >= 8 => Some(RegValue::Num(u64::from_le_bytes(buf[..8].try_into().ok()?) as f64)),
        "4" if buf.len() >= 4 => Some(RegValue::Num(u32::from_le_bytes(buf[..4].try_into().ok()?) as f64)),
        _ => None,
    }
}

pub fn parse_reg_export(text: &str) -> Vec<RegKey> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let lines: Vec<&str> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    let mut keys: Vec<RegKey> = Vec::new();
    let mut cur: Option<usize> = None;
    let mut i = 0;
    while i < lines.len() {
        let mut line = lines[i].to_owned();
        while line.ends_with(",\\") && i + 1 < lines.len() {
            line.pop();
            i += 1;
            line.push_str(lines[i].trim());
        }
        i += 1;
        if line.starts_with('[') && line.ends_with(']') {
            let key = &line[1..line.len() - 1];
            cur = if key.starts_with('-') {
                None
            } else {
                keys.push(RegKey { key: key.to_owned(), values: HashMap::new() });
                Some(keys.len() - 1)
            };
            continue;
        }
        let Some(ci) = cur else { continue };
        if line.is_empty() {
            continue;
        }
        let (name, rest) = if let Some(r) = line.strip_prefix("@=") {
            (String::new(), r.to_owned())
        } else if line.starts_with('"') {
            let chars: Vec<char> = line.chars().collect();
            let Some(end) = name_end(&chars) else { continue };
            if chars.get(end + 1) != Some(&'=') {
                continue;
            }
            let quoted: String = chars[..=end].iter().collect();
            (unquote(&quoted).unwrap_or_default(), chars[end + 2..].iter().collect())
        } else {
            continue;
        };
        if let Some(v) = parse_reg_value(&rest) {
            keys[ci].values.insert(name.to_lowercase(), v);
        }
    }
    keys
}

pub(super) fn s(v: Option<&RegValue>) -> Option<String> {
    match v {
        Some(RegValue::Str(t)) if !t.trim().is_empty() => Some(t.trim().to_owned()),
        _ => None,
    }
}

pub(super) fn n(v: Option<&RegValue>) -> Option<f64> {
    match v {
        Some(RegValue::Num(x)) if x.is_finite() => Some(*x),
        Some(RegValue::Str(t)) if !t.trim().is_empty() && t.trim().bytes().all(|b| b.is_ascii_digit()) => t.trim().parse().ok(),
        _ => None,
    }
}

pub fn expand_env(text: &str, env: &HashMap<String, String>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) if end > 0 && after[..end].chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '(' | ')')) => {
                let name = &after[..end];
                match env.get(&name.to_lowercase()) {
                    Some(v) => out.push_str(v),
                    None => out.push_str(&rest[start..start + end + 2]),
                }
                rest = &after[end + 1..];
            }
            _ => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

pub fn env_map() -> HashMap<String, String> {
    std::env::vars_os().filter_map(|(k, v)| Some((k.into_string().ok()?.to_lowercase(), v.into_string().ok()?))).collect()
}
