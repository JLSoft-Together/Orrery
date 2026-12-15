fn parse_ipv4_number(part: &str) -> Option<u64> {
    if part.is_empty() {
        return None;
    }
    let (digits, radix) = if let Some(h) = part.strip_prefix("0x").or_else(|| part.strip_prefix("0X")) {
        (h, 16)
    } else if part.len() > 1 && part.starts_with('0') {
        (&part[1..], 8)
    } else {
        (part, 10)
    };
    if digits.is_empty() {
        return Some(0);
    }
    u64::from_str_radix(digits, radix).ok()
}

fn ends_in_number(host: &str) -> bool {
    let mut parts: Vec<&str> = host.split('.').collect();
    if parts.last() == Some(&"") {
        if parts.len() == 1 {
            return false;
        }
        parts.pop();
    }
    let last = parts.last().copied().unwrap_or("");
    (!last.is_empty() && last.bytes().all(|b| b.is_ascii_digit())) || parse_ipv4_number(last).is_some()
}

fn ipv4_ok(host: &str) -> bool {
    let mut parts: Vec<&str> = host.split('.').collect();
    if parts.last() == Some(&"") && parts.len() > 1 {
        parts.pop();
    }
    if parts.len() > 4 {
        return false;
    }
    let Some(nums) = parts.iter().map(|p| parse_ipv4_number(p)).collect::<Option<Vec<u64>>>() else { return false };
    let (last, head) = nums.split_last().expect("one part");
    head.iter().all(|n| *n <= 255) && *last < 256u64.pow(5 - nums.len() as u32)
}

fn dotted_decimal(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    parts.len() == 4 && parts.iter().all(|p| !p.is_empty() && p.len() <= 3 && p.bytes().all(|b| b.is_ascii_digit()) && (p.len() == 1 || !p.starts_with('0')) && p.parse::<u32>().is_ok_and(|n| n <= 255))
}

fn v6_groups(t: &str, allow_v4: bool) -> Option<usize> {
    if t.is_empty() {
        return Some(0);
    }
    let parts: Vec<&str> = t.split(':').collect();
    let mut count = 0;
    for (i, p) in parts.iter().enumerate() {
        if p.contains('.') {
            if !allow_v4 || i + 1 != parts.len() || !dotted_decimal(p) {
                return None;
            }
            count += 2;
        } else if (1..=4).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_hexdigit()) {
            count += 1;
        } else {
            return None;
        }
    }
    Some(count)
}

fn ipv6_ok(s: &str) -> bool {
    match s.find("::") {
        None => v6_groups(s, true) == Some(8),
        Some(i) => {
            let (left, right) = (&s[..i], &s[i + 2..]);
            match (v6_groups(left, false), v6_groups(right, true)) {
                (Some(a), Some(b)) => a + b <= 7,
                _ => false,
            }
        }
    }
}

fn percent_decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() && b[i + 1].is_ascii_hexdigit() && b[i + 2].is_ascii_hexdigit() {
            out.push(u8::from_str_radix(&s[i + 1..i + 3], 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn domain_ok(host: &str) -> bool {
    if host.is_empty() {
        return false;
    }
    let Some(decoded) = percent_decode(host) else { return false };
    if decoded.is_empty() || decoded.chars().any(|c| c.is_control() || matches!(c, ' ' | '#' | '%' | '/' | ':' | '<' | '>' | '?' | '@' | '[' | '\\' | ']' | '^' | '|' | '\u{7f}')) {
        return false;
    }
    let lower = decoded.to_lowercase();
    if lower.split('.').any(|l| l == "xn--") {
        return false;
    }
    !ends_in_number(&lower) || ipv4_ok(&lower)
}

fn port_ok(port: &str) -> bool {
    let digits = port.trim_start_matches('0');
    port.bytes().all(|b| b.is_ascii_digit()) && digits.parse::<u32>().map_or(digits.is_empty(), |n| n <= 65_535)
}

pub(crate) fn https_authority_ok(rest: &str) -> bool {
    let rest = rest.trim_start_matches(['/', '\\']);
    let end = rest.find(['/', '\\', '?', '#']).unwrap_or(rest.len());
    let auth = &rest[..end];
    let host_port = match auth.rfind('@') {
        Some(i) => {
            let userinfo = &auth[..i];
            if !userinfo.is_empty() && userinfo != ":" {
                return false;
            }
            &auth[i + 1..]
        }
        None => auth,
    };
    if let Some(inner) = host_port.strip_prefix('[') {
        let Some(close) = inner.find(']') else { return false };
        let after = &inner[close + 1..];
        let port = match after.strip_prefix(':') {
            Some(p) => p,
            None if after.is_empty() => "",
            None => return false,
        };
        return ipv6_ok(&inner[..close]) && port_ok(port);
    }
    let (host, port) = host_port.split_once(':').unwrap_or((host_port, ""));
    domain_ok(host) && port_ok(port)
}
