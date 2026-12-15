use core_vm::agent_tools::ctx::{clamp_context_warn, kb, measured, serialize_warned, CONTEXT_WARN_DEFAULT, CONTEXT_WARN_MAX};
use core_vm::agent_tools::perm_rule::{is_risky_perm_rule, parse_perm_rule, perm_rule_covered};
use core_vm::agent_tools::plan::{is_plan_file, PLAN_MAX_FILES};
use core_vm::agent_tools::resume::reset_label;
use core_vm::agent_tools::turn_review::{cp_label, parse_cp_label};
use serde_json::json;

#[test]
fn serialize_warned_keeps_the_newest_200_in_insertion_order() {
    let ids: Vec<String> = (0..250).map(|i| format!("t{i}")).collect();
    let out: Vec<String> = serde_json::from_str(&serialize_warned(&ids)).unwrap();
    assert_eq!(out.len(), 200);
    assert_eq!(out.first().map(String::as_str), Some("t50"));
    assert_eq!(out.last().map(String::as_str), Some("t249"));
}

#[test]
fn reset_label_uses_the_local_day_and_vi_weekdays() {
    let at = 1_793_309_400_000.0;
    let vn = |_: f64| 420;
    assert_eq!(reset_label(at, at - 3_600_000.0, "en-GB", vn), "04:30");
    assert_eq!(reset_label(at, at - 86_400_000.0, "en-GB", vn), "Fri 04:30");
    assert_eq!(reset_label(at, at - 86_400_000.0, "vi-VN", vn), "Thứ 6 04:30");
}

#[test]
fn context_values_never_invent_tokens() {
    assert_eq!(kb(1536.0), "1.5");
    assert_eq!(kb(20_480.0), "20");
    assert_eq!(serde_json::to_value(measured(None)).unwrap(), json!({}));
    let m = measured(Some(&json!({ "contextTokens": 1200, "token": "sk-x" })));
    assert_eq!(serde_json::to_value(m).unwrap(), json!({ "now": 1200 }));
    assert_eq!(clamp_context_warn(f64::NAN), CONTEXT_WARN_DEFAULT);
    assert_eq!(clamp_context_warn(9e9), CONTEXT_WARN_MAX);
    assert_eq!(clamp_context_warn(-3.0), 0.0);
}

#[test]
fn plan_files_match_the_web_pattern() {
    assert!(is_plan_file("PLAN-native.md"));
    assert!(is_plan_file("todo-x.MD"));
    assert!(!is_plan_file("PLAN.md"));
    assert!(!is_plan_file("notes-PLAN-x.md"));
    assert_eq!(PLAN_MAX_FILES, 80);
}

#[test]
fn perm_rules_follow_the_shared_parser() {
    assert_eq!(parse_perm_rule(" Bash( npm test ) ").and_then(|r| r.content), Some("npm test".into()));
    assert!(parse_perm_rule("Bash(a(b))").is_none());
    assert!(parse_perm_rule(&format!("A{}", "b".repeat(128))).is_none());
    assert!(is_risky_perm_rule("Bash"));
    assert!(is_risky_perm_rule("Bash(git push:*)"));
    assert!(is_risky_perm_rule("Bash(Rm -rf:*)") == is_risky_perm_rule("Bash(rm -rf:*)"));
    assert!(!is_risky_perm_rule("Bash(npm run lint:*)"));
    assert!(is_risky_perm_rule("Read(**)"));
    assert!(perm_rule_covered("Bash(npm run test:*)", &["Bash(npm run *)".into()]));
    assert!(!perm_rule_covered("Bash(npmx:*)", &["Bash(npm:*)".into()]));
}

#[test]
fn checkpoint_labels_round_trip_terminal_ids() {
    let label = cp_label("after", "t 1/é", "fix: x");
    let p = parse_cp_label(&label);
    assert_eq!((p.kind.as_str(), p.title.as_str(), p.terminal_id.as_deref()), ("after", "fix: x", Some("t 1/é")));
    let old = parse_cp_label("manual");
    assert_eq!((old.kind.as_str(), old.title.as_str(), old.terminal_id), ("manual", "", None));
}
