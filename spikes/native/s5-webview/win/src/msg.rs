use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct Msg {
    pub kind: String,
    pub body: Value,
}

impl Msg {
    pub fn parse(raw: &str) -> Option<Msg> {
        let body: Value = serde_json::from_str(raw).ok()?;
        let kind = body.get("k")?.as_str()?.to_string();
        Some(Msg { kind, body })
    }

    pub fn num(&self, key: &str) -> Option<f64> {
        self.body.get(key)?.as_f64()
    }

    pub fn text(&self, key: &str) -> Option<&str> {
        self.body.get(key)?.as_str()
    }

    pub fn flag(&self, key: &str) -> Option<bool> {
        self.body.get(key)?.as_bool()
    }

    pub fn list(&self, key: &str) -> Vec<f64> {
        self.body
            .get(key)
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_f64()).collect())
            .unwrap_or_default()
    }
}

pub fn leaked_shortcut(key: &str, ctrl: bool) -> bool {
    ctrl && !matches!(key, "Control" | "Shift" | "Alt" | "Meta")
}

pub fn reply_script(id: u64) -> String {
    format!("window.__s5r&&window.__s5r({id})")
}

#[cfg(test)]
mod tests {
    #[test]
    fn modifier_keydown_is_not_a_leak() {
        assert!(!super::leaked_shortcut("Control", true));
        assert!(!super::leaked_shortcut("k", false));
        assert!(super::leaked_shortcut("k", true));
        assert!(super::leaked_shortcut("Tab", true));
    }

    use super::*;

    #[test]
    fn parses_kind_and_fields() {
        let m = Msg::parse(r#"{"k":"frame","t":12.5,"ok":true,"s":"x","a":[1,2.5]}"#).unwrap();
        assert_eq!(m.kind, "frame");
        assert_eq!(m.num("t"), Some(12.5));
        assert_eq!(m.flag("ok"), Some(true));
        assert_eq!(m.text("s"), Some("x"));
        assert_eq!(m.list("a"), vec![1.0, 2.5]);
        assert_eq!(m.num("missing"), None);
    }

    #[test]
    fn rejects_bad_messages() {
        assert!(Msg::parse("not json").is_none());
        assert!(Msg::parse(r#"{"x":1}"#).is_none());
        assert!(Msg::parse(r#"{"k":3}"#).is_none());
    }

    #[test]
    fn reply_script_embeds_id() {
        assert_eq!(reply_script(42), "window.__s5r&&window.__s5r(42)");
    }
}
