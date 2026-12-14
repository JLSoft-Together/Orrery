use serde_json::{json, Value};

pub const TEMPLATES_MAX: usize = 8;
pub const LABEL_MAX: usize = 24;
pub const TEXT_MAX: usize = 200;
pub const ID_MAX: usize = 8;
const PERMISSION_WAITS: [&str; 3] = ["permission prompt", "sandbox request", "worker request"];

#[derive(Clone, Debug, PartialEq)]
pub struct Template {
    pub id: String,
    pub label: String,
    pub text: String,
}

fn id_ok(id: &str) -> bool {
    (1..=ID_MAX).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn ctl(c: char) -> bool {
    let n = c as u32;
    n <= 0x1f || (0x7f..=0x9f).contains(&n) || matches!(n, 0x200b..=0x200f | 0x202a..=0x202e | 0x2066..=0x2069)
}

fn clean_label(s: &str) -> String {
    s.chars().map(|c| if ctl(c) { ' ' } else { c }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn clean_text(s: &str) -> String {
    let flat = s.replace("\r\n", "\n").replace('\r', "\n");
    flat.chars().filter(|c| *c == '\n' || !ctl(*c)).collect::<String>().trim().to_string()
}

fn one(v: &Value) -> Option<Template> {
    let id = v.get("id")?.as_str().filter(|i| id_ok(i))?;
    let label = clean_label(v.get("label")?.as_str()?);
    let text = clean_text(v.get("text")?.as_str()?);
    let fits = |s: &str, max: usize| (1..=max).contains(&s.chars().count());
    (fits(&label, LABEL_MAX) && fits(&text, TEXT_MAX)).then(|| Template { id: id.into(), label, text })
}

pub fn read_templates(v: &Value) -> Vec<Template> {
    let mut out: Vec<Template> = Vec::new();
    for t in v.as_array().map(Vec::as_slice).unwrap_or_default().iter().filter_map(one) {
        if out.len() < TEMPLATES_MAX && !out.iter().any(|o| o.id == t.id) {
            out.push(t);
        }
    }
    out
}

pub fn sanitize_templates(v: &Value) -> Option<Vec<Template>> {
    let list = v.as_array()?;
    if list.len() > TEMPLATES_MAX {
        return None;
    }
    let read = read_templates(v);
    (read.len() == list.len()).then_some(read)
}

pub fn templates_value(list: &[Template]) -> Value {
    Value::Array(list.iter().map(|t| json!({"id": t.id, "label": t.label, "text": t.text})).collect())
}

pub fn offers(e: &Value) -> bool {
    let menu = e["ask"].is_object() && e["ask"]["options"].as_array().is_some_and(|o| !o.is_empty());
    match e["reason"].as_str() {
        Some("question") => !menu && e["since"].as_f64().is_some(),
        Some("waiting") => e["since"].as_f64().is_some(),
        _ => false,
    }
}

pub fn still_waiting(row: &Value, since: f64) -> bool {
    let wait = row["waitingFor"].as_str().unwrap_or("").trim().to_lowercase();
    row["status"] == "waiting" && row["since"].as_f64() == Some(since) && !PERMISSION_WAITS.contains(&wait.as_str())
}

pub fn rows(list: &[(String, String)]) -> Vec<super::html::Row> {
    list.chunks(2).map(|pair| pair.iter().map(|(key, label)| super::html::cell_t("tp", key, label)).collect()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_valid_templates_and_caps_the_list() {
        let raw = json!([
            {"id": "a1", "label": " Yes\ngo ", "text": "  go on\r\nplease \u{7}"},
            {"id": "a1", "label": "dup", "text": "x"},
            {"id": "bad id", "label": "L", "text": "x"},
            {"id": "b", "label": "", "text": "x"},
            {"id": "c", "label": "L", "text": "x".repeat(TEXT_MAX + 1)},
            {"id": "d", "label": "x".repeat(LABEL_MAX + 1), "text": "x"},
            {"id": "e", "label": "Ok", "text": "y".repeat(TEXT_MAX)}
        ]);
        let list = read_templates(&raw);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0], Template { id: "a1".into(), label: "Yes go".into(), text: "go on\nplease".into() });
        assert_eq!(list[1].text.chars().count(), TEXT_MAX);
        let many: Vec<Value> = (0..12).map(|i| json!({"id": format!("t{i}"), "label": "L", "text": "x"})).collect();
        assert_eq!(read_templates(&Value::Array(many.clone())).len(), TEMPLATES_MAX);
        assert!(sanitize_templates(&Value::Array(many)).is_none());
        assert!(sanitize_templates(&raw).is_none());
        let ok = json!([{"id": "a", "label": "A", "text": "aa"}]);
        assert_eq!(templates_value(&sanitize_templates(&ok).unwrap()), ok);
        assert_eq!(sanitize_templates(&json!([])), Some(vec![]));
        assert!(read_templates(&json!("x")).is_empty());
    }

    #[test]
    fn offers_on_free_questions_and_waits_only() {
        assert!(offers(&json!({"reason": "question", "since": 5})));
        assert!(offers(&json!({"reason": "waiting", "since": 5})));
        assert!(!offers(&json!({"reason": "question"})));
        assert!(!offers(&json!({"reason": "question", "since": 5, "ask": {"options": ["a", "b"]}})));
        assert!(!offers(&json!({"reason": "permission", "since": 5})));
        assert!(!offers(&json!({"reason": "done", "since": 5})));
    }

    #[test]
    fn a_tap_holds_only_for_the_same_wait() {
        let row = json!({"status": "waiting", "since": 100.0, "waitingFor": "input needed"});
        assert!(still_waiting(&row, 100.0));
        assert!(!still_waiting(&row, 99.0));
        assert!(!still_waiting(&json!({"status": "working", "since": 100.0}), 100.0));
        assert!(!still_waiting(&json!({"status": "waiting", "since": 100.0, "waitingFor": "Permission prompt"}), 100.0));
        assert!(still_waiting(&json!({"status": "waiting", "since": 100}), 100.0));
    }

    #[test]
    fn buttons_fit_telegram_callback_data() {
        let r = rows(&[("abcdef012345".into(), "Yes".into()), ("abcdef012346".into(), "No".into()), ("abcdef012347".into(), "Later".into())]);
        assert_eq!(r.len(), 2);
        let m = super::super::html::markup(true, &r);
        for b in m["inline_keyboard"].as_array().unwrap().iter().flat_map(|row| row.as_array().unwrap().clone()) {
            assert!(b["callback_data"].as_str().unwrap().len() <= 64);
            assert!(b["callback_data"].as_str().unwrap().starts_with("tp:"));
        }
        assert_eq!(m["inline_keyboard"][0][0]["text"], "✉ Yes");
    }
}
