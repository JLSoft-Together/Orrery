use core_vm::derive::rail::RailState;
use core_vm::workspace::explorer_pin::{clamp_explorer_width, fit_pinned_width, fits_push, parse_explorer_width, EXPLORER_DRAWER_W};
use core_vm::workspace::keys::{workspace_action, KeyEnv, KeyEvent};
use core_vm::workspace::overview::{OverviewState, sort_cards};
use core_vm::workspace::stage_list::{is_need, stage_badge, stage_word};
use core_vm::workspace::templates::{remember_choice, Choice, LaunchTemplate, ProjectDefault, ProjectDefaults};
use core_vm::shortcuts::Bindings;

fn plan() -> LaunchTemplate {
    LaunchTemplate { id: "a".into(), name: "Plan".into(), agent: "claude".into(), model: None, permission_mode: None, effort: None, prompt: None }
}

#[test]
fn remember_choice_keeps_the_last_per_project_and_caps_the_map_at_fifty() {
    let next = remember_choice(&ProjectDefaults::default(), "C:/Repo", &Choice { agent: "claude".into(), template: Some(plan()) });
    assert_eq!(next.0, vec![("c:\\repo".to_string(), ProjectDefault { agent: "claude".into(), template: Some("a".into()) })]);
    let again = remember_choice(&next, "c:\\repo\\", &Choice { agent: "codex".into(), template: None });
    assert_eq!(again.0, vec![("c:\\repo".to_string(), ProjectDefault { agent: "codex".into(), template: None })]);
    let mut many = ProjectDefaults::default();
    for i in 0..60 {
        many = remember_choice(&many, &format!("C:/p{i}"), &Choice { agent: "claude".into(), template: None });
    }
    assert_eq!(many.0.len(), 50);
    assert_eq!(many.0.last().map(|(k, _)| k.as_str()), Some("c:\\p59"));
    assert_eq!(many.0.first().map(|(k, _)| k.as_str()), Some("c:\\p10"));
}

#[test]
fn stage_words_and_badges_match_the_rail_states() {
    assert!(is_need(RailState::Asked) && is_need(RailState::Failed) && !is_need(RailState::Working));
    assert_eq!(stage_word(RailState::Subagents), "working");
    assert_eq!(stage_word(RailState::Parked), "parked");
    assert_eq!(stage_badge(RailState::Asked), "waiting");
    assert_eq!(stage_badge(RailState::Done), "completed");
    assert_eq!(stage_badge(RailState::Starting), "idle");
    assert_eq!(stage_badge(RailState::Parked), "stale");
}

#[test]
fn overview_sort_is_stable_inside_a_rank() {
    let cards = vec![("a", OverviewState::Idle), ("b", OverviewState::Working), ("c", OverviewState::Failed), ("d", OverviewState::Asked), ("e", OverviewState::Working)];
    let sorted: Vec<&str> = sort_cards(&cards, |c| c.1).into_iter().map(|c| c.0).collect();
    assert_eq!(sorted, vec!["c", "d", "b", "e", "a"]);
}

#[test]
fn explorer_width_parses_clamps_and_fits() {
    assert_eq!(parse_explorer_width(None), EXPLORER_DRAWER_W);
    assert_eq!(parse_explorer_width(Some("  ")), EXPLORER_DRAWER_W);
    assert_eq!(parse_explorer_width(Some("abc")), EXPLORER_DRAWER_W);
    assert_eq!(parse_explorer_width(Some("9999")), 640.0);
    assert_eq!(parse_explorer_width(Some("10")), 220.0);
    assert_eq!(clamp_explorer_width(500.0, Some(300.0)), 300.0);
    assert_eq!(clamp_explorer_width(500.0, Some(100.0)), 220.0);
    assert_eq!(fit_pinned_width(700.0, 400.0), None);
    assert_eq!(fit_pinned_width(1000.0, 400.0), Some(400.0));
    assert!(fits_push(1000.0, 300.0));
    assert!(!fits_push(f64::NAN, 300.0));
}

#[test]
fn a_rebound_chord_and_recording_stop_the_default_action() {
    let key = |code: &str| KeyEvent { kind: "keydown".into(), ctrl_key: true, shift_key: true, code: code.into(), ..Default::default() };
    let bindings = Bindings::default();
    let env = KeyEnv { mac: false, multi_pane: false, groups: false, next: false, recording: false, bindings: &bindings };
    assert_eq!(workspace_action(&key("KeyT"), &env).map(|a| a.t), Some("newTab".into()));
    let recording = KeyEnv { recording: true, ..env };
    assert_eq!(workspace_action(&key("KeyT"), &recording), None);
}
