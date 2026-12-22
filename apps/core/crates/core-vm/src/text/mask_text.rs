use crate::js::js_space;

pub const MASK: &str = "•••";

fn user_char(c: char, allow_backslash: bool) -> bool {
    !(js_space(c) || matches!(c, '/' | '"' | '\'' | '<' | '>' | '|' | ':' | '*' | '?') || (!allow_backslash && c == '\\'))
}

fn word_ci(t: &[char], at: usize, w: &str) -> bool {
    let n = w.chars().count();
    at + n <= t.len() && t[at..at + n].iter().zip(w.chars()).all(|(a, b)| a.is_ascii() && a.eq_ignore_ascii_case(&b))
}

fn word_cs(t: &[char], at: usize, w: &str) -> bool {
    let n = w.chars().count();
    at + n <= t.len() && t[at..at + n].iter().zip(w.chars()).all(|(a, b)| *a == b)
}

fn seps(t: &[char], at: usize) -> usize {
    t[at.min(t.len())..].iter().take_while(|c| **c == '/' || **c == '\\').count()
}

fn user_end(t: &[char], at: usize, allow_backslash: bool) -> Option<usize> {
    let n = t[at.min(t.len())..].iter().take_while(|c| user_char(**c, allow_backslash)).count();
    (n > 0).then_some(at + n)
}

fn replace_users(text: &str, head_at: impl Fn(&[char], usize) -> Option<(usize, bool)>) -> String {
    let t: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < t.len() {
        if let Some((user, bs)) = head_at(&t, i) {
            if let Some(end) = user_end(&t, user, bs) {
                out.extend(&t[i..user]);
                out.push_str(MASK);
                i = end;
                continue;
            }
        }
        out.push(t[i]);
        i += 1;
    }
    out
}

fn win_head(t: &[char], i: usize) -> Option<(usize, bool)> {
    if !(t[i].is_ascii_alphabetic() && t.get(i + 1) == Some(&':')) {
        return None;
    }
    let a = seps(t, i + 2);
    if a == 0 || !word_ci(t, i + 2 + a, "users") {
        return None;
    }
    let at = i + 2 + a + 5;
    let b = seps(t, at);
    (b > 0).then_some((at + b, false))
}

fn wsl_head(t: &[char], i: usize) -> Option<(usize, bool)> {
    let ok = word_ci(t, i, "/mnt/") && t.get(i + 5).is_some_and(char::is_ascii_alphabetic) && word_ci(t, i + 6, "/users/");
    ok.then_some((i + 13, true))
}

fn unix_path(t: &[char], at: usize) -> Option<usize> {
    if word_cs(t, at, "/Users/") {
        Some(at + 7)
    } else if word_cs(t, at, "/home/") {
        Some(at + 6)
    } else {
        None
    }
}

fn unix_head(t: &[char], i: usize) -> Option<(usize, bool)> {
    if i == 0 {
        if let Some(u) = unix_path(t, 0).filter(|&u| user_end(t, u, false).is_some()) {
            return Some((u, false));
        }
    }
    let c = t[i];
    if c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-' {
        return None;
    }
    unix_path(t, i + 1).map(|u| (u, false))
}

pub fn mask_user_path(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let a = replace_users(text, win_head);
    let b = replace_users(&a, wsl_head);
    replace_users(&b, unix_head)
}

fn local_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '%' | '+' | '-')
}

fn label_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-'
}

fn domain_end(t: &[char], at: usize) -> Option<usize> {
    let run = |from: usize| t[from.min(t.len())..].iter().take_while(|c| label_char(**c)).count();
    let first = run(at);
    if first == 0 {
        return None;
    }
    let mut j = at + first;
    let mut parts = 0;
    while t.get(j) == Some(&'.') {
        let n = run(j + 1);
        if n == 0 {
            break;
        }
        j += 1 + n;
        parts += 1;
    }
    (parts > 0).then_some(j)
}

pub fn mask_email(text: &str) -> String {
    if !text.contains('@') {
        return text.to_string();
    }
    let t: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < t.len() {
        if local_char(t[i]) {
            let at = i + t[i..].iter().take_while(|c| local_char(**c)).count();
            if t.get(at) == Some(&'@') {
                if let Some(end) = domain_end(&t, at + 1) {
                    let local: String = t[i..at].iter().collect();
                    if matches!(local.to_lowercase().as_str(), "git" | "ssh") {
                        out.extend(&t[i..end]);
                    } else {
                        out.push_str(MASK);
                        out.push('@');
                        out.push_str(MASK);
                    }
                    i = end;
                    continue;
                }
            }
            out.extend(&t[i..at]);
            i = at;
            continue;
        }
        out.push(t[i]);
        i += 1;
    }
    out
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn gh_end(t: &[char], i: usize) -> Option<usize> {
    if i > 0 && is_word(t[i - 1]) {
        return None;
    }
    if word_cs(t, i, "gh") && t.get(i + 2).is_some_and(|c| "pousr".contains(*c)) && t.get(i + 3) == Some(&'_') {
        let n = t[i + 4..].iter().take_while(|c| c.is_ascii_alphanumeric()).count();
        let next_ok = t.get(i + 4 + n).is_none_or(|c| !is_word(*c));
        return (n >= 20 && next_ok).then_some(i + 4 + n);
    }
    if word_cs(t, i, "github_pat_") {
        let n = t[i + 11..].iter().take_while(|c| is_word(**c)).count();
        return (n >= 20).then_some(i + 11 + n);
    }
    None
}

pub fn mask_token(text: &str) -> String {
    let t: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < t.len() {
        if let Some(end) = gh_end(&t, i) {
            out.push_str(MASK);
            i = end;
            continue;
        }
        out.push(t[i]);
        i += 1;
    }
    out
}

pub fn mask_text(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    mask_token(&mask_email(&mask_user_path(text)))
}

fn key_end(t: &[char], i: usize) -> Option<usize> {
    if i > 0 && is_word(t[i - 1]) {
        return None;
    }
    let run = |from: usize, ok: fn(char) -> bool| t[from..].iter().take_while(|c| ok(**c)).count();
    let dashed = |c: char| is_word(c) || c == '-';
    let (head, body, min): (usize, fn(char) -> bool, usize) = if word_cs(t, i, "sk-") {
        (3, dashed, 20)
    } else if word_cs(t, i, "AIza") {
        (4, dashed, 35)
    } else if word_cs(t, i, "AKIA") {
        (4, |c| c.is_ascii_uppercase() || c.is_ascii_digit(), 16)
    } else if word_cs(t, i, "xox") && t.get(i + 3).is_some_and(|c| "abprs".contains(*c)) && t.get(i + 4) == Some(&'-') {
        (5, dashed, 10)
    } else {
        return None;
    };
    let n = run(i + head, body);
    (n >= min).then_some(i + head + n)
}

pub fn mask_shared(text: &str) -> String {
    let t: Vec<char> = mask_text(text).chars().collect();
    let mut out = String::with_capacity(t.len());
    let mut i = 0;
    while i < t.len() {
        if let Some(end) = key_end(&t, i) {
            out.push_str(MASK);
            i = end;
        } else {
            out.push(t[i]);
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sharing_hides_api_keys_and_keeps_plain_words() {
        let long = "a1B2".repeat(10);
        for key in [format!("sk-ant-api03-{long}"), format!("sk-proj_{long}"), format!("AIza{}", &long[..35]), "AKIAABCDEFGH12345678".to_string(), format!("xoxb-{long}")] {
            assert_eq!(mask_shared(&format!("key={key} end")), format!("key={MASK} end"));
        }
        for plain in ["task-notification-is-a-long-word-here", "sk-short", "AKIA", "risk-management-is-not-a-secret-key"] {
            assert_eq!(mask_shared(plain), plain);
        }
        assert_eq!(mask_shared("/Users/jane/x"), format!("/Users/{MASK}/x"));
    }
}
