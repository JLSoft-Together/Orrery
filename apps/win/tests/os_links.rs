use orrery_win::app::root_drop::{DROP_MAX, DropAction, plan};
use orrery_win::boot::tauri_compat;
use orrery_win::os::deeplink::{LinkKind, Startup, kind_of, link_event, plan_startup};
use orrery_win::os::power::{PowerEvent, from_wparam, handle_with};
use orrery_win::os::OsEvent;
use std::path::PathBuf;

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| (*x).to_owned()).collect()
}

#[test]
fn four_link_kinds_reach_the_right_event() {
    assert_eq!(kind_of("agent-monitor://focus?k=a"), Some(LinkKind::Focus));
    assert_eq!(kind_of("agent-monitor://menu?x=1"), Some(LinkKind::Menu));
    assert_eq!(kind_of("agent-monitor://snooze?id=a"), Some(LinkKind::Snooze));
    let cwd = if cfg!(windows) { "C%3A%5Cw" } else { "%2Fw" };
    assert_eq!(kind_of(&format!("agent-monitor://open?agent=codex&cwd={cwd}")), Some(LinkKind::Open));
    assert_eq!(link_event("agent-monitor://menu?x=1"), None);
    assert_eq!(link_event("agent-monitor://snooze?id=a"), None);
    assert_eq!(link_event("agent-monitor://focus?k=a"), Some(OsEvent::ShowMain));
    assert_eq!(kind_of("agent-monitor://open?cwd=rel"), None);
    assert_eq!(kind_of("agent-monitor://focus?k=a\u{7}"), None);
}

#[test]
fn second_instance_args_never_reveal_for_menu_or_snooze() {
    assert_eq!(tauri_compat::event_for(&s(&["x", "agent-monitor://snooze?id=a"])), None);
    assert_eq!(tauri_compat::event_for(&s(&["x", "agent-monitor://menu?x=1"])), None);
    assert_eq!(tauri_compat::event_for(&s(&["x", "agent-monitor://focus?k=a"])), Some(OsEvent::ShowMain));
    assert_eq!(tauri_compat::event_for(&s(&["x", "--hidden"])), None);
    assert_eq!(tauri_compat::event_for(&s(&["x"])), Some(OsEvent::ShowMain));
}

#[test]
fn first_instance_links_split_between_os_and_agent() {
    let plan = plan_startup(&s(&["x.exe", "--hidden", "orrery://session/m/1", "agent-monitor://focus?k=a", "agent-monitor://bad", "http://evil"]));
    assert_eq!(plan, vec![Startup::Os(OsEvent::OpenSession { machine: "m".into(), id: "1".into() }), Startup::Agent("agent-monitor://focus?k=a".into())]);
}

#[cfg(feature = "host")]
#[test]
fn run_value_and_startup_approved_follow_host_core() {
    use host_core::autostart::{State, approved_bytes, run_value, state_from_registry};
    let exe = r"C:\Users\a\AppData\Local\Programs\Orrery\orrery-win.exe";
    let run = run_value(exe).expect("run value");
    assert_eq!(orrery_win::os::autostart::run_command(exe).as_deref(), Some(run.as_str()));
    assert_eq!(run, format!("\"{exe}\" --hidden"));
    assert_eq!(state_from_registry(Some(&run), None, exe), State::On);
    assert_eq!(state_from_registry(Some(&run), Some(&approved_bytes(true, 0)), exe), State::On);
    assert_eq!(state_from_registry(Some(&run), Some(&approved_bytes(false, 7)), exe), State::Off);
    assert_eq!(state_from_registry(None, None, exe), State::Off);
    let preview = run_value(r"C:\P\Orrery Preview\orrery-win.exe").expect("preview");
    assert!(matches!(state_from_registry(Some(&preview), None, exe), State::OnOther(_)));
}

#[test]
fn power_events_only_log() {
    let mut lines = Vec::new();
    for code in [0x4, 0x7, 0x12, 0x6] {
        if let Some(ev) = from_wparam(code) {
            handle_with(ev, &mut |l| lines.push(l));
        }
    }
    assert_eq!(lines.len(), 3);
    assert_eq!(from_wparam(0x4), Some(PowerEvent::Suspend));
    assert!(lines.iter().all(|l| l.starts_with("power:")));
}

#[test]
fn dropped_files_become_one_quoted_paste_capped_at_200() {
    let files: Vec<PathBuf> = vec!["C:\\a b\\c.txt".into(), "C:\\d.txt".into()];
    assert_eq!(plan(&files, true), DropAction::Paste("\"C:\\a b\\c.txt\" C:\\d.txt ".into()));
    assert_eq!(plan(&files, false), DropAction::Ignore);
    let many: Vec<PathBuf> = (0..500).map(|i| PathBuf::from(format!("/f{i}"))).collect();
    let DropAction::Paste(t) = plan(&many, true) else { panic!("paste") };
    assert_eq!(t.split_whitespace().count(), DROP_MAX);
}
