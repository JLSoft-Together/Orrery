use super::*;

const TOKEN: &str = "0123456789abcdef0123456789abcdef";
const SHA: &str = "ae173b3c2c7710e20734056c6a3bddc58ac60dbfcb6fdabd5c240a9a60857b0e";
const JIN_CLASS: &str = "vn.jinvu.agent.Main";
const JIN_KILL: &str = r"^[^ ]*app_process[^ ]* / vn\.jinvu\.agent\.Main( |$)";

fn info(sha: &str) -> HelloInfo {
    HelloInfo { agent_ver: "1".into(), sha: sha.into(), sdk: 34, caps: 0, screen_w: 0, screen_h: 0, rotation: 0 }
}

fn matches(pattern: &str, cmdline: &str) -> bool {
    regex::Regex::new(pattern).unwrap().is_match(cmdline)
}

#[test]
fn start_command_uses_orrery_names_and_carries_no_token() {
    assert_eq!(
        start_command(SHA).unwrap(),
        format!("CLASSPATH=/data/local/tmp/orrery-agent.dex setsid nohup app_process / dev.orrery.agent.Main --sha {SHA} >/dev/null 2>&1 &")
    );
    assert!(start_command("zz").is_err());
    assert!(start_command("abc; rm -rf /").is_err());
}

#[test]
fn sha256sum_parsing_and_push_decision() {
    let out = format!("{}  /data/local/tmp/orrery-agent.dex\n", SHA.to_uppercase());
    let remote = parse_sha256sum(&out);
    assert_eq!(remote.as_deref(), Some(SHA));
    assert!(!needs_push(remote.as_deref(), SHA));
    assert!(needs_push(None, SHA));
    assert!(needs_push(Some(&"0".repeat(64)), SHA));
    assert_eq!(parse_sha256sum(""), None);
    assert_eq!(parse_sha256sum("sha256sum: /data/local/tmp/orrery-agent.dex: No such file"), None);
}

#[test]
fn plan_follows_probe() {
    assert_eq!(plan(Probe::Absent, SHA, false), Plan::Start);
    assert_eq!(plan(Probe::Rejected, SHA, false), Plan::Kill);
    assert_eq!(plan(Probe::Running(&info(SHA)), SHA, false), Plan::Reuse);
    assert_eq!(plan(Probe::Running(&info(&SHA.to_uppercase())), SHA, false), Plan::Reuse);
    assert_eq!(plan(Probe::Running(&info(&"1".repeat(64))), SHA, false), Plan::Replace);
    assert_eq!(plan(Probe::Running(&info(&"1".repeat(64))), SHA, true), Plan::Reuse);
    assert_eq!(plan(Probe::Rejected, SHA, true), Plan::Kill);
}

#[test]
fn only_a_whole_token_is_accepted() {
    assert_eq!(parse_token(&format!("{}\n", TOKEN.to_uppercase())).as_deref(), Some(TOKEN));
    assert_eq!(parse_token("cat: no such file"), None);
    assert_eq!(parse_token(&TOKEN[1..]), None);
}

#[test]
fn kill_pattern_spares_parent_shell() {
    assert_eq!(kill_pattern(), r"^[^ ]*app_process[^ ]* / dev\.orrery\.agent\.Main( |$)");
    assert_eq!(kill_command(), r"pkill -f '^[^ ]*app_process[^ ]* / dev\.orrery\.agent\.Main( |$)' 2>/dev/null; true");
    let p = kill_pattern();
    assert!(matches(&p, &format!("app_process / dev.orrery.agent.Main --sha {SHA}")));
    assert!(matches(&p, "/system/bin/app_process64 / dev.orrery.agent.Main"));
    assert!(!matches(&p, &format!("sh -c {}", launch_command(SHA).unwrap())));
    assert!(!matches(&p, &format!("/system/bin/sh -c {}", kill_command())));
    assert!(!matches(&p, &format!("pkill -f {p}")));
    assert!(!matches(&p, "app_process / dev.orrery.agent.MainOther"));
}

#[test]
fn kill_patterns_do_not_cross_with_jin_tools() {
    let ours = format!("app_process / {MAIN_CLASS} --sha {SHA}");
    let theirs = format!("app_process / {JIN_CLASS} --token {TOKEN} --sha {SHA}");
    assert!(matches(JIN_KILL, &theirs));
    assert!(!matches(JIN_KILL, &ours));
    assert!(!matches(&kill_pattern(), &theirs));
    assert!(!launch_command(SHA).unwrap().contains("jin"));
}

#[test]
fn launch_kills_before_start() {
    let launch = launch_command(SHA).unwrap();
    let kill = launch.find(&kill_command()).unwrap();
    let start = launch.find(&start_command(SHA).unwrap()).unwrap();
    assert_eq!(kill, 0);
    assert!(kill < start);
    assert!(launch.ends_with(" &"));
    assert!(launch_command("bad").is_err());
}

#[test]
fn ready_requires_matching_sha() {
    assert!(sha_matches(Some(&info(SHA)), SHA));
    assert!(sha_matches(Some(&info(&SHA.to_uppercase())), SHA));
    assert!(!sha_matches(Some(&info(&"1".repeat(64))), SHA));
    assert!(!sha_matches(None, SHA));
}
