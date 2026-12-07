use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::super::login::{Emit, Timing, EVENT_CHANGED, EVENT_LOGIN};
use super::super::status::Bins;
use super::super::store::Store;
use super::super::tests::tmp;
use super::super::Provider;
use super::Service;

type Events = Arc<Mutex<Vec<(String, Value)>>>;

#[derive(Clone, Copy)]
enum Login {
    Ok,
    Hang,
    Listener,
}

fn body(provider: Provider, email: &str, login: Login) -> String {
    let var = provider.env_var();
    let claude = provider == Provider::Claude;
    if cfg!(windows) {
        let verb = if claude { "set V=%~2".to_string() } else { "set V=%~1\r\nif \"%~2\"==\"status\" set V=status".to_string() };
        let st_yes = if claude { format!("echo {{\"loggedIn\":true,\"email\":\"{email}\",\"subscriptionType\":\"max\",\"loginExpiresAt\":1790000000000}}") } else { "echo Logged in using ChatGPT".to_string() };
        let st_no = if claude { "echo {\"loggedIn\":false,\"authMethod\":\"none\"}" } else { "echo Not logged in" };
        let act = match login {
            Login::Ok => format!("ping -n 2 127.0.0.1 >nul\r\necho x>\"%{var}%\\.logged\"\r\necho Login successful.\r\nexit /b 0"),
            Login::Hang => "ping -n 60 127.0.0.1 >nul\r\nexit /b 0".to_string(),
            Login::Listener => "echo Couldn't start the local listener that receives the browser sign-in. 1>&2\r\nexit /b 1".to_string(),
        };
        format!("@echo off\r\n{verb}\r\nif \"%V%\"==\"status\" goto status\r\nif \"%V%\"==\"login\" goto login\r\nif \"%V%\"==\"logout\" goto logout\r\nexit /b 2\r\n:status\r\nif exist \"%{var}%\\.logged\" (\r\n{st_yes}\r\nexit /b 0\r\n)\r\n{st_no}\r\nexit /b 1\r\n:login\r\n{act}\r\n:logout\r\ndel \"%{var}%\\.logged\" >nul 2>nul\r\nexit /b 0\r\n")
    } else {
        let verb = if claude { "V=$2".to_string() } else { "V=$1; [ \"$2\" = status ] && V=status".to_string() };
        let st_yes = if claude { format!("echo '{{\"loggedIn\":true,\"email\":\"{email}\",\"subscriptionType\":\"max\",\"loginExpiresAt\":1790000000000}}'") } else { "echo Logged in using ChatGPT".to_string() };
        let st_no = if claude { "echo '{\"loggedIn\":false}'" } else { "echo Not logged in" };
        let act = match login {
            Login::Ok => format!("sleep 1; echo x > \"${var}/.logged\"; echo Login successful.; exit 0"),
            Login::Hang => "sleep 60; exit 0".to_string(),
            Login::Listener => "echo \"Couldn't start the local listener\" >&2; exit 1".to_string(),
        };
        format!("#!/bin/sh\n{verb}\ncase \"$V\" in\nstatus) if [ -f \"${var}/.logged\" ]; then {st_yes}; exit 0; fi; {st_no}; exit 1;;\nlogin) {act};;\nlogout) rm -f \"${var}/.logged\"; exit 0;;\nesac\nexit 2\n")
    }
}

fn write_bin(dir: &Path, name: &str, provider: Provider, email: &str, login: Login) -> String {
    let file = dir.join(if cfg!(windows) { format!("{name}.cmd") } else { name.to_string() });
    fs::write(&file, body(provider, email, login)).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    }
    file.to_string_lossy().into_owned()
}

struct Rig {
    root: PathBuf,
    shared: PathBuf,
    store: Store,
    svc: Service,
    events: Events,
}

fn timing(deadline_ms: u64) -> Timing {
    Timing { poll: Duration::from_millis(100), deadline: Duration::from_millis(deadline_ms), status_timeout: Duration::from_secs(10), backfill_deadline: Duration::from_millis(100) }
}

fn rig(name: &str, claude: String, codex: String, deadline_ms: u64) -> Rig {
    let root = tmp(name);
    let shared = root.join("shared");
    fs::create_dir_all(&shared).unwrap();
    fs::write(shared.join("settings.json"), "{}").unwrap();
    let store = Store::new(root.join("accounts"));
    let events: Events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    let emit: Emit = Arc::new(move |e, v| sink.lock().unwrap().push((e.to_string(), v)));
    let sh = shared.clone();
    let svc = Service::new(store.clone(), Bins { claude, codex }, emit, timing(deadline_ms), false, Arc::new(move |_| sh.clone()));
    Rig { root, shared, store, svc, events }
}

fn claude_rig(name: &str, email: &str, login: Login, deadline_ms: u64) -> Rig {
    let root = tmp(&format!("{name}-bin"));
    let bin = write_bin(&root, "claude", Provider::Claude, email, login);
    rig(name, bin, "no-such-codex-binary".into(), deadline_ms)
}

fn login_events(r: &Rig) -> Vec<(String, Option<String>)> {
    r.events.lock().unwrap().iter().filter(|(e, _)| e == EVENT_LOGIN).map(|(_, v)| (v["state"].as_str().unwrap().to_string(), v.get("reason").and_then(Value::as_str).map(str::to_string))).collect()
}

fn wait_terminal(r: &Rig) -> (String, Option<String>) {
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(40) {
        if let Some(last) = login_events(r).into_iter().find(|(s, _)| s != "waiting") {
            std::thread::sleep(Duration::from_millis(100));
            return last;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("no terminal login event");
}

fn wait_waiting(r: &Rig) {
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(10) {
        if login_events(r).iter().any(|(s, _)| s == "waiting") {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("never waiting");
}

fn add_id(r: &Rig) -> String {
    r.svc.add(Provider::Claude)["id"].as_str().unwrap().to_string()
}

fn home_of(r: &Rig, id: &str) -> PathBuf {
    r.store.home_of(Provider::Claude, id).unwrap()
}

fn seed(r: &Rig, email: &str, logged: bool) -> String {
    let id = r.store.add_entry(Provider::Claude, email, None, 1.0).unwrap().id;
    let home = home_of(r, &id);
    fs::create_dir_all(&home).unwrap();
    if logged {
        fs::write(home.join(".logged"), "x").unwrap();
    }
    id
}

#[test]
fn login_done_adds_entry_and_lists_email() {
    let r = claude_rig("lg-done", "a@x.io", Login::Ok, 20_000);
    let id = add_id(&r);
    assert_eq!(wait_terminal(&r), ("done".to_string(), None));
    let a = r.store.load().accounts;
    assert_eq!(a.claude.list.len(), 1);
    assert_eq!(a.claude.list[0].id, id);
    assert_eq!(a.claude.list[0].email, "a@x.io");
    assert_eq!(a.claude.list[0].plan.as_deref(), Some("max"));
    assert!(home_of(&r, &id).join(".logged").exists());
    assert!(r.events.lock().unwrap().iter().any(|(e, _)| e == EVENT_CHANGED));
    let list = r.svc.list();
    let item = list["claude"]["list"].as_array().unwrap().iter().find(|v| v["id"] == id.as_str()).unwrap().clone();
    assert_eq!(item["email"], "a@x.io");
    assert_eq!(item["loggedIn"], true);
    assert_eq!(item["plan"], "max");
    assert_eq!(item["homeKey"].as_str().unwrap().len(), 12);
    assert_eq!(item["loginExpiresAt"], 1_790_000_000_000u64);
    assert!(item["loginExpiresAt"].is_u64());
    assert!(list["claude"]["list"][0].get("loginExpiresAt").is_none());
    assert_eq!(list["claude"]["list"][0]["id"], "system");
    assert_eq!(list["codex"]["list"][0]["id"], "system");
    assert_eq!(list["claude"]["pick"], "system");
    let _ = r.shared;
}

#[test]
fn login_duplicate_removes_new_home() {
    let r = claude_rig("lg-dup", "dup@x.io", Login::Ok, 20_000);
    let old = seed(&r, "DUP@x.io", true);
    let id = add_id(&r);
    assert_eq!(wait_terminal(&r), ("duplicate".to_string(), Some("dup@x.io".to_string())));
    assert!(!home_of(&r, &id).exists());
    assert_eq!(r.store.load().accounts.claude.list.len(), 1);
    assert!(home_of(&r, &old).exists());
}

#[test]
fn login_cancel_removes_new_home() {
    let r = claude_rig("lg-cancel", "c@x.io", Login::Hang, 20_000);
    let id = add_id(&r);
    wait_waiting(&r);
    assert!(home_of(&r, &id).exists());
    assert_eq!(r.svc.add(Provider::Claude), Value::Null);
    r.svc.cancel(Provider::Claude, &id);
    assert_eq!(wait_terminal(&r), ("cancelled".to_string(), None));
    assert!(!home_of(&r, &id).exists());
    assert!(r.store.load().accounts.claude.list.is_empty());
}

#[test]
fn login_deadline_fails_with_timeout() {
    let r = claude_rig("lg-timeout", "t@x.io", Login::Hang, 600);
    let id = add_id(&r);
    assert_eq!(wait_terminal(&r), ("failed".to_string(), Some("timeout".to_string())));
    assert!(!home_of(&r, &id).exists());
}

#[test]
fn login_listener_failure_reports_reason() {
    let r = claude_rig("lg-listener", "l@x.io", Login::Listener, 20_000);
    let id = add_id(&r);
    assert_eq!(wait_terminal(&r), ("failed".to_string(), Some("listener".to_string())));
    assert!(!home_of(&r, &id).exists());
}

#[test]
fn login_missing_binary_returns_null_and_leaves_nothing() {
    let r = rig("lg-nobin", "no-such-claude-binary".into(), "no-such-codex-binary".into(), 1_000);
    assert_eq!(r.svc.add(Provider::Claude), Value::Null);
    assert!(login_events(&r).is_empty());
    assert!(!r.root.join("accounts").join("claude").exists() || fs::read_dir(r.root.join("accounts").join("claude")).unwrap().next().is_none());
    let list = r.svc.list();
    assert_eq!(list["claude"]["list"][0]["loggedIn"], false);
    assert_eq!(list["claude"]["list"][0]["email"], Value::Null);
}

#[test]
fn relogin_keeps_home_and_updates_email() {
    let r = claude_rig("lg-relogin", "new@x.io", Login::Ok, 20_000);
    let id = seed(&r, "old@x.io", false);
    assert_eq!(r.svc.relogin(Provider::Claude, &id)["ok"], true);
    assert_eq!(wait_terminal(&r), ("done".to_string(), None));
    assert!(home_of(&r, &id).join(".logged").exists());
    let a = r.store.load().accounts;
    assert_eq!(a.claude.list.len(), 1);
    assert_eq!(a.claude.list[0].email, "new@x.io");
    assert_eq!(r.svc.relogin(Provider::Claude, "zzzzzzzz")["error"], "unknown");
    assert_eq!(r.svc.relogin(Provider::Claude, "system")["error"], "system");
}

#[test]
fn relogin_cancel_keeps_old_home() {
    let r = claude_rig("lg-relogin-cancel", "n@x.io", Login::Hang, 20_000);
    let id = seed(&r, "old@x.io", true);
    assert_eq!(r.svc.relogin(Provider::Claude, &id)["ok"], true);
    wait_waiting(&r);
    assert_eq!(r.svc.remove(Provider::Claude, &id, &[])["error"], "busy");
    r.svc.cancel(Provider::Claude, &id);
    assert_eq!(wait_terminal(&r), ("cancelled".to_string(), None));
    assert!(home_of(&r, &id).join(".logged").exists());
    assert_eq!(r.store.load().accounts.claude.list.len(), 1);
}

#[test]
fn remove_is_blocked_while_in_use() {
    let r = claude_rig("rm-busy", "b@x.io", Login::Ok, 20_000);
    let id = seed(&r, "b@x.io", true);
    let v = r.svc.remove(Provider::Claude, &id, std::slice::from_ref(&id));
    assert_eq!(v["ok"], false);
    assert_eq!(v["error"], "busy");
    assert!(home_of(&r, &id).exists());
    assert_eq!(r.store.load().accounts.claude.list.len(), 1);
    assert_eq!(r.svc.remove(Provider::Claude, "system", &[])["error"], "system");
    assert_eq!(r.svc.remove(Provider::Claude, "qqqqqqqq", &[])["error"], "unknown");
}

#[test]
fn remove_picked_account_falls_back_to_system() {
    let r = claude_rig("rm-pick", "p@x.io", Login::Ok, 20_000);
    let id = seed(&r, "p@x.io", true);
    assert_eq!(r.svc.pick(Provider::Claude, &id)["ok"], true);
    assert_eq!(r.store.load().accounts.claude.pick, id);
    let active = fs::read_to_string(r.store.active_file(Provider::Claude)).unwrap();
    assert!(active.trim().ends_with("home"));
    let v = r.svc.remove(Provider::Claude, &id, &[]);
    assert_eq!(v["ok"], true);
    let a = r.store.load().accounts;
    assert!(a.claude.list.is_empty());
    assert_eq!(a.claude.pick, "system");
    assert!(!home_of(&r, &id).exists());
    assert!(!home_of(&r, &id).parent().unwrap().exists());
    assert_eq!(fs::read_to_string(r.store.active_file(Provider::Claude)).unwrap().trim(), "");
    assert!(r.shared.join("settings.json").exists());
    assert_eq!(r.svc.list()["claude"]["pick"], "system");
}

#[test]
fn pick_auto_resolves_to_first_logged_in_account() {
    let r = claude_rig("pick-auto", "q@x.io", Login::Ok, 20_000);
    let id = seed(&r, "q@x.io", true);
    assert_eq!(r.svc.pick(Provider::Claude, "auto")["ok"], true);
    let g = r.store.load().accounts.claude;
    assert_eq!(g.pick, "auto");
    assert_eq!(g.last_picked, id);
    assert!(fs::read_to_string(r.store.active_file(Provider::Claude)).unwrap().trim().ends_with("home"));
    assert_eq!(r.svc.pick(Provider::Claude, "nope1234")["error"], "unknown");
    assert_eq!(r.svc.pick(Provider::Claude, "system")["ok"], true);
    assert_eq!(fs::read_to_string(r.store.active_file(Provider::Claude)).unwrap().trim(), "");
}

#[test]
fn codex_login_flow_with_fake_binary() {
    let root = tmp("cx-bin");
    let bin = write_bin(&root, "codex", Provider::Codex, "", Login::Ok);
    let r = rig("cx", "no-such-claude-binary".into(), bin, 20_000);
    let id = r.svc.add(Provider::Codex)["id"].as_str().unwrap().to_string();
    assert_eq!(wait_terminal(&r), ("done".to_string(), None));
    let a = r.store.load().accounts;
    assert_eq!(a.codex.list.len(), 1);
    assert_eq!(a.codex.list[0].id, id);
    let list = r.svc.list();
    assert_eq!(list["codex"]["list"][1]["loggedIn"], true);
}

#[test]
fn channel_dispatch_shapes() {
    let r = claude_rig("dispatch", "d@x.io", Login::Ok, 20_000);
    let id = seed(&r, "d@x.io", true);
    let v = super::both(&[Value::from("claude"), Value::from(id.clone()), serde_json::json!([id.clone()])], |p, i| r.svc.remove(p, i, std::slice::from_ref(&id)));
    assert_eq!(v.unwrap()["error"], "busy");
    assert_eq!(super::both(&[Value::from("nope"), Value::from("x")], |_, _| Value::Null).unwrap()["error"], "args");
    assert_eq!(super::provider_of(&serde_json::json!({"provider": "codex"})), Some(Provider::Codex));
}

fn hang_bin(dir: &Path) -> String {
    let file = dir.join(if cfg!(windows) { "hang.cmd" } else { "hang" });
    fs::write(&file, if cfg!(windows) { "@echo off\r\nping -n 60 127.0.0.1 >nul\r\n" } else { "#!/bin/sh\nsleep 60\n" }).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    }
    file.to_string_lossy().into_owned()
}

#[test]
fn status_not_logged_in_reads_json_despite_exit_code() {
    use super::super::status::{claude_status_with, codex_status_with, StatusError};
    let root = tmp("st-fake");
    let bin = write_bin(&root, "claude", Provider::Claude, "s@x.io", Login::Ok);
    let home = root.join("h");
    fs::create_dir_all(&home).unwrap();
    let t = Duration::from_secs(10);
    let s = claude_status_with(&bin, Some(&home), t).unwrap();
    assert!(!s.logged_in);
    assert_eq!(s.email, None);
    fs::write(home.join(".logged"), "x").unwrap();
    let s = claude_status_with(&bin, Some(&home), t).unwrap();
    assert!(s.logged_in);
    assert_eq!(s.email.as_deref(), Some("s@x.io"));
    assert_eq!(s.plan.as_deref(), Some("max"));
    assert_eq!(claude_status_with("no-such-claude-binary", Some(&home), t), Err(StatusError::NoBinary));
    assert_eq!(claude_status_with(&hang_bin(&root), Some(&home), Duration::from_millis(400)), Err(StatusError::Timeout));
    let cx = write_bin(&root, "codex", Provider::Codex, "", Login::Ok);
    let ch = root.join("ch");
    fs::create_dir_all(&ch).unwrap();
    assert!(!codex_status_with(&cx, Some(&ch), t).unwrap().logged_in);
    fs::write(ch.join(".logged"), "x").unwrap();
    let s = codex_status_with(&cx, Some(&ch), t).unwrap();
    assert!(s.logged_in);
    assert_eq!(s.email, None);
}

#[test]
fn status_codex_reads_email_from_auth_json_without_cli() {
    use super::super::status::codex_status_with;
    use base64::Engine;
    let root = tmp("st-jwt");
    let payload = serde_json::json!({"email": "c@x.io", "https://api.openai.com/auth": {"chatgpt_plan_type": "plus"}});
    let b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(payload.to_string());
    fs::write(root.join("auth.json"), serde_json::json!({"tokens": {"id_token": format!("aaa.{b64}.sig"), "access_token": "never-read"}}).to_string()).unwrap();
    let s = codex_status_with("no-such-codex-binary", Some(&root), Duration::from_secs(1)).unwrap();
    assert!(s.logged_in);
    assert_eq!(s.email.as_deref(), Some("c@x.io"));
    assert_eq!(s.plan.as_deref(), Some("plus"));
}

#[test]
fn shutdown_kills_a_pending_login_and_cleans_its_new_home() {
    let r = claude_rig("lg-shutdown", "s@x.io", Login::Hang, 60_000);
    let id = add_id(&r);
    wait_waiting(&r);
    assert!(home_of(&r, &id).exists());
    let t = Instant::now();
    assert!(r.svc.shutdown());
    assert!(t.elapsed() < Duration::from_secs(6));
    assert!(!home_of(&r, &id).exists());
    assert_eq!(wait_terminal(&r), ("cancelled".to_string(), None));
    assert!(r.svc.shutdown());
}

#[test]
fn login_expiry_is_a_number_or_left_out() {
    use super::expires_ms;
    assert_eq!(expires_ms(Some("1790000000000")), Some(serde_json::json!(1_790_000_000_000u64)));
    assert_eq!(expires_ms(Some(" 1.5e3 ")), Some(serde_json::json!(1500.0)));
    assert_eq!(expires_ms(Some("2026-12-07T00:00:00Z")), None);
    assert_eq!(expires_ms(Some("")), None);
    assert_eq!(expires_ms(Some("-5")), None);
    assert_eq!(expires_ms(None), None);
}
