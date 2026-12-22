use crate::vm::channels::Reply;
use serde_json::{Value, json};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    pub id: String,
    pub time: i64,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Current {
    pub text: String,
    pub mtime_ms: f64,
    pub block: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Slot<T> {
    Loading,
    Ready(T),
    Failed(&'static str),
}

impl<T> Slot<T> {
    pub fn ready(&self) -> Option<&T> {
        match self {
            Slot::Ready(t) => Some(t),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RestoreOutcome {
    Done,
    Conflict,
    Failed(&'static str),
}

fn error_key(v: &Value) -> &'static str {
    match v.get("error").and_then(Value::as_str) {
        Some("denied") => "filehist.history.err.denied",
        Some("missing") => "filehist.history.err.missing",
        _ => "filehist.history.err.failed",
    }
}

fn body(reply: &Reply) -> Result<&Value, &'static str> {
    match reply {
        Ok(v) if v.get("ok").and_then(Value::as_bool) == Some(true) => Ok(v),
        Ok(v) => Err(error_key(v)),
        Err(_) => Err("filehist.history.err.failed"),
    }
}

pub fn parse_versions(reply: &Reply) -> Slot<Vec<Version>> {
    match body(reply) {
        Ok(v) => Slot::Ready(
            v.get("versions")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|r| Some(Version { id: r.get("id")?.as_str()?.to_owned(), time: r.get("time")?.as_i64()?, size: r.get("size").and_then(Value::as_u64).unwrap_or(0) }))
                .collect(),
        ),
        Err(k) => Slot::Failed(k),
    }
}

pub fn parse_text(reply: &Reply) -> Slot<String> {
    match body(reply).and_then(|v| v.get("text").and_then(Value::as_str).ok_or("filehist.history.err.failed")) {
        Ok(t) => Slot::Ready(t.to_owned()),
        Err(k) => Slot::Failed(k),
    }
}

pub fn parse_current(reply: &Reply) -> Slot<Current> {
    let Ok(v) = reply else { return Slot::Failed("filehist.history.err.current") };
    match v.get("kind").and_then(Value::as_str) {
        Some("text") => Slot::Ready(Current {
            text: v.get("text").and_then(Value::as_str).unwrap_or_default().to_owned(),
            mtime_ms: v.get("mtimeMs").and_then(Value::as_f64).unwrap_or(0.0),
            block: block_of(v),
        }),
        Some("missing") => Slot::Failed("filehist.history.err.gone"),
        Some("denied") => Slot::Failed("filehist.history.err.denied"),
        _ => Slot::Failed("filehist.history.err.current"),
    }
}

fn block_of(v: &Value) -> Option<&'static str> {
    if v.get("invalidUtf8").and_then(Value::as_bool) == Some(true) {
        return Some("filehist.history.block.encoding");
    }
    v.get("text").and_then(Value::as_str).is_some_and(|t| t.contains('\0')).then_some("filehist.history.block.binary")
}

pub fn plain_eol(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

pub fn only_eol_differs(a: &str, b: &str) -> bool {
    a != b && plain_eol(a) == plain_eol(b)
}

pub fn restore_args(path: &str, text: &str, mtime_ms: f64) -> Vec<Value> {
    vec![json!({"path": path, "text": text, "expectedMtime": mtime_ms, "requireHistory": true})]
}

pub fn restore_outcome(reply: &Reply) -> RestoreOutcome {
    let Ok(v) = reply else { return RestoreOutcome::Failed("filehist.history.restore.unknown") };
    if v.get("ok").and_then(Value::as_bool) == Some(true) {
        return RestoreOutcome::Done;
    }
    match v.get("error").and_then(Value::as_str) {
        Some("conflict") => RestoreOutcome::Conflict,
        Some("denied") => RestoreOutcome::Failed("filehist.history.restore.denied"),
        Some("history") => RestoreOutcome::Failed("filehist.history.restore.notKept"),
        _ => RestoreOutcome::Failed("filehist.history.restore.failed"),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picks {
    pub picked: Option<String>,
    pub against: Option<String>,
}

impl Picks {
    pub fn pick(&mut self, id: &str) {
        self.picked = Some(id.to_owned());
        if self.against.as_deref() == Some(id) {
            self.against = None;
        }
    }

    pub fn compare(&mut self, id: &str) {
        if self.picked.as_deref() == Some(id) {
            return;
        }
        if self.picked.is_none() {
            self.picked = Some(id.to_owned());
        } else if self.against.as_deref() == Some(id) {
            self.against = None;
        } else {
            self.against = Some(id.to_owned());
        }
    }

    pub fn retain(&mut self, versions: &[Version]) {
        let has = |id: &String| versions.iter().any(|v| &v.id == id);
        self.picked = self.picked.take().filter(has);
        self.against = self.against.take().filter(has);
        if self.picked.is_none() {
            self.against = None;
        }
    }

    pub fn sides(&self, versions: &[Version]) -> Option<(String, Option<String>)> {
        let a = self.picked.clone()?;
        let Some(b) = self.against.clone() else { return Some((a, None)) };
        let at = |id: &str| versions.iter().position(|v| v.id == id);
        if at(&a) > at(&b) { Some((a, Some(b))) } else { Some((b, Some(a))) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::channels::ChannelError;

    fn versions(ids: &[&str]) -> Vec<Version> {
        ids.iter().map(|i| Version { id: (*i).to_owned(), time: 0, size: 0 }).collect()
    }

    #[test]
    fn replies_map_to_slots() {
        let ok = Ok(json!({"ok": true, "versions": [{"id": "1", "time": 5, "size": 3}, {"bad": 1}]}));
        assert_eq!(parse_versions(&ok), Slot::Ready(vec![Version { id: "1".into(), time: 5, size: 3 }]));
        assert_eq!(parse_versions(&Ok(json!({"ok": false, "error": "denied"}))), Slot::Failed("filehist.history.err.denied"));
        assert_eq!(parse_versions(&Err(ChannelError::Offline)), Slot::Failed("filehist.history.err.failed"));
        assert_eq!(parse_text(&Ok(json!({"ok": false, "error": "missing"}))), Slot::Failed("filehist.history.err.missing"));
        assert_eq!(parse_text(&Ok(json!({"ok": true, "text": "x"}))), Slot::Ready("x".into()));
    }

    #[test]
    fn current_file_states() {
        let ok = parse_current(&Ok(json!({"kind": "text", "text": "a", "mtimeMs": 7.0})));
        assert_eq!(ok.ready().map(|c| (c.mtime_ms, c.block)), Some((7.0, None)));
        let bad = parse_current(&Ok(json!({"kind": "text", "text": "a", "invalidUtf8": true})));
        assert_eq!(bad.ready().and_then(|c| c.block), Some("filehist.history.block.encoding"));
        assert_eq!(parse_current(&Ok(json!({"kind": "missing"}))), Slot::Failed("filehist.history.err.gone"));
        assert_eq!(parse_current(&Ok(json!({"kind": "binary"}))), Slot::Failed("filehist.history.err.current"));
    }

    #[test]
    fn restore_replies() {
        assert_eq!(restore_outcome(&Ok(json!({"ok": true}))), RestoreOutcome::Done);
        assert_eq!(restore_outcome(&Ok(json!({"ok": false, "error": "conflict"}))), RestoreOutcome::Conflict);
        assert_eq!(restore_outcome(&Ok(json!({"ok": false, "error": "denied"}))), RestoreOutcome::Failed("filehist.history.restore.denied"));
        assert_eq!(restore_outcome(&Err(ChannelError::Offline)), RestoreOutcome::Failed("filehist.history.restore.unknown"));
        assert_eq!(restore_outcome(&Ok(json!({"ok": false, "error": "history"}))), RestoreOutcome::Failed("filehist.history.restore.notKept"));
    }

    #[test]
    fn line_endings_and_nul_bytes() {
        assert!(only_eol_differs("a\r\nb\r\n", "a\nb\n") && only_eol_differs("a\rb", "a\nb"));
        assert!(!only_eol_differs("a\n", "a\n") && !only_eol_differs("a\r\n", "b\n"));
        let nul = parse_current(&Ok(json!({"kind": "text", "text": "a\u{0}b"})));
        assert_eq!(nul.ready().and_then(|c| c.block), Some("filehist.history.block.binary"));
    }

    #[test]
    fn two_versions_are_ordered_old_to_new() {
        let list = versions(&["new", "mid", "old"]);
        let mut p = Picks::default();
        p.pick("old");
        assert_eq!(p.sides(&list), Some(("old".into(), None)));
        p.compare("new");
        assert_eq!(p.sides(&list), Some(("old".into(), Some("new".into()))));
        p.pick("new");
        assert_eq!(p.against, None);
        p.compare("old");
        assert_eq!(p.sides(&list), Some(("old".into(), Some("new".into()))));
        p.compare("old");
        assert_eq!(p.against, None);
        p.compare("new");
        assert_eq!(p.against, None);
    }

    #[test]
    fn pruned_versions_leave_the_picks() {
        let mut p = Picks { picked: Some("a".into()), against: Some("b".into()) };
        p.retain(&versions(&["b"]));
        assert_eq!(p, Picks::default());
    }
}
