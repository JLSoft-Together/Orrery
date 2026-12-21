use super::{clip, plan, Body, Clean, Item, AI_MAX, CATS, ME_MAX, PATH_MAX, SYS_MAX, TARGET_MAX, TOOL_NAME_MAX};
use serde_json::{json, Map, Value};

impl Item {
    pub fn to_json(&self, clean: &dyn Clean) -> Value {
        let mut m = Map::new();
        m.insert("id".into(), Value::from(self.id.clone()));
        m.insert("k".into(), Value::from(self.kind()));
        m.insert("seq".into(), Value::from(self.seq));
        m.insert("rev".into(), Value::from(self.rev));
        if let Some(at) = self.at {
            m.insert("at".into(), Value::from(at));
        }
        match &self.body {
            Body::Me { raw } | Body::Ai { raw } => {
                let max = if matches!(self.body, Body::Me { .. }) { ME_MAX } else { AI_MAX };
                let (text, cut) = clean.block(raw, max);
                m.insert("text".into(), Value::from(text));
                if cut {
                    m.insert("cut".into(), Value::Bool(true));
                }
            }
            Body::Tools { sum, items, more } => {
                let mut s = Map::new();
                for (i, n) in sum.iter().enumerate().filter(|(_, n)| **n > 0) {
                    s.insert(CATS[i].into(), Value::from(*n));
                }
                m.insert("sum".into(), Value::Object(s));
                let list: Vec<Value> = items
                    .iter()
                    .map(|t| {
                        let mut o = json!({ "tool": clip(&clean.line(&t.tool, TOOL_NAME_MAX), TOOL_NAME_MAX), "cat": t.cat });
                        if let Some(target) = t.target.as_deref().map(|x| clean.line(x, TARGET_MAX)).filter(|x| !x.is_empty()) {
                            o["target"] = Value::from(target);
                        }
                        if t.err {
                            o["err"] = Value::Bool(true);
                        }
                        o
                    })
                    .collect();
                m.insert("items".into(), Value::Array(list));
                if *more > 0 {
                    m.insert("more".into(), Value::from(*more));
                }
            }
            Body::Files { root, files, more } => {
                m.insert("root".into(), Value::from(root.clone()));
                let list: Vec<Value> = files
                    .iter()
                    .map(|f| {
                        let mut o = json!({ "path": clean.line(&f.path, PATH_MAX) });
                        if f.add > 0 {
                            o["add"] = Value::from(f.add);
                        }
                        if f.del > 0 {
                            o["del"] = Value::from(f.del);
                        }
                        if f.out {
                            o["out"] = Value::Bool(true);
                        }
                        o
                    })
                    .collect();
                m.insert("files".into(), Value::Array(list));
                if *more > 0 {
                    m.insert("more".into(), Value::from(*more));
                }
            }
            Body::Plan(p) => {
                m.insert("source".into(), Value::from(p.source));
                let total = p.steps.len();
                let done = p.steps.iter().filter(|s| s.status == plan::PlanStatus::Done).count();
                let list: Vec<Value> = p
                    .steps
                    .iter()
                    .take(plan::PLAN_STEPS_MAX)
                    .map(|s| json!({ "text": clean.line(&s.text, plan::PLAN_STEP_MAX), "status": s.status.as_str() }))
                    .collect();
                m.insert("items".into(), Value::Array(list));
                m.insert("done".into(), Value::from(done));
                m.insert("total".into(), Value::from(total));
                if let Some(r) = p.recap.as_deref().map(|r| clean.line(r, plan::PLAN_RECAP_MAX)).filter(|r| !r.is_empty()) {
                    m.insert("recap".into(), Value::from(r));
                }
                m.insert("subagents_running".into(), Value::from(p.subagents));
            }
            Body::Sys { kind, raw } => {
                m.insert("kind".into(), Value::from(*kind));
                if let Some(t) = raw.as_deref().map(|r| clean.line(r, SYS_MAX)).filter(|t| !t.is_empty()) {
                    m.insert("text".into(), Value::from(t));
                }
            }
        }
        Value::Object(m)
    }
}
