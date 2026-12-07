use std::path::Path;

const CLAUDE_AUTH_VARS: [&str; 4] = ["ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN", "CLAUDE_CODE_OAUTH_TOKEN", "AWS_BEARER_TOKEN_BEDROCK"];
const CODEX_AUTH_VARS: [&str; 2] = ["OPENAI_API_KEY", "CODEX_API_KEY"];
const HEADERS_VAR: &str = "ANTHROPIC_CUSTOM_HEADERS";
const AUTH_HEADER_MARKS: [&str; 3] = ["authorization", "x-api-key", "bearer"];

pub fn account_home_var(preset: &str) -> Option<&'static str> {
    match preset {
        "claude" => Some("CLAUDE_CONFIG_DIR"),
        "codex" => Some("CODEX_HOME"),
        _ => None,
    }
}

fn is_auth_var(preset: &str, key: &str, value: &str) -> bool {
    let list: &[&str] = match preset {
        "claude" => &CLAUDE_AUTH_VARS,
        "codex" => &CODEX_AUTH_VARS,
        _ => return false,
    };
    if list.iter().any(|v| key.eq_ignore_ascii_case(v)) {
        return true;
    }
    let lower = value.to_ascii_lowercase();
    preset == "claude" && key.eq_ignore_ascii_case(HEADERS_VAR) && AUTH_HEADER_MARKS.iter().any(|m| lower.contains(m))
}

pub fn with_account_home(preset: &str, vars: Vec<(String, String)>, home: &Path) -> Vec<(String, String)> {
    let Some(var) = account_home_var(preset) else { return vars };
    let mut out: Vec<(String, String)> = drop_auth_env(preset, vars).into_iter().filter(|(k, _)| !k.eq_ignore_ascii_case(var)).collect();
    out.push((var.to_owned(), home.to_string_lossy().into_owned()));
    out
}

pub fn drop_auth_env(preset: &str, vars: Vec<(String, String)>) -> Vec<(String, String)> {
    vars.into_iter().filter(|(k, v)| !is_auth_var(preset, k, v)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_auth_env_is_dropped_per_preset_and_the_rest_is_kept() {
        let vars = |v: &[(&str, &str)]| v.iter().map(|(k, x)| ((*k).to_owned(), (*x).to_owned())).collect::<Vec<_>>();
        let keys = |v: Vec<(String, String)>| v.into_iter().map(|(k, _)| k).collect::<Vec<_>>();
        let input = vars(&[
            ("PATH", "/bin"),
            ("anthropic_api_key", "sk"),
            ("ANTHROPIC_AUTH_TOKEN", "t"),
            ("CLAUDE_CODE_OAUTH_TOKEN", "o"),
            ("AWS_BEARER_TOKEN_BEDROCK", "b"),
            ("ANTHROPIC_CUSTOM_HEADERS", "X-Trace: 1"),
            ("OPENAI_API_KEY", "oa"),
            ("CODEX_API_KEY", "c"),
            ("ANTHROPIC_BASE_URL", "http://x"),
        ]);
        assert_eq!(keys(drop_auth_env("claude", input.clone())), ["PATH", "ANTHROPIC_CUSTOM_HEADERS", "OPENAI_API_KEY", "CODEX_API_KEY", "ANTHROPIC_BASE_URL"]);
        assert_eq!(keys(drop_auth_env("codex", input.clone())), ["PATH", "anthropic_api_key", "ANTHROPIC_AUTH_TOKEN", "CLAUDE_CODE_OAUTH_TOKEN", "AWS_BEARER_TOKEN_BEDROCK", "ANTHROPIC_CUSTOM_HEADERS", "ANTHROPIC_BASE_URL"]);
        assert_eq!(drop_auth_env("shell", input.clone()), input);
        for bad in ["Authorization: Bearer x", "X-API-Key: k", "foo: BEARER y"] {
            assert!(drop_auth_env("claude", vars(&[("ANTHROPIC_CUSTOM_HEADERS", bad)])).is_empty(), "{bad}");
        }
    }

    #[test]
    fn the_account_home_replaces_any_inherited_value_and_other_presets_are_untouched() {
        let vars = vec![("claude_config_dir".to_owned(), "/old".to_owned()), ("ANTHROPIC_API_KEY".to_owned(), "k".to_owned()), ("PATH".to_owned(), "/bin".to_owned())];
        let out = with_account_home("claude", vars.clone(), Path::new("/acc/home"));
        assert_eq!(out, vec![("PATH".to_owned(), "/bin".to_owned()), ("CLAUDE_CONFIG_DIR".to_owned(), "/acc/home".to_owned())]);
        let codex = with_account_home("codex", vars.clone(), Path::new("/acc/home"));
        assert!(codex.contains(&("CODEX_HOME".to_owned(), "/acc/home".to_owned())) && codex.iter().any(|(k, _)| k == "ANTHROPIC_API_KEY"));
        assert_eq!(with_account_home("shell", vars.clone(), Path::new("/acc/home")), vars);
    }

    #[test]
    fn only_agent_presets_have_an_account_home_var() {
        assert_eq!(account_home_var("claude"), Some("CLAUDE_CONFIG_DIR"));
        assert_eq!(account_home_var("codex"), Some("CODEX_HOME"));
        assert_eq!(account_home_var("shell"), None);
    }
}
