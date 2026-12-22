use core_vm::text::mask_secrets;
use serde_json::{Value, json};

pub const HOOKS_LIST: &str = "ccm:hooks-list";
pub const HOOKS_TOGGLE: &str = "ccm:hooks-toggle";
pub const HOOKS_TEST: &str = "ccm:hooks-test";
pub const EXT_STATUS: &str = "ccm:ext-status";
pub const EXT_MCP: &str = "ccm:ext-mcp";
pub const OUTPUT_MAX: usize = 4000;
pub const TEXT_MAX: usize = 200;
pub const HOOK_ROWS_MAX: usize = 200;

const ERRORS: [&str; 13] = ["invalid", "unavailable", "notFound", "readOnly", "orrery", "unreadable", "changed", "cancelled", "denied", "busy", "failed", "notTestable", "spawn"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtError(pub String);

impl ExtError {
    pub fn key(&self) -> String {
        let code = if ERRORS.contains(&self.0.as_str()) { self.0.as_str() } else { "failed" };
        format!("w6.ext.err.{code}")
    }

    pub fn silent(&self) -> bool {
        self.0 == "cancelled"
    }
}

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or_default().to_owned()
}

fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}

fn strings(v: &Value, k: &str) -> Vec<String> {
    v.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

fn cut(text: &str, max: usize) -> String {
    if text.chars().count() <= max { text.to_owned() } else { format!("{}...", text.chars().take(max).collect::<String>()) }
}

fn failure(v: &Value) -> Option<ExtError> {
    (v.get("ok") == Some(&Value::Bool(false))).then(|| ExtError(s(v, "error")))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HookView {
    pub id: String,
    pub event: String,
    pub matcher: Option<String>,
    pub kind: String,
    pub text: String,
    pub source: String,
    pub plugin: Option<String>,
    pub orrery: bool,
    pub enabled: bool,
    pub toggleable: bool,
    pub testable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HooksModel {
    pub rows: Vec<HookView>,
    pub disable_all: bool,
    pub unreadable: Vec<String>,
}

pub fn parse_hooks(v: &Value) -> Result<HooksModel, ExtError> {
    if let Some(e) = failure(v) {
        return Err(e);
    }
    let rows = v
        .get("rows")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .take(HOOK_ROWS_MAX)
                .map(|r| HookView {
                    id: s(r, "id"),
                    event: s(r, "event"),
                    matcher: r.get("matcher").and_then(Value::as_str).filter(|m| !m.is_empty()).map(str::to_owned),
                    kind: s(r, "type"),
                    text: cut(&mask_secrets(&s(r, "text"), "", ""), TEXT_MAX),
                    source: s(r, "source"),
                    plugin: r.get("plugin").and_then(Value::as_str).map(str::to_owned),
                    orrery: b(r, "orrery"),
                    enabled: b(r, "enabled"),
                    toggleable: b(r, "toggleable"),
                    testable: b(r, "testable"),
                })
                .filter(|r| !r.id.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let unreadable = v.get("files").and_then(Value::as_array).map(|a| a.iter().filter(|f| s(f, "state") == "unreadable").map(|f| s(f, "source")).collect()).unwrap_or_default();
    Ok(HooksModel { rows, disable_all: b(v, "disableAll"), unreadable })
}

fn in_project(mut req: Value, dir: Option<&str>) -> Vec<Value> {
    if let Some(d) = dir {
        req["dir"] = json!(d);
    }
    vec![req]
}

pub fn project_dir(cwd: Option<String>, home: Option<&std::path::Path>) -> Option<String> {
    cwd.filter(|c| std::path::Path::new(c).is_dir() && home != Some(std::path::Path::new(c)))
}

pub fn toggle_args(id: &str, on: bool, dir: Option<&str>) -> Vec<Value> {
    in_project(json!({ "id": id, "on": on }), dir)
}

pub fn test_args(id: &str, dir: Option<&str>) -> Vec<Value> {
    in_project(json!({ "id": id }), dir)
}

pub fn parse_toggled(v: &Value) -> Result<(), ExtError> {
    failure(v).map_or(Ok(()), Err)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    pub ok: bool,
    pub code: Option<i64>,
    pub timed_out: bool,
    pub ms: u64,
    pub output: String,
    pub truncated: bool,
}

pub fn parse_ran(v: &Value) -> Result<Ran, ExtError> {
    if let Some(e) = failure(v) {
        return Err(e);
    }
    let joined = [s(v, "stdout"), s(v, "stderr")].into_iter().filter(|t| !t.trim().is_empty()).collect::<Vec<_>>().join("\n");
    let masked = mask_secrets(&joined, "", "");
    Ok(Ran {
        ok: b(v, "ok"),
        code: v.get("code").and_then(Value::as_i64),
        timed_out: b(v, "timedOut"),
        ms: v.get("ms").and_then(Value::as_u64).unwrap_or(0),
        truncated: b(v, "truncated") || masked.chars().count() > OUTPUT_MAX,
        output: cut(&masked, OUTPUT_MAX),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginView {
    pub id: String,
    pub scope: String,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusView {
    pub cli: bool,
    pub node: bool,
    pub uv: bool,
    pub docker: bool,
    pub plugins: Vec<PluginView>,
    pub marketplaces: usize,
    pub configured: usize,
    pub user_skills: usize,
    pub project_skills: usize,
}

pub fn parse_status(v: &Value) -> Option<StatusView> {
    if v.is_null() || !v.is_object() {
        return None;
    }
    let pre = v.get("prereqs").cloned().unwrap_or(Value::Null);
    let skills = v.get("skills").cloned().unwrap_or(Value::Null);
    let plugins = v
        .get("plugins")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|p| PluginView { id: s(p, "id"), scope: s(p, "scope"), enabled: b(p, "enabled") }).filter(|p| !p.id.is_empty()).collect())
        .unwrap_or_default();
    Some(StatusView {
        cli: b(v, "cli"),
        node: b(&pre, "node"),
        uv: b(&pre, "uv"),
        docker: b(&pre, "docker"),
        plugins,
        marketplaces: strings(v, "marketplaces").len(),
        configured: v.get("configured").and_then(Value::as_array).map_or(0, Vec::len),
        user_skills: strings(&skills, "user").len(),
        project_skills: strings(&skills, "project").len(),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpView {
    pub name: String,
    pub state: String,
    pub scopes: Vec<String>,
    pub plugin: Option<String>,
}

pub fn parse_mcp(v: &Value) -> Vec<McpView> {
    v.get("servers")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|m| McpView { name: s(m, "name"), state: s(m, "state"), scopes: strings(m, "scopes"), plugin: m.get("plugin").and_then(Value::as_str).map(str::to_owned) }).filter(|m| !m.name.is_empty()).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed() -> Value {
        json!({"ok": true, "dir": null, "disableAll": false,
            "files": [{"source": "user", "state": "ok"}, {"source": "project", "state": "unreadable"}],
            "rows": [
                {"id": "u:0", "event": "PreToolUse", "matcher": "Bash", "type": "command", "text": "echo ghp_abcdefghijklmnopqrstuvwxyz0123456789", "timeout": null, "async": false, "source": "user", "orrery": false, "enabled": true, "toggleable": true, "testable": true},
                {"id": "", "event": "x"},
                {"id": "p:1", "event": "Stop", "type": "command", "text": "run", "source": "plugin", "plugin": "tools", "orrery": true, "enabled": false, "toggleable": false, "testable": false}
            ]})
    }

    #[test]
    fn hooks_parse_mask_and_skip_empty_ids() {
        let m = parse_hooks(&listed()).unwrap();
        assert_eq!(m.rows.len(), 2);
        assert!(!m.rows[0].text.contains("ghp_abcdefghijklmnop"));
        assert_eq!(m.rows[0].matcher.as_deref(), Some("Bash"));
        assert!(m.rows[1].orrery && !m.rows[1].toggleable);
        assert_eq!(m.unreadable, ["project"]);
        assert!(!m.disable_all);
    }

    #[test]
    fn failures_map_to_i18n_keys() {
        let e = parse_hooks(&json!({"ok": false, "error": "readOnly"})).unwrap_err();
        assert_eq!(e.key(), "w6.ext.err.readOnly");
        assert_eq!(ExtError("weird".into()).key(), "w6.ext.err.failed");
        assert!(ExtError("cancelled".into()).silent());
        assert_eq!(parse_toggled(&json!({"ok": true})), Ok(()));
        assert!(parse_toggled(&json!({"ok": false, "error": "busy"})).is_err());
    }

    #[test]
    fn args_are_plain_objects() {
        assert_eq!(toggle_args("u:0", false, None), vec![json!({"id": "u:0", "on": false})]);
        assert_eq!(toggle_args("p:0", true, Some("/p")), vec![json!({"id": "p:0", "on": true, "dir": "/p"})]);
        let here = std::env::temp_dir();
        let text = here.to_string_lossy().into_owned();
        assert_eq!(project_dir(Some(text.clone()), None), Some(text.clone()));
        assert_eq!(project_dir(Some(text), Some(&here)), None);
        assert_eq!(project_dir(Some("/definitely/not/here".into()), None), None);
        assert_eq!(test_args("u:0", None), vec![json!({"id": "u:0"})]);
    }

    #[test]
    fn ran_masks_output_and_caps_it() {
        let v = json!({"ok": true, "code": 0, "timedOut": false, "ms": 12, "stdout": "token ghp_abcdefghijklmnopqrstuvwxyz0123456789", "stderr": "", "truncated": false});
        let r = parse_ran(&v).unwrap();
        assert!(!r.output.contains("ghp_abcdefghijklmnop"));
        assert_eq!((r.code, r.ms), (Some(0), 12));
        let big = json!({"ok": true, "code": null, "timedOut": true, "ms": 1, "stdout": "a ".repeat(OUTPUT_MAX), "stderr": "", "truncated": false});
        let r = parse_ran(&big).unwrap();
        assert!(r.truncated && r.timed_out && r.output.chars().count() <= OUTPUT_MAX + 3);
    }

    #[test]
    fn status_and_mcp_parse() {
        let st = parse_status(&json!({"cli": true, "prereqs": {"node": true, "uv": false, "docker": false},
            "plugins": [{"id": "a@m", "scope": "user", "enabled": true}], "marketplaces": ["m"], "configured": [{"name": "x", "scopes": []}],
            "skills": {"user": ["s1", "s2"], "project": []}}))
        .unwrap();
        assert!(st.cli && st.node && !st.uv);
        assert_eq!((st.plugins.len(), st.marketplaces, st.configured, st.user_skills, st.project_skills), (1, 1, 1, 2, 0));
        assert!(parse_status(&Value::Null).is_none());
        let m = parse_mcp(&json!({"at": 1, "servers": [{"name": "fs", "state": "connected", "scopes": ["user"]}, {"name": ""}]}));
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].state, "connected");
    }
}
