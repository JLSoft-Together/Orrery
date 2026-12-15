use super::run_dto::RunLogLine;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CrashFrame {
    pub symbol: String,
    pub file: String,
    pub line: u32,
    pub col: u32,
}

pub struct Row<'a> {
    pub tag: Option<&'a str>,
    pub text: &'a str,
    pub at: f64,
}

fn token(s: &str) -> Option<(&str, &str)> {
    let s = s.trim_start();
    let end = s.find(char::is_whitespace)?;
    Some((&s[..end], &s[end..]))
}

fn threadtime(t: &str) -> Option<(&str, &str)> {
    let (date, r) = token(t)?;
    let (time, r) = token(r)?;
    let (pid, r) = token(r)?;
    let (tid, r) = token(r)?;
    let (lvl, r) = token(r)?;
    let d = date.as_bytes();
    let dig = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let date_ok = d.len() == 5 && d[2] == b'-' && dig(&date[..2]) && dig(&date[3..]);
    let time_ok = time.len() > 9 && time.as_bytes()[2] == b':' && time.as_bytes()[5] == b':' && time.as_bytes()[8] == b'.' && dig(&time[9..]);
    if !(date_ok && time_ok && dig(pid) && dig(tid) && lvl.len() == 1 && "VDIWEF".contains(lvl)) {
        return None;
    }
    let r = r.trim_start();
    let i = r.find(':').filter(|i| *i > 0)?;
    let rest = &r[i + 1..];
    Some((r[..i].trim(), rest.strip_prefix(' ').unwrap_or(rest)))
}

fn brief(t: &str) -> Option<(&str, &str)> {
    let b = t.as_bytes();
    if b.len() < 3 || !b"VDIWEF".contains(&b[0]) || b[1] != b'/' {
        return None;
    }
    let r = &t[2..];
    let end = r.find(|c: char| c.is_whitespace() || c == '(' || c == ':')?;
    if end == 0 {
        return None;
    }
    let mut after = r[end..].trim_start();
    if let Some(p) = after.strip_prefix('(') {
        let p = p.trim_start();
        let n = p.bytes().take_while(u8::is_ascii_digit).count();
        after = p[n..].trim_start().strip_prefix(')').filter(|_| n > 0)?.trim_start();
    }
    let rest = after.strip_prefix(':')?;
    Some((&r[..end], rest.strip_prefix(char::is_whitespace).unwrap_or(rest)))
}

pub fn row_of(l: &RunLogLine) -> Row<'_> {
    if let Some(t) = l.tag.as_deref().filter(|t| !t.is_empty()) {
        return Row { tag: Some(t), text: &l.text, at: l.at };
    }
    let (tag, text) = threadtime(&l.text).or_else(|| brief(&l.text)).map_or((None, l.text.as_str()), |(t, x)| (Some(t), x));
    Row { tag, text, at: l.at }
}

pub fn jvm_frame(text: &str) -> Option<CrashFrame> {
    let r = text.trim_start().strip_prefix("at")?;
    if !r.starts_with(char::is_whitespace) {
        return None;
    }
    let r = r.trim_start();
    let open = r.find('(')?;
    let name = &r[..open];
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || "_$.<>-".contains(c)) {
        return None;
    }
    name.rfind('.').filter(|d| *d > 0 && *d + 1 < name.len())?;
    let inner = &r[open + 1..];
    let inner = &inner[..inner.find(')')?];
    let (file, line) = match inner.split_once(':') {
        Some((f, n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => (f, n.parse().unwrap_or(0)),
        Some(_) => return None,
        None => (inner, 0),
    };
    (!file.contains('(')).then(|| CrashFrame { symbol: name.to_owned(), file: file.trim().to_owned(), line, col: 0 })
}

fn dart_file(uri: &str) -> String {
    if let Some(r) = uri.strip_prefix("package:") {
        return r.split_once('/').map_or(r, |(_, f)| f).to_owned();
    }
    if let Some(r) = uri.strip_prefix("file://") {
        let p = r.trim_start_matches('/');
        let drive = p.as_bytes().get(1) == Some(&b':');
        return if drive { p.to_owned() } else { format!("/{p}") };
    }
    uri.to_owned()
}

pub fn dart_frame(text: &str) -> Option<CrashFrame> {
    let t = text.trim();
    let r = t.strip_prefix('#')?;
    let n = r.bytes().take_while(u8::is_ascii_digit).count();
    let r = r[n..].strip_suffix(')')?;
    if n == 0 || !r.starts_with(char::is_whitespace) {
        return None;
    }
    let open = r.rfind('(')?;
    let (head, mut uri) = (r[..open].trim(), &r[open + 1..]);
    if head.is_empty() || !r[..open].ends_with(char::is_whitespace) || uri.contains(char::is_whitespace) || !["package:", "file://", "dart:"].iter().any(|p| uri.starts_with(p)) {
        return None;
    }
    let mut nums = Vec::new();
    while nums.len() < 2 {
        match uri.rsplit_once(':') {
            Some((h, d)) if !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()) => {
                nums.push(d.parse().unwrap_or(0));
                uri = h;
            }
            _ => break,
        }
    }
    nums.reverse();
    Some(CrashFrame { symbol: head.to_owned(), file: dart_file(uri), line: nums.first().copied().unwrap_or(0), col: nums.get(1).copied().unwrap_or(0) })
}

pub fn split_exception(text: &str) -> (String, String) {
    let t = text.trim();
    if let Some(i) = t.find(':') {
        let p = &t[..i];
        let ok = |c: char| c.is_ascii_alphanumeric() || "_$. ".contains(c);
        if !p.is_empty() && p.chars().count() <= 60 && p.chars().all(ok) && !p.starts_with(' ') {
            let rest = &t[i + 1..];
            return (p.to_owned(), rest.strip_prefix(char::is_whitespace).unwrap_or(rest).trim().to_owned());
        }
    }
    (t.to_owned(), String::new())
}

pub fn after_label<'a>(s: &'a str, label: &str) -> Option<&'a str> {
    s.trim_start().strip_prefix(label).map(str::trim_start)
}

pub fn is_more(s: &str) -> bool {
    let Some(r) = s.trim_start().strip_prefix("... ") else { return false };
    let n = r.bytes().take_while(u8::is_ascii_digit).count();
    n > 0 && r[n..].starts_with(" more")
}

pub fn flutter_text(r: &Row) -> String {
    match r.tag {
        Some(t) if t != "flutter" => format!("{t}: {}", r.text),
        _ => r.text.to_owned(),
    }
}

pub fn is_close_rule(t: &str) -> bool {
    let n = t.chars().take_while(|c| *c == '═').count();
    n >= 20 && t.chars().skip(n).all(char::is_whitespace)
}

pub fn flutter_open(t: &str) -> Option<&str> {
    let r = t.strip_prefix("══╡ EXCEPTION CAUGHT BY ")?;
    r.find(" ╞").filter(|i| *i > 0).map(|i| &r[..i])
}

pub fn unhandled(t: &str) -> Option<&str> {
    let r = &t[t.find("[ERROR:flutter/")?..];
    let r = r[r.find(']')? + 1..].trim_start().strip_prefix("Unhandled Exception:")?;
    Some(r.trim_start())
}

pub fn thrown(t: &str) -> Option<String> {
    let r = t.strip_prefix("The following ")?;
    let p = [r.find(" was thrown"), r.find(" object was thrown")].into_iter().flatten().filter(|p| *p > 0).min()?;
    let ex = &r[..p];
    Some(if ex == "assertion" { "Assertion".into() } else { ex.to_owned() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_threadtime_and_brief() {
        assert_eq!(threadtime("10-29 12:03:41.123 12345 12346 E MyTag  : hello: x"), Some(("MyTag", "hello: x")));
        assert_eq!(threadtime("not a log line"), None);
        assert_eq!(brief("I/flutter (12345): [ERROR] x"), Some(("flutter", "[ERROR] x")));
        assert_eq!(brief("E/Tag: msg"), Some(("Tag", "msg")));
        assert_eq!(brief("X/Tag: msg"), None);
    }

    #[test]
    fn reads_frames() {
        let f = jvm_frame("\tat com.example.shop.cart.CartRepo$load$1.invoke(CartRepo.kt:17)").unwrap();
        assert_eq!((f.symbol.as_str(), f.file.as_str(), f.line), ("com.example.shop.cart.CartRepo$load$1.invoke", "CartRepo.kt", 17));
        assert_eq!(jvm_frame("at Native.method(Native Method)").map(|f| f.line), Some(0));
        assert!(jvm_frame("Caused by: x").is_none());
        let d = dart_frame("#1      loadOrders (package:shop/orders/orders.dart:12:3)").unwrap();
        assert_eq!((d.symbol.as_str(), d.file.as_str(), d.line, d.col), ("loadOrders", "orders/orders.dart", 12, 3));
        let w = dart_frame("#0      main (file:///C:/work/shop/lib/main.dart:7:3)").unwrap();
        assert_eq!(w.file, "C:/work/shop/lib/main.dart");
        assert_eq!(dart_frame("#0 x (dart:async)").map(|f| f.line), Some(0));
        assert!(dart_frame("plain").is_none());
    }

    #[test]
    fn splits_exceptions_and_markers() {
        assert_eq!(split_exception("java.lang.IllegalStateException: cart missing"), ("java.lang.IllegalStateException".into(), "cart missing".into()));
        assert_eq!(split_exception("just text"), ("just text".into(), String::new()));
        assert_eq!(thrown("The following _Exception object was thrown x"), Some("_Exception".into()));
        assert_eq!(thrown("The following assertion was thrown x"), Some("Assertion".into()));
        assert!(is_more("\t... 11 more") && !is_more("... more"));
        assert_eq!(unhandled("[ERROR:flutter/a.cc(1)] Unhandled Exception: Bad: x"), Some("Bad: x"));
    }
}
