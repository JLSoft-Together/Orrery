use serde_json::{json, Value};

use super::*;
use crate::remote::test_util::{temp_dir, TestHost};
use crate::state::lock;

fn summary(root: &str) -> Value {
    json!({ "tabs": [{ "panes": [
        { "key": "p1", "kind": "term", "agent": "claude", "cwd": root },
        { "key": "p2", "kind": "term", "agent": "claude", "cwd": format!("{root}.wp/3-ui"), "branch": "wp/3-ui", "attention": "waiting" },
        { "key": "p3", "kind": "term", "agent": "shell", "cwd": "relative" },
    ] }] })
}

#[test]
fn worktree_panes_fold_into_their_project_and_name_their_package() {
    assert_eq!(wp_of_cwd("/w/api.wp/12-login-ui"), Some(("/w/api".into(), "12".into())));
    assert_eq!(wp_of_cwd("C:\\w\\api.wp\\a1-x"), Some(("C:\\w\\api".into(), "a1".into())));
    assert_eq!(wp_of_cwd("/w/api"), None);
    assert_eq!(wp_of_branch("wp/4-fix"), Some("4".into()));
    assert_eq!(wp_of_branch("main"), None);
    let roots = roots_of(&summary("/w/api"));
    assert_eq!(roots.len(), 1);
    assert_eq!(roots[0].panes.len(), 2);
    assert!(roots[0].panes[1].waiting);
}

#[test]
fn pipeline_files_are_cleaned_clipped_and_masked() {
    let text = r#"{"kind":"v120","args":"go\n now","status":"waiting","waiting":{"gate":"G2","note":"approve"},"phases":[{"id":"w1","status":"done"},{"id":"w2","status":"weird","note":"a  b"},{"id":"","status":"done"}],"secret":"x"}"#;
    let v = parse_pipeline(text, "pipeline").unwrap();
    assert_eq!(v["status"], "waiting");
    assert_eq!(v["args"], "go now");
    assert_eq!(v["phases"].as_array().unwrap().len(), 2);
    assert_eq!(v["phases"][1], json!({ "id": "w2", "status": "todo", "note": "a b" }));
    assert_eq!(v["waiting"], json!({ "gate": "G2", "note": "approve" }));
    assert!(v.get("secret").is_none());
    assert_eq!(parse_pipeline("{\"phases\":[]}", "p"), None);
    assert_eq!(parse_pipeline("nope", "p"), None);
    let long = format!(r#"{{"phases":[{{"id":"a","note":"{}"}}]}}"#, "ab ".repeat(300));
    assert_eq!(parse_pipeline(&long, "p").unwrap()["phases"][0]["note"].as_str().unwrap().chars().count(), TEXT_MAX);
    let path = parse_pipeline(r#"{"phases":[{"id":"a","note":"see /Users/jin/secret/file.txt"}]}"#, "p").unwrap();
    assert!(!path.to_string().contains("/Users/jin"));
}

#[test]
fn only_pipeline_json_and_pipeline_dash_files_are_read() {
    assert_eq!(pipeline_file_id("pipeline.json"), Some("pipeline".into()));
    assert_eq!(pipeline_file_id("pipeline-b.json"), Some("pipeline-b".into()));
    assert_eq!(pipeline_file_id("pipeline-.json"), None);
    assert_eq!(pipeline_file_id("pipelines.json"), None);
    assert_eq!(pipeline_file_id("pipeline-b.txt"), None);
    assert_eq!(pipeline_file_id("pipeline-a/b.json"), None);
}

#[test]
fn report_status_reads_the_last_status_line_or_the_heading() {
    assert_eq!(report_status("x\nSTATUS: PARTIAL\n"), Some("PARTIAL"));
    assert_eq!(report_status("**STATUS**: **done**"), Some("DONE"));
    assert_eq!(report_status("STATUS: BLOCKED\nmore\nSTATUS: DONE"), Some("DONE"));
    assert_eq!(report_status("## WP-3 \u{2014} BLOCKED"), Some("BLOCKED"));
    assert_eq!(report_status("STATUS: DONEISH"), None);
    assert_eq!(report_status("nothing"), None);
    assert_eq!(wp_name("WP-12.md"), Some(("12".into(), false)));
    assert_eq!(wp_name("WP-12-report.md"), Some(("12".into(), true)));
    assert_eq!(wp_name("WP-12.report.md"), Some(("12".into(), true)));
    assert_eq!(wp_name("notes.md"), None);
    assert_eq!(wp_name("WP-.md"), None);
}

#[test]
fn the_reply_joins_pipeline_work_packages_panes_and_diffs_without_paths() {
    let dir = temp_dir("pipe-reply");
    let root = dir.join("api");
    std::fs::create_dir_all(root.join(".planning").join("wp")).unwrap();
    std::fs::write(root.join(".planning").join("pipeline.json"), r#"{"status":"running","phases":[{"id":"w1","status":"running"}]}"#).unwrap();
    std::fs::write(root.join(".planning").join("wp").join("WP-3.md"), "spec").unwrap();
    std::fs::write(root.join(".planning").join("wp").join("WP-3-report.md"), "STATUS: PARTIAL").unwrap();
    std::fs::write(root.join(".planning").join("wp").join("WP-5.md"), "spec").unwrap();
    let root_s = root.to_string_lossy().to_string();
    let host = TestHost::default();
    *lock(&host.viewer) = Some(Box::new(|_, channel, args, _| match channel {
        "ccm:log-refs" => json!({ "raw": { "ok": true, "local": [{ "name": "main" }, { "name": "wp/5-api" }] } }),
        "ccm:wt-compare" if args[0]["branch"] == "wp/3-ui" => json!({ "raw": { "ok": true, "files": 2, "added": 10, "removed": 1, "ahead": 1, "merged": false } }),
        _ => json!({ "raw": { "ok": false } }),
    }));
    let v = reply(&host, "owner", Some(&summary(&root_s)));
    let p = &v["raw"]["projects"][0];
    assert_eq!(p["name"], "api");
    assert_eq!(p["pane"], "p1");
    assert_eq!(p["pipelines"][0]["phases"][0]["id"], "w1");
    let wps = p["wps"].as_array().unwrap();
    assert_eq!(wps.len(), 2);
    assert_eq!(wps[0], json!({ "n": "3", "spec": true, "report": "PARTIAL", "pane": "p2", "waiting": true, "diff": { "files": 2, "added": 10, "removed": 1, "ahead": 1, "merged": false } }));
    assert_eq!(wps[1], json!({ "n": "5", "spec": true }));
    assert!(!v.to_string().contains(&root_s));
    assert_eq!(reply(&host, "owner", None), json!({ "error": "offline" }));
    let none = reply(&host, "owner", Some(&json!({ "tabs": [{ "panes": [{ "key": "p9", "kind": "term", "agent": "claude", "cwd": "/nope/x" }] }] })));
    assert_eq!(none["raw"]["projects"], json!([]));
}

#[test]
fn oversized_or_linked_files_are_skipped() {
    let dir = temp_dir("pipe-big");
    std::fs::create_dir_all(dir.join(".planning")).unwrap();
    std::fs::write(dir.join(".planning").join("pipeline.json"), format!("{{\"phases\":[{{\"id\":\"a\"}}],\"pad\":\"{}\"}}", "x".repeat(70_000))).unwrap();
    assert!(read_pipelines(&dir.to_string_lossy()).is_empty());
}
