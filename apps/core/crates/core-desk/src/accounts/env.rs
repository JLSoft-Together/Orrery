use std::collections::BTreeMap;

use super::Provider;

pub const CLAUDE_AUTH_VARS: [&str; 6] = ["ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN", "CLAUDE_CODE_OAUTH_TOKEN", "CLAUDE_CODE_OAUTH_REFRESH_TOKEN", "CLAUDE_CODE_OAUTH_SCOPES", "AWS_BEARER_TOKEN_BEDROCK"];
pub const CODEX_AUTH_VARS: [&str; 2] = ["OPENAI_API_KEY", "CODEX_API_KEY"];
pub const HEADERS_VAR: &str = "ANTHROPIC_CUSTOM_HEADERS";
pub const AUTH_HEADER_MARKS: [&str; 3] = ["authorization", "x-api-key", "bearer"];

pub fn auth_vars(provider: Provider) -> &'static [&'static str] {
    match provider {
        Provider::Claude => &CLAUDE_AUTH_VARS,
        Provider::Codex => &CODEX_AUTH_VARS,
    }
}

pub fn is_auth_var(provider: Provider, key: &str, value: &str) -> bool {
    if auth_vars(provider).iter().any(|v| key.eq_ignore_ascii_case(v)) {
        return true;
    }
    let lower = value.to_ascii_lowercase();
    provider == Provider::Claude && key.eq_ignore_ascii_case(HEADERS_VAR) && AUTH_HEADER_MARKS.iter().any(|m| lower.contains(m))
}

pub fn drop_auth(provider: Provider, vars: Vec<(String, String)>) -> Vec<(String, String)> {
    vars.into_iter().filter(|(k, v)| !is_auth_var(provider, k, v)).collect()
}

pub fn account_env(provider: Provider, mut env: BTreeMap<String, String>, home: Option<&std::path::Path>) -> BTreeMap<String, String> {
    let Some(h) = home else { return env };
    env.retain(|k, v| !is_auth_var(provider, k, v) && !k.eq_ignore_ascii_case(provider.env_var()));
    env.insert(provider.env_var().to_string(), h.to_string_lossy().into_owned());
    env
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(v: &[(&str, &str)]) -> BTreeMap<String, String> {
        v.iter().map(|(k, x)| ((*k).to_owned(), (*x).to_owned())).collect()
    }

    #[test]
    fn account_env_drops_auth_and_replaces_the_home_but_the_system_keeps_everything() {
        let base = map(&[
            ("PATH", "/bin"),
            ("anthropic_api_key", "sk"),
            ("CLAUDE_CODE_OAUTH_TOKEN", "o"),
            ("CLAUDE_CODE_OAUTH_REFRESH_TOKEN", "r"),
            ("CLAUDE_CODE_OAUTH_SCOPES", "s"),
            ("ANTHROPIC_CUSTOM_HEADERS", "Authorization: Bearer x"),
            ("claude_config_dir", "/old"),
            ("OPENAI_API_KEY", "oa"),
        ]);
        let home = std::path::Path::new("/acc/home");
        let out = account_env(Provider::Claude, base.clone(), Some(home));
        assert_eq!(out.keys().map(String::as_str).collect::<Vec<_>>(), ["CLAUDE_CONFIG_DIR", "OPENAI_API_KEY", "PATH"]);
        assert_eq!(out["CLAUDE_CONFIG_DIR"], "/acc/home");
        let codex = account_env(Provider::Codex, base.clone(), Some(home));
        assert!(!codex.contains_key("OPENAI_API_KEY") && codex.contains_key("anthropic_api_key") && codex["CODEX_HOME"] == "/acc/home");
        assert_eq!(account_env(Provider::Claude, base.clone(), None), base);
        assert!(!is_auth_var(Provider::Claude, HEADERS_VAR, "X-Trace: 1"));
        assert!(is_auth_var(Provider::Claude, HEADERS_VAR, "x-API-key: k"));
    }
}
