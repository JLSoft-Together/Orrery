use super::err::{self, GhErr};
use crate::preview::exec::{exec_file_at, ExecOpts};
use crate::preview::gate;
use crate::Ctx;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const LIST_LIMIT: usize = 50;
const TITLE_MAX: usize = 256;
const BODY_MAX: usize = 20_000;
const LABELS_MAX: usize = 8;
const TIMEOUT_MS: u64 = 20_000;
const OUT_MAX: usize = 4 * 1024 * 1024;

fn flat(s: &str, max: usize) -> String {
    let one: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    crate::js::slice(one.trim(), max)
}

fn mask(text: &str) -> String {
    let sys = crate::claude::Sys::from_env();
    core_transcript::mask::mask_secrets(text, &sys.home, sys.platform())
}

fn body_text(s: &str) -> String {
    let kept: String = s.replace("\r\n", "\n").chars().filter(|c| *c == '\n' || *c == '\t' || !c.is_control()).collect();
    let cut = crate::js::slice(kept.trim(), BODY_MAX);
    mask(&cut)
}

fn labels(v: &Value) -> Vec<String> {
    v.get("labels").and_then(Value::as_array).into_iter().flatten().filter_map(|l| l.get("name").and_then(Value::as_str)).map(|n| flat(n, 50)).filter(|n| !n.is_empty()).take(LABELS_MAX).collect()
}

fn number(v: &Value) -> Option<u64> {
    v.get("number").and_then(Value::as_u64).filter(|n| *n > 0)
}

fn url(v: &Value) -> Value {
    v.get("url").and_then(Value::as_str).filter(|u| u.starts_with("https://")).map(|u| json!(flat(u, 400))).unwrap_or(Value::Null)
}

pub fn parse_list(text: &str) -> Option<Vec<Value>> {
    let v: Value = serde_json::from_str(text.trim()).ok()?;
    let items = v.as_array()?;
    Some(
        items
            .iter()
            .filter_map(|i| {
                let n = number(i)?;
                Some(json!({
                    "number": n,
                    "title": mask(&flat(i.get("title").and_then(Value::as_str).unwrap_or(""), TITLE_MAX)),
                    "labels": labels(i),
                    "updatedAt": i.get("updatedAt").and_then(Value::as_str).map(|s| flat(s, 40)),
                    "author": i.pointer("/author/login").and_then(Value::as_str).map(|s| flat(s, 60)),
                    "url": url(i),
                }))
            })
            .take(LIST_LIMIT)
            .collect(),
    )
}

pub fn parse_view(text: &str) -> Option<Value> {
    let i: Value = serde_json::from_str(text.trim()).ok()?;
    let n = number(&i)?;
    let body = i.get("body").and_then(Value::as_str).unwrap_or("");
    Some(json!({
        "number": n,
        "title": mask(&flat(i.get("title").and_then(Value::as_str).unwrap_or(""), TITLE_MAX)),
        "body": body_text(body),
        "cut": crate::js::len(body.trim()) > BODY_MAX,
        "labels": labels(&i),
        "state": i.get("state").and_then(Value::as_str).map(|s| flat(s, 20)),
        "url": url(&i),
    }))
}

pub fn classify(stderr: &str, timed_out: bool) -> GhErr {
    if timed_out {
        return GhErr::new("timeout");
    }
    let low = stderr.to_lowercase();
    let code = if low.contains("gh auth login") || low.contains("not logged in") || low.contains("authentication required") || low.contains("bad credentials") {
        "gh.login"
    } else if low.contains("no git remotes") || low.contains("none of the git remotes") || low.contains("not a git repository") {
        "no-remote"
    } else if low.contains("could not resolve to an issue") {
        "gh.notFound"
    } else if low.contains("has disabled issues") || low.contains("issues are disabled") {
        "gh.issuesOff"
    } else {
        "gh.failed"
    };
    if code == "gh.failed" {
        let first = stderr.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
        return GhErr::with_detail(code, err::clean(first, ""));
    }
    GhErr::new(code)
}

pub fn find_gh(env: &BTreeMap<String, String>, win: bool) -> Option<PathBuf> {
    let extra: Vec<PathBuf> = if win {
        ["ProgramFiles", "ProgramW6432", "LOCALAPPDATA"]
            .iter()
            .filter_map(|k| env.iter().find(|(n, _)| n.eq_ignore_ascii_case(k)).map(|(_, v)| v.clone()))
            .flat_map(|base| [Path::new(&base).join("GitHub CLI"), Path::new(&base).join("Programs").join("GitHub CLI")])
            .collect()
    } else {
        ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"].map(PathBuf::from).to_vec()
    };
    crate::extensions::status::find_on_path(if win { "gh.exe" } else { "gh" }, env, &extra, win)
}

pub trait GhRun {
    fn run(&self, dir: &Path, args: &[&str]) -> Result<String, GhErr>;
}

pub struct GhCli;

impl GhRun for GhCli {
    fn run(&self, dir: &Path, args: &[&str]) -> Result<String, GhErr> {
        let env: BTreeMap<String, String> = std::env::vars().collect();
        let gh = find_gh(&env, cfg!(windows)).ok_or_else(|| GhErr::new("gh.missing"))?;
        let mut opts = ExecOpts::timeout(TIMEOUT_MS).with_max(OUT_MAX);
        opts.env = [("GH_PROMPT_DISABLED", "1"), ("GH_NO_UPDATE_NOTIFIER", "1"), ("NO_COLOR", "1"), ("CLICOLOR", "0"), ("GH_PAGER", ""), ("PAGER", "")].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        let res = exec_file_at(Some(dir), &gh, args, &opts, true);
        if res.ok() && !res.truncated {
            return Ok(res.stdout);
        }
        if res.code.is_none() && !res.timed_out && res.stdout.is_empty() && res.stderr.to_lowercase().contains("not found") {
            return Err(GhErr::new("gh.missing"));
        }
        Err(classify(&res.stderr, res.timed_out))
    }
}

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

pub fn answer(run: &dyn GhRun, repo: &str, req: &Value) -> Result<Value, GhErr> {
    let dir = Path::new(repo);
    match s(req, "op") {
        "list" => {
            let limit = LIST_LIMIT.to_string();
            let out = run.run(dir, &["issue", "list", "--state", "open", "--limit", &limit, "--json", "number,title,labels,updatedAt,url,author"])?;
            let issues = parse_list(&out).ok_or_else(|| GhErr::new("gh.failed"))?;
            Ok(json!({"issues": issues}))
        }
        "view" => {
            let n = req.get("number").and_then(Value::as_u64).filter(|n| *n > 0).ok_or_else(|| GhErr::new("invalid"))?;
            let num = n.to_string();
            let out = run.run(dir, &["issue", "view", &num, "--json", "number,title,body,url,labels,state"])?;
            let issue = parse_view(&out).filter(|i| i["number"] == json!(n)).ok_or_else(|| GhErr::new("gh.failed"))?;
            Ok(json!({"issue": issue}))
        }
        _ => Err(GhErr::new("invalid")),
    }
}

pub fn handle(ctx: &Ctx, req: &Value) -> Value {
    let out = (|| {
        let repo = gate::register_repo(ctx, req.get("root").unwrap_or(&Value::Null)).map_err(|_| GhErr::new("denied"))?;
        if !gate::has_cap(&gate::caps(ctx), "github") {
            return Err(GhErr::new("denied"));
        }
        answer(&GhCli, &repo, req)
    })();
    match out {
        Ok(mut v) => {
            v["ok"] = json!(true);
            v
        }
        Err(e) => e.value(),
    }
}

#[cfg(test)]
#[path = "issues_tests.rs"]
mod tests;
