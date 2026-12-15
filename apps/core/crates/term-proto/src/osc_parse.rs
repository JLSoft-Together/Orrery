use crate::osc::{Mark, COMMAND_MAX};

pub fn parse_osc(body: &str) -> Option<Mark> {
    if let Some(rest) = body.strip_prefix("633;") {
        return parse_shell_integration(rest, true);
    }
    if let Some(rest) = body.strip_prefix("133;") {
        return parse_shell_integration(rest, false);
    }
    if let Some(rest) = body.strip_prefix("7;") {
        return parse_osc7(rest).map(Mark::WorkingDir);
    }
    if let Some(rest) = body.strip_prefix("9;9;") {
        return parse_osc9_cwd(rest).map(Mark::WorkingDir);
    }
    if let Some(rest) = body.strip_prefix("8;") {
        return parse_osc8(rest);
    }
    if let Some(rest) = body.strip_prefix("52;") {
        return parse_osc52(rest);
    }
    None
}

fn parse_shell_integration(rest: &str, vscode: bool) -> Option<Mark> {
    let (code, arg) = match rest.split_once(';') {
        Some((c, a)) => (c, Some(a)),
        None => (rest, None),
    };
    match code {
        "A" => Some(Mark::PromptStart),
        "B" => Some(Mark::CommandStart),
        "C" => Some(Mark::Executed),
        "D" => Some(Mark::Finished(arg.and_then(exit_code))),
        "E" => {
            let raw = arg.unwrap_or("");
            let mut parts = raw.split(';');
            let cmd = parts.next().unwrap_or("");
            let nonce = parts.next().map(str::to_owned);
            Some(Mark::CommandLine { command: unescape(cmd).chars().take(COMMAND_MAX).collect(), nonce })
        }
        "P" if vscode => arg?.strip_prefix("Cwd=").map(|v| Mark::Cwd(unescape(v))),
        _ => None,
    }
}

fn is_absolute(p: &str) -> bool {
    let b = p.as_bytes();
    p.starts_with('/') || (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/'))
}

pub fn parse_osc7(data: &str) -> Option<String> {
    let head = data.get(..7)?;
    if !head.eq_ignore_ascii_case("file://") {
        return None;
    }
    let after = &data[7..];
    let path = &after[after.find('/')?..];
    let mut p = percent_decode(path);
    let b = p.as_bytes();
    if b.len() >= 4 && b[0] == b'/' && b[1].is_ascii_alphabetic() && b[2] == b':' && (b[3] == b'\\' || b[3] == b'/') {
        p.remove(0);
    }
    (!p.is_empty() && is_absolute(&p) && !p.contains('\0')).then_some(p)
}

pub fn parse_osc9_cwd(data: &str) -> Option<String> {
    let mut p = data.trim();
    if p.len() >= 2 && p.starts_with('"') && p.ends_with('"') {
        p = &p[1..p.len() - 1];
    }
    (!p.is_empty() && is_absolute(p) && !p.contains('\0') && !p.contains(['\r', '\n'])).then(|| p.to_owned())
}

fn parse_osc8(rest: &str) -> Option<Mark> {
    let (params, uri) = rest.split_once(';')?;
    let id = params.split(':').find_map(|kv| kv.strip_prefix("id=")).filter(|v| !v.is_empty()).map(str::to_owned);
    let uri = Some(uri).filter(|u| !u.is_empty()).map(str::to_owned);
    Some(Mark::Hyperlink { id, uri })
}

fn parse_osc52(rest: &str) -> Option<Mark> {
    let (selection, data) = rest.split_once(';')?;
    if data.is_empty() || data == "?" {
        return None;
    }
    Some(Mark::Clipboard { selection: selection.to_owned(), data: data.to_owned() })
}

fn percent_decode(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            if let Some(v) = b.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn exit_code(arg: &str) -> Option<i64> {
    let first = arg;
    let digits = first.strip_prefix('-').unwrap_or(first);
    if digits.is_empty() || digits.len() > 10 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    first.parse().ok()
}

pub fn unescape(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' {
            if b.get(i + 1) == Some(&b'\\') {
                out.push('\\');
                i += 2;
                continue;
            }
            if b.get(i + 1) == Some(&b'x') {
                if let Some(v) = b.get(i + 2..i + 4).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                    out.push(char::from(v));
                    i += 4;
                    continue;
                }
            }
        }
        let ch = text[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_codes_are_numbers_or_none() {
        assert_eq!(parse_osc("633;D"), Some(Mark::Finished(None)));
        assert_eq!(parse_osc("633;D;-1"), Some(Mark::Finished(Some(-1))));
        assert_eq!(parse_osc("133;D;1"), Some(Mark::Finished(Some(1))));
        assert_eq!(parse_osc("133;D;1;aid=9"), Some(Mark::Finished(None)));
        assert_eq!(parse_osc("633;D;x"), Some(Mark::Finished(None)));
        assert_eq!(parse_osc("633;D;99999999999"), Some(Mark::Finished(None)));
        assert_eq!(parse_osc("633;D;0;x"), Some(Mark::Finished(None)));
        assert_eq!(parse_osc("633;Q"), None);
    }

    #[test]
    fn command_line_nonce_is_second_field_only() {
        assert_eq!(
            parse_osc("633;E;a;b;c"),
            Some(Mark::CommandLine { command: "a".into(), nonce: Some("b".into()) })
        );
        assert_eq!(parse_osc("633;E;ls"), Some(Mark::CommandLine { command: "ls".into(), nonce: None }));
        assert_eq!(parse_osc("633;E"), Some(Mark::CommandLine { command: String::new(), nonce: None }));
    }

    #[test]
    fn osc133_command_line_is_read_like_633() {
        assert_eq!(parse_osc("133;E;ls"), Some(Mark::CommandLine { command: "ls".into(), nonce: None }));
        assert_eq!(
            parse_osc("133;E;a;b;c"),
            Some(Mark::CommandLine { command: "a".into(), nonce: Some("b".into()) })
        );
    }

    #[test]
    fn unescape_high_bytes_become_code_points() {
        assert_eq!(unescape("\\xe9"), "\u{e9}");
        assert_eq!(unescape("a\\x80b\\xff"), "a\u{80}b\u{ff}");
        assert_eq!(unescape("h\u{e9}\\x41"), "h\u{e9}A");
    }

    #[test]
    fn values_are_unescaped_like_vscode() {
        assert_eq!(unescape("a\\x3bb\\x0ac\\\\d\\xZZ"), "a;b\nc\\d\\xZZ");
        assert_eq!(parse_osc("633;P;Cwd=/home/u/my\\x20dir"), Some(Mark::Cwd("/home/u/my dir".into())));
        assert_eq!(parse_osc("633;P;Other=1"), None);
    }

    #[test]
    fn osc7_matches_the_web_parser() {
        assert_eq!(parse_osc7("file://mac.local/Users/me/My%20App").as_deref(), Some("/Users/me/My App"));
        assert_eq!(parse_osc7("file:///home/me/app").as_deref(), Some("/home/me/app"));
        assert_eq!(parse_osc7("file://box/Users/me/Application Support/ccm").as_deref(), Some("/Users/me/Application Support/ccm"));
        assert_eq!(parse_osc7("file:///C:/work/app").as_deref(), Some("C:/work/app"));
        assert_eq!(parse_osc7("file://h/tmp/100%").as_deref(), Some("/tmp/100%"));
        assert_eq!(parse_osc7("http://evil/x"), None);
        assert_eq!(parse_osc7("file://host"), None);
        assert_eq!(parse_osc7("relative/path"), None);
        assert_eq!(parse_osc7("file://h/a%00b"), None);
    }

    #[test]
    fn osc9_9_matches_the_web_parser() {
        assert_eq!(parse_osc9_cwd("\"C:\\Users\\me\\My App\"").as_deref(), Some("C:\\Users\\me\\My App"));
        assert_eq!(parse_osc9_cwd("D:\\work").as_deref(), Some("D:\\work"));
        assert_eq!(parse_osc9_cwd("\"relative\""), None);
        assert_eq!(parse_osc9_cwd("\"C:\\a\nb\""), None);
        assert_eq!(parse_osc("9;4;1;50"), None);
        assert_eq!(parse_osc("9;Build finished"), None);
    }

    #[test]
    fn osc8_reads_id_and_uri() {
        assert_eq!(parse_osc("8;;https://a"), Some(Mark::Hyperlink { id: None, uri: Some("https://a".into()) }));
        assert_eq!(parse_osc("8;foo=1:id=x;file:///t"), Some(Mark::Hyperlink { id: Some("x".into()), uri: Some("file:///t".into()) }));
        assert_eq!(parse_osc("8;;"), Some(Mark::Hyperlink { id: None, uri: None }));
        assert_eq!(parse_osc("8;broken"), None);
    }

    #[test]
    fn osc52_ignores_empty_and_read_requests() {
        assert_eq!(parse_osc("52;c;QQ=="), Some(Mark::Clipboard { selection: "c".into(), data: "QQ==".into() }));
        assert_eq!(parse_osc("52;c;?"), None);
        assert_eq!(parse_osc("52;c;"), None);
        assert_eq!(parse_osc("52;c"), None);
    }
}
