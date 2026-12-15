use core_vm::diff::DiffFile;
use core_vm::diff_comments::model::{add_comment, norm_range, parse_comments, range_label, reconcile, snippet_of, CommentSide, DiffComment};
use core_vm::diff_comments::prompt::{build_prompt, PromptLabels};
use core_vm::worktree::checklist::{check_view, default_script, merge_warning, open_items, phone_start_decision, script_options, CheckRunDeps, CheckState, CheckView, Checks, ChecklistCheck, ChecklistItem, ScriptGroup, ScriptItem};
use core_vm::worktree::flow::{cleanup_worktree, join_setup, panes_inside, CleanupDeps, PaneLike, RemoveReply, WtCleanup};
use serde::Deserialize;
use serde_json::{json, Value};

use super::agent_tools::calls_of;
use super::support::{arg, opt_arg, val, Outcome};

fn num(args: &[Value], i: usize) -> Result<i64, String> {
    args.get(i).and_then(Value::as_f64).map(|n| n as i64).ok_or_else(|| format!("arg {i}: number"))
}

#[derive(Deserialize)]
struct RangeArg {
    path: String,
    from: i64,
    to: i64,
}

#[derive(Deserialize)]
struct LabelsArg {
    head: String,
    removed: String,
    more: Value,
}

fn comments(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "normRange" => (|| val(norm_range(num(args, 0)?, num(args, 1)?)))(),
        "rangeLabel" => arg::<RangeArg>(args, 0).map(|r| json!(range_label(&r.path, r.from, r.to))),
        "snippetOf" => (|| Ok(json!(snippet_of(&arg::<DiffFile>(args, 0)?, arg::<CommentSide>(args, 1)?, num(args, 2)?, num(args, 3)?))))(),
        "buildPrompt" => (|| {
            let list = arg::<Vec<DiffComment>>(args, 0)?;
            let l = arg::<LabelsArg>(args, 1)?;
            let table = calls_of(&l.more);
            let more = move |n: usize| table.iter().find(|(i, _)| i.first().and_then(Value::as_f64) == Some(n as f64)).and_then(|(_, o)| o.as_str().map(String::from)).unwrap_or_default();
            Ok(json!(build_prompt(&list, &PromptLabels { head: &l.head, removed: &l.removed, more: &more })))
        })(),
        "addComment" => (|| val(add_comment(&arg::<Vec<DiffComment>>(args, 0)?, arg::<DiffComment>(args, 1)?)))(),
        "reconcile" => (|| val(reconcile(&arg::<Vec<DiffComment>>(args, 0)?, &arg::<String>(args, 1)?, &arg::<DiffFile>(args, 2)?)))(),
        "parseComments" => opt_arg::<String>(args, 0).map(|raw| json!(parse_comments(raw.as_deref()))),
        _ => return None,
    })
}

#[derive(Deserialize)]
struct ScriptGroupArg {
    items: Vec<ScriptItem>,
}

fn checklist(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "openItems" => arg::<Vec<ChecklistItem>>(args, 0).and_then(|i| val(open_items(&i))),
        "checkView" => (|| {
            let c = arg::<ChecklistCheck>(args, 0)?;
            val(check_view(&c, &arg::<String>(args, 1)?, args.get(2).and_then(Value::as_bool).unwrap_or(false)))
        })(),
        "mergeWarning" => (|| val(merge_warning(&arg::<Vec<ChecklistItem>>(args, 0)?, arg::<CheckViewArg>(args, 1)?.0)))(),
        "scriptOptions" => arg::<Vec<ScriptGroupArg>>(args, 0).and_then(|g| {
            let groups: Vec<ScriptGroup> = g.into_iter().map(|g| ScriptGroup { items: g.items }).collect();
            val(script_options(&groups))
        }),
        "defaultScript" => arg::<Vec<ScriptItem>>(args, 0).map(|o| json!(default_script(&o))),
        _ => return None,
    })
}

struct CheckViewArg(CheckView);

impl<'de> Deserialize<'de> for CheckViewArg {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Ok(CheckViewArg(match s.as_str() {
            "none" => CheckView::None,
            "running" => CheckView::Running,
            "pass" => CheckView::Pass,
            "fail" => CheckView::Fail,
            "stale" => CheckView::Stale,
            _ => CheckView::Idle,
        }))
    }
}

struct Scripted {
    check: Value,
    run: Value,
    panes: Vec<PaneLike>,
    removes: Vec<Value>,
    n: usize,
    log: Vec<Value>,
}

impl CleanupDeps for Scripted {
    fn check(&mut self, root: &str, branch: &str) -> WtCleanup {
        self.log.push(json!(["check", root, branch]));
        WtCleanup::from_value(&self.check)
    }

    fn run(&mut self, root: &str, branch: &str) -> WtCleanup {
        self.log.push(json!(["run", root, branch]));
        if self.run.is_null() { WtCleanup::Ok { path: String::new(), cleanup: None } } else { WtCleanup::from_value(&self.run) }
    }

    fn panes(&mut self) -> Vec<PaneLike> {
        self.panes.clone()
    }

    fn close_panes(&mut self, keys: &[String]) {
        self.log.push(json!(["close", keys]));
    }

    fn remove(&mut self, root: &str, path: &str) -> Option<RemoveReply> {
        self.log.push(json!(["remove", root, path]));
        let i = self.n.min(self.removes.len().saturating_sub(1));
        self.n += 1;
        self.removes.get(i).filter(|v| !v.is_null()).and_then(|v| serde_json::from_value(v.clone()).ok())
    }

    fn wait(&mut self, ms: u32) {
        self.log.push(json!(["wait", ms]));
    }
}

#[derive(Deserialize)]
struct CleanupIn {
    check: Value,
    #[serde(default)]
    run: Value,
    #[serde(default)]
    panes: Vec<PaneLike>,
    removes: Vec<Value>,
}

struct Fake {
    head: String,
    result: Option<i32>,
    launch_throws: bool,
    reports: Vec<Value>,
    launched: Vec<String>,
}

impl CheckRunDeps for Fake {
    fn head(&mut self) -> String {
        self.head.clone()
    }

    fn report(&mut self, state: CheckState, head: &str) {
        self.reports.push(json!([state, head]));
    }

    fn launch(&mut self, script: &str) -> Result<String, String> {
        if self.launch_throws {
            return Err("no pane".into());
        }
        self.launched.push(script.to_string());
        Ok("pane-1".into())
    }

    fn wait(&mut self, _pane_key: &str) -> Option<i32> {
        self.result
    }
}

#[derive(Deserialize)]
struct CheckIn {
    dir: String,
    script: String,
    head: String,
    result: Option<Value>,
    #[serde(default, rename = "launchThrows")]
    launch_throws: bool,
    #[serde(default)]
    subscribers: usize,
    #[serde(default)]
    unsubscribe: bool,
}

#[derive(Deserialize)]
struct PhoneIn {
    dir: String,
    integration: bool,
    script: Option<String>,
}

fn scenarios(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "cleanupScenario" => arg::<CleanupIn>(args, 0).map(|i| {
            let mut d = Scripted { check: i.check, run: i.run, panes: i.panes, removes: i.removes, n: 0, log: Vec::new() };
            let outcome = cleanup_worktree("root", "feat", &mut d);
            json!({ "outcome": outcome, "log": d.log })
        }),
        "checkScenario" => arg::<CheckIn>(args, 0).map(|i| {
            let mut checks = Checks::new();
            let ids: Vec<u64> = (0..i.subscribers).map(|_| checks.on_check_done(&i.dir)).collect();
            if i.unsubscribe {
                ids.iter().for_each(|id| checks.off_check_done(&i.dir, *id));
            }
            let code = i.result.as_ref().and_then(|r| r.get("code")).and_then(Value::as_i64).map(|c| c as i32);
            let mut d = Fake { head: i.head, result: code, launch_throws: i.launch_throws, reports: Vec::new(), launched: Vec::new() };
            let run = checks.run_check(&i.dir, &i.script, &mut d);
            json!({ "state": run.state, "reports": d.reports, "launched": d.launched, "notified": run.notified.len(), "live": checks.is_live(&i.dir) })
        }),
        "phoneScenario" => arg::<PhoneIn>(args, 0).map(|i| {
            let result = phone_start_decision(false, i.integration, i.script.as_deref());
            let mut launched = Vec::new();
            if let (Some(script), true) = (i.script.as_deref(), matches!(result, core_vm::worktree::checklist::PhoneRunResult::Started { .. })) {
                let mut checks = Checks::new();
                let mut d = Fake { head: "abc1234".into(), result: Some(0), launch_throws: false, reports: Vec::new(), launched: Vec::new() };
                checks.run_check(&i.dir, script, &mut d);
                launched = d.launched;
            }
            json!({ "result": result, "launched": launched })
        }),
        _ => return None,
    })
}

fn flow(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "joinSetup" => (|| Ok(json!(join_setup(&arg::<Vec<String>>(args, 0)?, args.get(1).and_then(Value::as_bool).unwrap_or(false)))))(),
        "panesInside" => (|| Ok(json!(panes_inside(&arg::<Vec<PaneLike>>(args, 0)?, &arg::<String>(args, 1)?))))(),
        _ => return None,
    })
}

pub fn call(module: &str, f: &str, args: &[Value]) -> Outcome {
    match module {
        "diff_comments" => comments(f, args),
        "checklist" => checklist(f, args),
        "git_scenario" => scenarios(f, args),
        "worktree_flow" => flow(f, args),
        _ => None,
    }
}
