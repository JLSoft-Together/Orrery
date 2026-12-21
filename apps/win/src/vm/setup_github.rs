use serde_json::{Value, json};

pub const LIST: &str = "ccm:gh-accounts";
pub const ADD: &str = "ccm:gh-account-add";
pub const REMOVE: &str = "ccm:gh-account-remove";
pub const DEFAULT: &str = "ccm:gh-account-default";
pub const TOKEN_URL: &str = "https://github.com/settings/tokens/new?scopes=repo,read:org,workflow&description=Orrery";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GhRow {
    pub id: String,
    pub login: String,
    pub name: Option<String>,
    pub scopes: Vec<String>,
    pub default: bool,
}

pub fn rows(v: &Value) -> Vec<GhRow> {
    v.get("accounts")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|r| {
                    let s = |k: &str| r.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned);
                    Some(GhRow {
                        id: s("id")?,
                        login: s("login")?,
                        name: s("name"),
                        scopes: r.get("scopes").and_then(Value::as_array).map(|l| l.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default(),
                        default: r.get("isDefault").and_then(Value::as_bool).unwrap_or(false),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

impl GhRow {
    pub fn scope_text(&self) -> Option<String> {
        (!self.scopes.is_empty()).then(|| self.scopes.join(", "))
    }
}

pub fn token_args(token: &str) -> Vec<Value> {
    vec![json!(token)]
}

pub fn id_args(id: &str) -> Vec<Value> {
    vec![json!(id)]
}

pub fn silent(code: &str) -> bool {
    code == "cancelled"
}

pub fn err_key(code: &str) -> &'static str {
    match code {
        "invalid" => "w9.gh.err.invalid",
        "no-keychain" => "w9.gh.err.keychain",
        "network" => "w9.gh.err.network",
        "not-found" => "w9.gh.err.notFound",
        _ => "w9.gh.err.failed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_parse_and_drop_broken_entries() {
        let v = json!({"ok": true, "accounts": [
            {"id": "a", "login": "jin", "name": "Jin", "scopes": ["repo", "workflow"], "addedAt": 1, "isDefault": true},
            {"id": "b", "login": "", "isDefault": false},
            {"id": "c", "login": "bot", "scopes": null}
        ]});
        let r = rows(&v);
        assert_eq!(r.len(), 2);
        assert!(r[0].default && !r[1].default);
        assert_eq!(r[0].scope_text().as_deref(), Some("repo, workflow"));
        assert_eq!(r[1].scope_text(), None);
        assert!(rows(&json!({"ok": false, "error": "x"})).is_empty());
    }

    #[test]
    fn errors_and_args() {
        assert!(silent("cancelled") && !silent("invalid"));
        assert_eq!(err_key("no-keychain"), "w9.gh.err.keychain");
        assert_eq!(err_key("?"), "w9.gh.err.failed");
        assert_eq!(token_args("t"), vec![json!("t")]);
        assert_eq!(id_args("a"), vec![json!("a")]);
    }
}
