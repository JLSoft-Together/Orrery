use super::*;
use std::sync::Mutex;

struct Fake {
    out: Result<String, GhErr>,
    seen: Mutex<Vec<Vec<String>>>,
}

impl GhRun for Fake {
    fn run(&self, _dir: &Path, args: &[&str]) -> Result<String, GhErr> {
        self.seen.lock().unwrap().push(args.iter().map(|a| a.to_string()).collect());
        self.out.clone()
    }
}

fn fake(out: Result<&str, GhErr>) -> Fake {
    Fake { out: out.map(str::to_string), seen: Mutex::new(Vec::new()) }
}

const LIST: &str = r#"[{"author":{"id":"X","is_bot":false,"login":"jin","name":"J"},"labels":[{"id":"L","name":"bug","description":"","color":"d73a4a"}],"number":231,"title":"Quota bar\u001b[31m re-renders","updatedAt":"2026-12-07T11:44:55Z","url":"https://github.com/o/r/issues/231"},{"number":0,"title":"bad"},{"number":229,"title":"Fork session menu","labels":[],"url":"javascript:alert(1)"}]"#;

#[test]
fn list_parses_gh_json_drops_bad_rows_and_strips_control_chars() {
    let f = fake(Ok(LIST));
    let out = answer(&f, "/r", &json!({"op": "list"})).unwrap();
    let issues = out["issues"].as_array().unwrap();
    assert_eq!(issues.len(), 2);
    assert_eq!(issues[0]["number"], 231);
    assert_eq!(issues[0]["title"], "Quota bar [31m re-renders");
    assert_eq!(issues[0]["labels"], json!(["bug"]));
    assert_eq!(issues[0]["author"], "jin");
    assert_eq!(issues[0]["url"], "https://github.com/o/r/issues/231");
    assert_eq!(issues[1]["url"], Value::Null);
    let seen = f.seen.lock().unwrap();
    assert_eq!(seen[0][..4], ["issue", "list", "--state", "open"]);
    assert!(seen[0].contains(&"number,title,labels,updatedAt,url,author".to_string()));
}

#[test]
fn view_keeps_newlines_masks_secrets_and_cuts_long_bodies() {
    let body = format!("Steps\r\n1. run\u{7}\n\ntoken ghp_{}\n{}", "a".repeat(36), "x".repeat(30_000));
    let raw = json!({"number": 7, "title": "T", "body": body, "url": "https://github.com/o/r/issues/7", "labels": [{"name": "feature"}], "state": "OPEN"}).to_string();
    let f = fake(Ok(&raw));
    let out = answer(&f, "/r", &json!({"op": "view", "number": 7})).unwrap();
    let issue = &out["issue"];
    let text = issue["body"].as_str().unwrap();
    assert!(text.starts_with("Steps\n1. run\n\ntoken "));
    assert!(!text.contains(&"a".repeat(36)));
    assert!(crate::js::len(text) <= BODY_MAX + 20);
    assert_eq!(issue["cut"], true);
    assert_eq!(issue["labels"], json!(["feature"]));
    assert_eq!(f.seen.lock().unwrap()[0][..3], ["issue", "view", "7"]);
}

#[test]
fn view_refuses_a_missing_number_or_a_different_issue() {
    assert_eq!(answer(&fake(Ok("{}")), "/r", &json!({"op": "view"})).unwrap_err().code, "invalid");
    assert_eq!(answer(&fake(Ok(r#"{"number": 8, "title": "x"}"#)), "/r", &json!({"op": "view", "number": 7})).unwrap_err().code, "gh.failed");
    assert_eq!(answer(&fake(Ok("not json")), "/r", &json!({"op": "list"})).unwrap_err().code, "gh.failed");
    assert_eq!(answer(&fake(Ok("[]")), "/r", &json!({"op": "nope"})).unwrap_err().code, "invalid");
}

#[test]
fn errors_from_gh_are_classified() {
    assert_eq!(classify("To get started with GitHub CLI, please run:  gh auth login\n", false).code, "gh.login");
    assert_eq!(classify("no git remotes found", false).code, "no-remote");
    assert_eq!(classify("failed to run git: fatal: not a git repository", false).code, "no-remote");
    assert_eq!(classify("GraphQL: Could not resolve to an issue or pull request with the number of 9.", false).code, "gh.notFound");
    assert_eq!(classify("the 'o/r' repository has disabled issues", false).code, "gh.issuesOff");
    assert_eq!(classify("", true).code, "timeout");
    let other = classify("\nHTTP 502: bad gateway\nmore", false);
    assert_eq!(other.code, "gh.failed");
    assert_eq!(other.detail.as_deref(), Some("HTTP 502: bad gateway"));
    let f = fake(Err(GhErr::new("gh.login")));
    assert_eq!(answer(&f, "/r", &json!({"op": "list"})).unwrap_err().code, "gh.login");
}

#[test]
fn finds_gh_in_the_default_install_folder() {
    let dir = std::env::temp_dir().join(format!("orrery-gh-{}-{}", std::process::id(), crate::util::now_ms() as u64));
    let bin = dir.join("GitHub CLI");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("gh.exe"), b"").unwrap();
    let mut env = BTreeMap::new();
    env.insert("PATH".to_string(), String::new());
    env.insert("ProgramFiles".to_string(), dir.to_string_lossy().into_owned());
    assert_eq!(find_gh(&env, true), Some(bin.join("gh.exe")));
    env.remove("ProgramFiles");
    assert_eq!(find_gh(&env, true), None);
    let _ = std::fs::remove_dir_all(&dir);
}
