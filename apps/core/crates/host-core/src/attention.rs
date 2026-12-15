use std::collections::HashMap;

use serde_json::Value;

use crate::core::HostCore;
use crate::sync::lock;
use crate::ui::Attention as Request;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Bounce,
    Cancel,
}

#[derive(Default)]
pub struct Attention {
    shown: HashMap<String, bool>,
    bouncing: bool,
}

impl Attention {
    pub fn handle(&mut self, msg: &Value) -> Option<Op> {
        let tag = msg.get("tag").and_then(Value::as_str).filter(|t| !t.is_empty() && t.len() <= 200)?;
        match msg.get("type").and_then(Value::as_str)? {
            "toast.show" => {
                let persistent = msg.get("persistent").and_then(Value::as_bool).unwrap_or(false);
                let fresh = self.shown.insert(tag.to_owned(), persistent).is_none();
                fresh.then(|| {
                    self.bouncing = true;
                    Op::Bounce
                })
            }
            "toast.hide" => {
                self.shown.remove(tag);
                None
            }
            _ => None,
        }
    }

    pub fn settle(&mut self) -> Option<Op> {
        self.shown.retain(|_, persistent| *persistent);
        std::mem::take(&mut self.bouncing).then_some(Op::Cancel)
    }

    pub fn clear(&mut self) -> Option<Op> {
        self.shown.clear();
        std::mem::take(&mut self.bouncing).then_some(Op::Cancel)
    }
}

fn apply(core: &HostCore, op: Option<Op>) {
    let Some(op) = op else { return };
    let ui = core.ui();
    match op {
        Op::Bounce if !ui.window_focused() => ui.attention(Request::Critical),
        Op::Bounce => {}
        Op::Cancel => ui.attention(Request::Stop),
    }
}

pub fn handle(core: &HostCore, msg: &Value) {
    let op = lock(&core.attention).handle(msg);
    apply(core, op);
}

pub fn settle(core: &HostCore) {
    let op = lock(&core.attention).settle();
    apply(core, op);
}

pub fn clear(core: &HostCore) {
    let op = lock(&core.attention).clear();
    apply(core, op);
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_new_toast_bounces_once_and_focus_cancels_like_attention_ts() {
        let mut a = Attention::default();
        assert_eq!(a.handle(&json!({"type": "toast.show", "tag": "t1", "persistent": false})), Some(Op::Bounce));
        assert_eq!(a.handle(&json!({"type": "toast.show", "tag": "t1", "persistent": false})), None);
        assert_eq!(a.handle(&json!({"type": "toast.show", "tag": "t2", "persistent": true})), Some(Op::Bounce));
        assert_eq!(a.settle(), Some(Op::Cancel));
        assert_eq!(a.settle(), None);
        assert_eq!(a.handle(&json!({"type": "toast.show", "tag": "t2", "persistent": true})), None);
        assert_eq!(a.handle(&json!({"type": "toast.show", "tag": "t1"})), Some(Op::Bounce));
        assert_eq!(a.handle(&json!({"type": "toast.hide", "tag": "t1"})), None);
        assert_eq!(a.handle(&json!({"type": "toast.show", "tag": "t1"})), Some(Op::Bounce));
        assert_eq!(a.clear(), Some(Op::Cancel));
        assert_eq!(a.handle(&json!({"type": "toast.show", "tag": "t2", "persistent": true})), Some(Op::Bounce));
        assert_eq!(a.handle(&json!({"type": "busy", "tag": "x"})), None);
        assert_eq!(a.handle(&json!({"type": "toast.show"})), None);
    }
}
