use crate::vm::run_dto::RunConfig;
use core_vm::run::crash::redact_line;

pub const HIDDEN: &str = "********";
const SHOWN_MAX: usize = 400;

#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub config: RunConfig,
    pub imported: bool,
    pub clash: bool,
}

pub fn classify(found: Vec<RunConfig>, have: &[RunConfig]) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = Vec::new();
    for config in &found {
        if out.iter().any(|c| c.config.id == config.id) {
            continue;
        }
        let imported = have.iter().any(|h| h.id == config.id);
        let clash = !imported && (have.iter().any(|h| h.name == config.name) || found.iter().any(|o| o.id != config.id && o.name == config.name));
        out.push(Candidate { config: config.clone(), imported, clash });
    }
    out
}

fn tokens(text: &str) -> Vec<String> {
    let (mut out, mut cur, mut quote) = (Vec::new(), String::new(), None::<char>);
    for c in text.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c.is_whitespace() => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn secret_name(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    ["key", "token", "secret", "pass", "auth", "credential"].iter().any(|w| low.contains(w))
}

fn assignment(token: &str) -> bool {
    let name = token.split('=').next().unwrap_or("").trim_start_matches(['"', '\'']);
    !name.is_empty() && name.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

fn hide_value(token: &str, after_define: bool) -> Option<String> {
    let eq = token.find('=')?;
    let head = &token[..eq];
    if head == "--dart-define" || head.starts_with("-P") || head.starts_with("-D") {
        let cut = if head == "--dart-define" { token[eq + 1..].find('=').map(|i| eq + 1 + i) } else { Some(eq) };
        return Some(cut.map_or_else(|| format!("{head}={HIDDEN}"), |c| format!("{}={HIDDEN}", &token[..c])));
    }
    (after_define || assignment(token) || secret_name(head)).then(|| format!("{head}={HIDDEN}"))
}

pub fn mask_command(text: &str) -> String {
    let mut out = Vec::new();
    let mut previous = String::new();
    for token in tokens(text) {
        let after_define = previous == "--dart-define";
        let after_secret = previous.starts_with('-') && !previous.contains('=') && secret_name(&previous);
        let shown = if after_secret && !token.starts_with('-') { HIDDEN.to_owned() } else { hide_value(&token, after_define).unwrap_or_else(|| token.clone()) };
        previous = token;
        out.push(shown);
    }
    redact_line(&out.join(" "), SHOWN_MAX)
}

pub fn summary(c: &RunConfig) -> String {
    let mut parts: Vec<String> = match c.config_type.as_str() {
        "flutter" => vec![c.entrypoint.clone(), c.mode.clone(), c.flavor.clone(), mask_command(&c.args), mask_command(&c.attach_args)],
        "android" => vec![c.module.clone(), c.variant.clone(), mask_command(&c.args)],
        _ => vec![mask_command(&c.command)],
    };
    parts.extend(c.env.keys().map(|k| format!("{k}={HIDDEN}")));
    parts.extend(c.before_launch.iter().map(|b| mask_command(b)));
    parts.retain(|p| !p.is_empty());
    parts.join(" | ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(id: &str, name: &str) -> RunConfig {
        RunConfig { id: id.into(), name: name.into(), config_type: "flutter".into(), ..Default::default() }
    }

    #[test]
    fn marks_imported_and_name_clashes() {
        let got = classify(vec![cfg("imp-1", "main"), cfg("imp-2", "dev"), cfg("imp-3", "x"), cfg("imp-3", "x")], &[cfg("imp-1", "main"), cfg("mine", "dev")]);
        assert_eq!(got.iter().map(|c| (c.imported, c.clash)).collect::<Vec<_>>(), [(true, false), (false, true), (false, false)]);
    }

    #[test]
    fn secrets_in_args_and_env_never_show() {
        let mut c = cfg("imp-1", "m");
        c.args = r#"--dart-define=API=abc123 --dart-define "PIN=9 9 secretpart" -PstorePassword=hunter2 --token tk-987 --dart-define-from-file=env.json"#.into();
        c.env.insert("STRIPE".into(), "sk_live_zzz".into());
        c.before_launch = vec!["API_KEY=qwerty ./prep.sh".into()];
        let s = summary(&c);
        for leak in ["abc123", "secretpart", "hunter2", "tk-987", "sk_live_zzz", "qwerty"] {
            assert!(!s.contains(leak), "{leak} leaked in {s}");
        }
        assert!(s.contains("API=********") && s.contains("STRIPE=********") && s.contains("./prep.sh"));
    }
}
