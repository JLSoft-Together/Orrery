use super::*;
use crate::features::launch::model::{LaunchMachine, LaunchProject};
use crate::vm::launch::LaunchRequest;
use crate::vm::launch_prefs::touch;
use crate::vm::machines::{MachineInfo, MachineLink, MachineReach, LOCAL_ID};
use core_vm::workspace::templates::{Choice, ProjectDefault};

fn info(id: &str, local: bool) -> MachineInfo {
    MachineInfo { id: id.into(), name: id.into(), link: if local { MachineLink::Local } else { MachineLink::Lan }, reach: MachineReach::Online, role: if local { None } else { Some(crate::vm::machines::PeerRole::Full) }, last_seen: None }
}

fn project(p: &str) -> LaunchProject {
    LaunchProject { path: p.into(), name: p.rsplit('/').next().unwrap_or(p).into(), worktrees: Vec::new() }
}

fn machines() -> Vec<LaunchMachine> {
    vec![
        LaunchMachine { info: info(LOCAL_ID, true), session_count: 2, projects: vec![project("/w/a"), project("/w/b"), project("/w/c")] },
        LaunchMachine { info: info("peer", false), session_count: 1, projects: vec![project("/w/a")] },
    ]
}

fn tpl(id: &str, agent: &str, prompt: Option<&str>) -> LaunchTemplate {
    LaunchTemplate { id: id.into(), name: id.into(), agent: agent.into(), model: Some("opus".into()), permission_mode: Some("plan".into()), effort: Some("high".into()), prompt: prompt.map(str::to_owned) }
}

fn base() -> NewSession {
    NewSession::new(machines(), None, LaunchAgent::Claude, BTreeMap::new())
}

#[test]
fn template_adds_flags_and_prefill_to_the_request_without_submitting() {
    let mut e = Extras { templates: vec![tpl("t1", "claude", Some("review the diff"))], ..Default::default() };
    e.now = 1;
    let mut m = base().with_extras(e);
    assert_eq!(m.templates_here().len(), 1);
    m.toggle_template("t1");
    let r = m.request().expect("request");
    assert_eq!(r.command().as_deref(), Some("claude --model opus --permission-mode plan --effort high"));
    assert_eq!(r.prefill.as_deref(), Some("review the diff"));
    m.toggle_template("t1");
    assert_eq!(m.request().expect("request").command().as_deref(), Some("claude"));
    assert_eq!(m.request().expect("request").prefill, None);
}

#[test]
fn codex_template_uses_sandbox_flag_and_ignores_effort() {
    let mut t = tpl("c1", "codex", None);
    t.permission_mode = Some("read-only".into());
    let mut m = base().with_extras(Extras { templates: vec![t], ..Default::default() });
    m.set_agent(LaunchAgent::Codex);
    m.set_template(Some("c1"));
    assert_eq!(m.request().expect("request").command().as_deref(), Some("codex -m opus -s read-only"));
}

#[test]
fn template_of_another_agent_is_never_selected_and_switching_agent_drops_it() {
    let mut m = base().with_extras(Extras { templates: vec![tpl("t1", "claude", None), tpl("c1", "codex", None)], ..Default::default() });
    m.set_template(Some("c1"));
    assert_eq!(m.template, None);
    m.set_template(Some("t1"));
    assert!(m.selected_template().is_some());
    m.set_agent(LaunchAgent::Codex);
    assert_eq!(m.template, None);
    assert_eq!(m.templates_here().len(), 1);
    m.set_agent(LaunchAgent::Shell);
    assert!(m.templates_here().is_empty());
    assert_eq!(m.request().expect("shell").command(), None);
}

#[test]
fn project_default_sets_agent_and_template_and_falls_back_when_template_was_deleted() {
    let mut defaults = ProjectDefaults::default();
    defaults.0.push((core_vm::entities::dir_key("/w/b"), ProjectDefault { agent: "codex".into(), template: Some("c1".into()) }));
    let e = Extras { templates: vec![tpl("c1", "codex", None)], defaults: defaults.clone(), ..Default::default() };
    let mut m = base().with_extras(e.clone());
    assert_eq!((m.agent, m.template.clone()), (LaunchAgent::Claude, None));
    m.select_project("/w/b");
    assert_eq!((m.agent, m.template.clone()), (LaunchAgent::Codex, Some("c1".into())));
    m.select_project("/w/c");
    assert_eq!(m.template, None);
    m.replace_templates(Vec::new());
    m.select_project("/w/b");
    assert_eq!((m.agent, m.template.clone()), (LaunchAgent::Codex, None));
    m.select_machine("peer");
    assert_eq!(m.template, None);
}

#[test]
fn remembering_a_choice_stores_agent_and_template_for_local_projects_only() {
    let e = Extras { templates: vec![tpl("t1", "claude", None)], ..Default::default() };
    let mut m = base().with_extras(e);
    m.toggle_template("t1");
    let d = m.remembered(&ProjectDefaults::default()).expect("local");
    assert_eq!(d.0.len(), 1);
    assert_eq!(d.0[0].1, ProjectDefault { agent: "claude".into(), template: Some("t1".into()) });
    let mut p = base();
    assert!(p.select_machine("peer"));
    assert!(p.remembered(&ProjectDefaults::default()).is_none());
    let _ = Choice { agent: String::new(), template: None };
}

#[test]
fn recent_list_follows_mru_of_the_selected_machine_and_skips_missing_projects() {
    let mut mru = touch(&[], LOCAL_ID, "/w/c", 3);
    mru = touch(&mru, LOCAL_ID, "/w/gone", 9);
    mru = touch(&mru, LOCAL_ID, "/w/a", 5);
    mru = touch(&mru, "peer", "/w/b", 7);
    let mut m = base().with_extras(Extras { mru, ..Default::default() });
    assert_eq!(m.recent().iter().map(|p| p.path.as_str()).collect::<Vec<_>>(), ["/w/a", "/w/c"]);
    assert!(m.select_machine("peer"));
    assert!(m.recent().is_empty());
    let empty = base();
    assert!(empty.recent().is_empty());
}

#[test]
fn accounts_only_show_with_two_logged_in_and_only_change_when_different_from_pick() {
    let v = serde_json::json!({
        "claude": { "pick": "c1", "list": [{ "id": "c1", "email": "a@x", "loggedIn": true }, { "id": "c2", "email": "b@x", "loggedIn": true }, { "id": "c3", "loggedIn": false }] },
        "codex": { "pick": "auto", "list": [{ "id": "x1", "loggedIn": true }] }
    });
    let (acc, picks) = parse_accounts(&v);
    assert_eq!(acc["claude"].len(), 2);
    assert_eq!(acc["claude"][0].label, "a@x");
    let mut m = base();
    assert!(!m.show_accounts());
    m.set_accounts(acc, picks);
    assert!(m.show_accounts());
    assert_eq!(m.account_now(), Some("c1"));
    assert_eq!(m.request().expect("r").account, None);
    m.set_account("zzz");
    assert_eq!(m.account, None);
    m.set_account("c2");
    assert_eq!(m.request().expect("r").account, Some("c2".into()));
    m.set_account("c1");
    assert_eq!(m.request().expect("r").account, None);
    m.set_account("c2");
    m.set_agent(LaunchAgent::Codex);
    assert!(!m.show_accounts());
    assert_eq!(m.request().expect("r").account, None);
    m.set_agent(LaunchAgent::Claude);
    m.select_machine("peer");
    assert!(!m.show_accounts());
}

#[test]
fn accounts_vanishing_clear_the_chosen_account() {
    let (acc, picks) = parse_accounts(&serde_json::json!({ "claude": { "pick": "c1", "list": [{ "id": "c1", "loggedIn": true }, { "id": "c2", "loggedIn": true }] } }));
    let mut m = base();
    m.set_accounts(acc, picks);
    m.set_account("c2");
    m.set_accounts(BTreeMap::new(), BTreeMap::new());
    assert_eq!(m.account, None);
    assert_eq!(parse_accounts(&serde_json::json!(null)).0.len(), 0);
}

#[test]
fn remote_machines_have_no_templates() {
    let mut m = base().with_extras(Extras { templates: vec![tpl("t1", "claude", None)], ..Default::default() });
    m.toggle_template("t1");
    assert!(m.selected_template().is_some());
    assert!(m.select_machine("peer"));
    assert!(m.templates_here().is_empty());
    assert!(m.selected_template().is_none());
    m.set_template(Some("t1"));
    assert_eq!(m.launch_extras().1, None);
}

#[test]
fn limit_warning_only_inside_thirty_minutes_for_agents_with_a_forecast() {
    let mut m = base();
    m.extras.now = 1000;
    assert_eq!(m.soon(), None);
    m.extras.full_at = [Some(1000 + 10 * 60), Some(1000 + 40 * 60)];
    assert_eq!(m.soon(), Some(Soon { provider: "claude", minutes: 10, at: 1600 }));
    m.set_agent(LaunchAgent::Codex);
    assert_eq!(m.soon(), None);
    m.extras.full_at = [Some(999), Some(1010)];
    assert_eq!(m.soon().map(|s| s.minutes), Some(1));
    m.set_agent(LaunchAgent::Claude);
    assert_eq!(m.soon(), None);
    m.set_agent(LaunchAgent::Shell);
    assert_eq!(m.soon(), None);
}

#[test]
fn draft_is_validated_and_trimmed_by_the_core_cleaner() {
    let mut d = TemplateDraft::blank(LaunchAgent::Claude);
    assert_eq!(d.build("x"), Err(DraftError::Name));
    d.name = "  Plan  ".into();
    d.model = "bad model".into();
    assert_eq!(d.build("x"), Err(DraftError::Model));
    d.model = "a:b".into();
    assert_eq!(d.build("x"), Err(DraftError::Model));
    d.model = " opus ".into();
    d.prompt = "   ".into();
    let t = d.build("x").expect("ok");
    assert_eq!((t.name.as_str(), t.model.as_deref(), t.prompt), ("Plan", Some("opus"), None));
    d.name = "n".repeat(100);
    assert_eq!(d.build("x").expect("ok").name.chars().count(), 30);
    d.prompt = "p".repeat(5000);
    assert_eq!(d.build("x").expect("ok").prompt.map(|p| p.chars().count()), Some(2000));
}

#[test]
fn permission_and_effort_cycle_through_the_agent_options_and_back_to_none() {
    let mut d = TemplateDraft::blank(LaunchAgent::Claude);
    let mut seen = Vec::new();
    for _ in 0..6 {
        d.cycle_permission();
        seen.push(d.permission.clone());
    }
    assert_eq!(seen[0].as_deref(), Some("plan"));
    assert_eq!(seen[4].as_deref(), Some("dontAsk"));
    assert_eq!(seen[5], None);
    d.cycle_effort();
    d.cycle_permission();
    d.toggle_agent();
    assert_eq!(d.agent, LaunchAgent::Codex);
    assert_eq!(d.permission, None);
    assert_eq!(d.effort, None);
    d.cycle_permission();
    assert_eq!(d.permission.as_deref(), Some("read-only"));
    assert!(d.effort_options().is_empty());
    d.cycle_effort();
    assert_eq!(d.effort, None);
}

#[test]
fn saving_templates_caps_at_twelve_updates_in_place_and_ids_never_collide() {
    let mut list: Vec<LaunchTemplate> = Vec::new();
    for i in 0..12 {
        let mut d = TemplateDraft::blank(LaunchAgent::Claude);
        d.name = format!("t{i}");
        let (next, _) = save_template(&list, &d, 100).expect("save");
        list = next;
    }
    assert_eq!(list.len(), 12);
    assert_eq!(list.iter().map(|t| t.id.clone()).collect::<std::collections::HashSet<_>>().len(), 12);
    let mut d = TemplateDraft::blank(LaunchAgent::Claude);
    d.name = "one more".into();
    assert_eq!(save_template(&list, &d, 100), Err(DraftError::Full));
    let mut edit = TemplateDraft::from_template(&list[3]);
    edit.name = "renamed".into();
    let (after, id) = save_template(&list, &edit, 100).expect("edit");
    assert_eq!((after.len(), after[3].name.as_str(), id), (12, "renamed", list[3].id.clone()));
    let gone = remove_template(&after, &list[3].id);
    assert_eq!(gone.len(), 11);
    let ghost = TemplateDraft { id: Some("ghost".into()), ..edit };
    assert_eq!(save_template(&gone, &ghost, 7).expect("new id").1, "tpl-7");
}

#[test]
fn launch_request_keeps_unsafe_model_out_of_the_command() {
    let mut r = LaunchRequest::local(Some("/r".into()), LaunchAgent::Claude);
    r.options.model = Some("evil;rm".into());
    assert_eq!(r.command().as_deref(), Some("claude"));
    r.options.model = Some("claude-opus-4.1".into());
    assert_eq!(r.command().as_deref(), Some("claude --model claude-opus-4.1"));
}
