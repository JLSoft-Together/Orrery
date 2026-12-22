use core_store::extra::ToolStats;
use core_vm::history::tool_stats::{ExtInventory, mcp_tool_name, unused_items};
use serde_json::json;

fn unused_names(configured: &[&str], used: &[&str]) -> Vec<String> {
    let status: ExtInventory = serde_json::from_value(json!({ "configured": configured.iter().map(|n| json!({ "name": n, "scopes": ["user"] })).collect::<Vec<_>>(), "skills": { "user": [], "project": [] } })).unwrap();
    let stats: ToolStats = serde_json::from_value(json!({ "days": 30, "project": null, "projects": [], "tools": [], "skills": [], "agents": [], "mcp": [], "used30": { "skills": [], "mcp": used } })).unwrap();
    unused_items(Some(&status), Some(&stats)).into_iter().map(|i| i.name).collect()
}

#[test]
fn plugin_and_connector_names_match_the_tool_prefix() {
    assert_eq!(mcp_tool_name("plugin:github:github"), "plugin_github_github");
    assert_eq!(mcp_tool_name("claude.ai Gmail"), "claude_ai_gmail");
    assert_eq!(mcp_tool_name("my  server"), "my__server");
    assert!(unused_names(&["plugin:github:github", "claude.ai Gmail"], &["plugin_github_github", "claude_ai_Gmail"]).is_empty());
}

#[test]
fn connector_names_collapse_runs_of_separators_like_claude_code() {
    assert_eq!(mcp_tool_name("claude.ai Foo (Bar)"), "claude_ai_foo_bar");
    assert_eq!(mcp_tool_name("claude.ai Foo - Bar!"), "claude_ai_foo_-_bar");
    assert!(unused_names(&["claude.ai Foo (Bar)", "claude.ai Foo - Bar!"], &["claude_ai_Foo_Bar", "claude_ai_Foo_-_Bar"]).is_empty());
    assert_eq!(unused_names(&["claude.ai Other (X)"], &["claude_ai_Foo_Bar"]), ["claude.ai Other (X)"]);
}
