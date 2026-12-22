use core_vm::editor::problems::Problem;
use serde_json::Value;

use super::channels::{list_of, str_of};

pub const CHECK_MAX: usize = 20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckPick {
    pub source: String,
    pub name: String,
    pub run: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckPhase {
    Running,
    Passed,
    Failed(Option<i64>),
    TimedOut,
    Cancelled,
    Refused(&'static str),
}

#[derive(Clone, Debug, PartialEq)]
pub struct CheckState {
    pub root: String,
    pub pick: CheckPick,
    pub phase: CheckPhase,
    pub errors: Vec<Problem>,
    pub truncated: bool,
    pub ms: u64,
    pub at: f64,
    pub cancelling: bool,
    token: u64,
}

impl CheckState {
    pub fn counts(&self) -> (usize, usize) {
        let errors = self.errors.iter().filter(|p| p.severity == "error").count();
        (errors, self.errors.len() - errors)
    }
}

pub fn options(scripts: &Value, flutter: bool) -> Vec<CheckPick> {
    let mut out = Vec::new();
    if flutter {
        out.push(CheckPick { source: "flutter".into(), name: "analyze".into(), run: "flutter analyze --no-pub".into() });
    }
    for group in list_of(scripts, "groups") {
        let source = str_of(group, "source").unwrap_or("");
        for item in list_of(group, "items") {
            let (Some(name), Some(run)) = (str_of(item, "name"), str_of(item, "run")) else { continue };
            out.push(CheckPick { source: source.to_owned(), name: name.to_owned(), run: run.to_owned() });
        }
    }
    out
}

fn problem(v: &Value) -> Option<Problem> {
    let line = v.get("line")?.as_f64().filter(|l| *l >= 1.0)?;
    Some(Problem {
        file: str_of(v, "file").filter(|f| !f.is_empty())?.to_owned(),
        line,
        col: v.get("col").and_then(Value::as_f64).unwrap_or(1.0),
        message: str_of(v, "message").unwrap_or("").to_owned(),
        severity: str_of(v, "severity").unwrap_or("error").to_owned(),
    })
}

fn refused(error: Option<&str>) -> CheckPhase {
    CheckPhase::Refused(match error {
        Some("busy") => "files.check.busy",
        Some("unknown-script") => "files.check.unknown",
        Some("denied") => "files.check.denied",
        _ => "files.check.failedToRun",
    })
}

#[derive(Default)]
pub struct Checks {
    list: Vec<CheckState>,
    tokens: u64,
}

impl Checks {
    pub fn get(&self, root: &str) -> Option<&CheckState> {
        self.list.iter().find(|c| c.root == root)
    }

    fn get_mut(&mut self, root: &str) -> Option<&mut CheckState> {
        self.list.iter_mut().find(|c| c.root == root)
    }

    pub fn start(&mut self, root: &str, pick: CheckPick, at: f64) -> Option<u64> {
        if self.get(root).is_some_and(|c| c.phase == CheckPhase::Running) {
            return None;
        }
        self.list.retain(|c| c.root != root);
        if self.list.len() >= CHECK_MAX
            && let Some(ix) = self.list.iter().position(|c| c.phase != CheckPhase::Running)
        {
            self.list.remove(ix);
        }
        self.tokens += 1;
        let token = self.tokens;
        self.list.push(CheckState { root: root.to_owned(), pick, phase: CheckPhase::Running, errors: Vec::new(), truncated: false, ms: 0, at, cancelling: false, token });
        Some(token)
    }

    pub fn cancel(&mut self, root: &str) -> bool {
        match self.get_mut(root) {
            Some(c) if c.phase == CheckPhase::Running && !c.cancelling => {
                c.cancelling = true;
                true
            }
            _ => false,
        }
    }

    pub fn finish(&mut self, root: &str, token: u64, reply: Option<&Value>) -> bool {
        let Some(c) = self.get_mut(root).filter(|c| c.token == token && c.phase == CheckPhase::Running) else { return false };
        let Some(reply) = reply else {
            c.phase = refused(None);
            return true;
        };
        if reply.get("ok").and_then(Value::as_bool) != Some(true) {
            c.phase = match str_of(reply, "error") {
                Some("cancelled") if c.cancelling => CheckPhase::Cancelled,
                Some("cancelled") => CheckPhase::TimedOut,
                other => refused(other),
            };
            return true;
        }
        c.errors = list_of(reply, "errors").iter().filter_map(problem).collect();
        c.truncated = reply.get("errorsTruncated").and_then(Value::as_bool).unwrap_or(false);
        c.ms = reply.get("ms").and_then(Value::as_u64).unwrap_or(0);
        c.phase = match reply.get("code").and_then(Value::as_i64) {
            Some(0) => CheckPhase::Passed,
            code => CheckPhase::Failed(code),
        };
        true
    }

    pub fn dismiss(&mut self, root: &str) -> bool {
        let before = self.list.len();
        self.list.retain(|c| c.root != root || c.phase == CheckPhase::Running);
        before != self.list.len()
    }

    pub fn clear_errors(&mut self, keep: impl Fn(&str) -> bool) -> bool {
        let mut changed = false;
        for c in &mut self.list {
            let before = c.errors.len();
            c.errors.retain(|p| keep(&p.file));
            changed |= before != c.errors.len();
        }
        changed
    }

    pub fn with_errors(&self) -> impl Iterator<Item = &CheckState> {
        self.list.iter().filter(|c| !c.errors.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn pick(name: &str) -> CheckPick {
        CheckPick { source: "npm".into(), name: name.into(), run: format!("npm run {name}") }
    }

    fn done(code: i64) -> Value {
        json!({"ok": true, "code": code, "ms": 12, "errorsTruncated": false, "tail": "", "errors": [{"file": "/r/a.ts", "line": 3, "col": 2, "message": "m", "severity": "error"}, {"file": "", "line": 1}]})
    }

    #[test]
    fn one_run_per_root_and_a_new_run_drops_the_old_errors() {
        let mut c = Checks::default();
        let first = c.start("/r", pick("a"), 1.0).unwrap();
        assert!(c.start("/r", pick("b"), 2.0).is_none());
        assert!(c.start("/other", pick("b"), 2.0).is_some());
        assert!(c.finish("/r", first, Some(&done(1))));
        assert_eq!((c.get("/r").unwrap().phase, c.get("/r").unwrap().counts()), (CheckPhase::Failed(Some(1)), (1, 0)));
        let again = c.start("/r", pick("a"), 3.0).unwrap();
        assert_eq!(c.with_errors().count(), 0);
        assert!(!c.finish("/r", first, Some(&done(0))));
        assert!(c.finish("/r", again, Some(&done(0))));
        assert_eq!(c.get("/r").unwrap().phase, CheckPhase::Passed);
    }

    #[test]
    fn a_stop_the_user_did_not_ask_for_is_a_timeout() {
        let mut c = Checks::default();
        let stop = json!({"ok": false, "error": "cancelled"});
        let t = c.start("/r", pick("a"), 1.0).unwrap();
        c.finish("/r", t, Some(&stop));
        assert_eq!(c.get("/r").unwrap().phase, CheckPhase::TimedOut);
        let t = c.start("/r", pick("a"), 1.0).unwrap();
        assert!(c.cancel("/r"));
        assert!(!c.cancel("/r"));
        assert!(!c.dismiss("/r"));
        c.finish("/r", t, Some(&stop));
        assert_eq!(c.get("/r").unwrap().phase, CheckPhase::Cancelled);
        for (error, key) in [("busy", "files.check.busy"), ("unknown-script", "files.check.unknown"), ("denied", "files.check.denied"), ("failed", "files.check.failedToRun")] {
            let t = c.start("/r", pick("a"), 1.0).unwrap();
            c.finish("/r", t, Some(&json!({"ok": false, "error": error})));
            assert_eq!(c.get("/r").unwrap().phase, CheckPhase::Refused(key));
        }
        assert!(c.dismiss("/r"));
        assert!(c.get("/r").is_none());
    }

    #[test]
    fn options_list_flutter_analyze_first_then_every_script() {
        let v = json!({"groups": [{"source": "npm", "items": [{"name": "lint", "run": "npm run lint"}, {"name": "bad"}]}, {"source": "make", "items": [{"name": "qa", "run": "make qa"}]}]});
        let got: Vec<String> = options(&v, true).into_iter().map(|p| format!("{} {}", p.source, p.name)).collect();
        assert_eq!(got, ["flutter analyze", "npm lint", "make qa"]);
        assert!(options(&Value::Null, false).is_empty());
    }
}
