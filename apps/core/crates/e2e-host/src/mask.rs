use serde_json::Value;

const MASK: &str = "[masked]";
const PREFIXES: [&str; 11] = ["sk-", "ghp_", "gho_", "ghs_", "github_pat_", "xoxb-", "xoxp-", "AKIA", "eyJ", "glpat-", "AIza"];
const KEY_HINTS: [&str; 6] = ["SECRET", "TOKEN", "PASSWORD", "PASSWD", "API_KEY", "APIKEY"];
const MIN_TAIL: usize = 8;

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '=' | '+' | '/')
}

fn secret_word(word: &str) -> bool {
    PREFIXES.iter().any(|p| word.strip_prefix(p).is_some_and(|rest| rest.len() >= MIN_TAIL))
}

fn assignment(word: &str) -> Option<String> {
    let (key, value) = word.split_once('=')?;
    let upper = key.to_ascii_uppercase();
    if !value.is_empty() && KEY_HINTS.iter().any(|h| upper.contains(h)) {
        return Some(format!("{key}={MASK}"));
    }
    None
}

pub fn mask_str(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut word = String::new();
    let mut after_bearer = false;
    let flush = |word: &mut String, out: &mut String, after_bearer: &mut bool| {
        if word.is_empty() {
            return;
        }
        if *after_bearer || secret_word(word) {
            out.push_str(MASK);
        } else if let Some(m) = assignment(word) {
            out.push_str(&m);
        } else {
            out.push_str(word);
        }
        *after_bearer = word.eq_ignore_ascii_case("bearer");
        word.clear();
    };
    for c in input.chars() {
        if is_word(c) {
            word.push(c);
        } else {
            flush(&mut word, &mut out, &mut after_bearer);
            if !c.is_whitespace() {
                after_bearer = false;
            }
            out.push(c);
        }
    }
    flush(&mut word, &mut out, &mut after_bearer);
    out
}

pub fn mask_value(value: &mut Value) {
    match value {
        Value::String(s) => {
            let masked = mask_str(s);
            if masked != *s {
                *s = masked;
            }
        }
        Value::Array(items) => items.iter_mut().for_each(mask_value),
        Value::Object(map) => map.values_mut().for_each(mask_value),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_token_shapes_and_keeps_plain_text() {
        assert_eq!(mask_str("key sk-abcdef123456 end"), "key [masked] end");
        assert_eq!(mask_str("ghp_0123456789abcdef"), "[masked]");
        assert_eq!(mask_str("Authorization: Bearer abc.def.ghi"), "Authorization: Bearer [masked]");
        assert_eq!(mask_str("API_TOKEN=hunter2 PATH=/usr/bin"), "API_TOKEN=[masked] PATH=/usr/bin");
        assert_eq!(mask_str("task-list sk-short"), "task-list sk-short");
        assert_eq!(mask_str("Mở phiên s-42"), "Mở phiên s-42");
    }

    #[test]
    fn masks_nested_json_values_not_keys() {
        let mut v = serde_json::json!({"sk-abcdef123456": ["x sk-abcdef123456"], "n": 1});
        mask_value(&mut v);
        assert_eq!(v, serde_json::json!({"sk-abcdef123456": ["x [masked]"], "n": 1}));
    }
}
