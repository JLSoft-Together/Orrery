use term_core::menu::{TermMenu, TermMenuItem, TermMenuKind};

use super::*;
use crate::services::badge::tests::item;
use crate::services::facts::Term;
use crate::term_hub::{BoardMenu, ScreenAsk};

fn menu(n: u32) -> TermMenu {
    TermMenu {
        kind: TermMenuKind::Permission,
        agent: "claude",
        items: (1..=n).map(|i| TermMenuItem { index: i, label: format!("Choice {i}"), row: 2 + i as usize, selected: i == 1, checked: None, is_other: false, is_submit: false }).collect(),
        highlighted: Some(1),
        numbered: true,
        confident: true,
        first_row: 3,
        last_row: 6,
    }
}

fn pane(id: &str, pid: u32, running: bool, m: Option<TermMenu>) -> BoardPane {
    BoardPane { id: id.into(), pid, running, screen: ScreenAsk::Unread, menu: m.map(|menu| BoardMenu { menu, question: "Run it?".into(), since_ms: 1 }) }
}

fn facts() -> Facts {
    Facts {
        terminals: vec![Term { id: "t1".into(), cwd: Some("/w/app".into()), provider: Some("claude".into()), status: "waiting".into() }],
        items: std::sync::Arc::new(vec![item("a", "question", "t1", Some("Deploy with token=abcdef123456 now?"))]),
        ..Facts::default()
    }
}

#[test]
fn the_summary_carries_pane_key_terminal_agent_masked_question_and_at_most_3_menu_labels() {
    let panes = vec![pane("pty-1", 10, true, Some(menu(3))), pane("pty-2", 11, true, None), pane("pty-3", 12, false, None)];
    let v = summary(4, &facts(), &panes, &|pid| (pid == 10).then(|| "t1".to_owned()));
    assert_eq!(v["rev"], 4);
    let p = &v["tabs"][0]["panes"];
    assert_eq!(p.as_array().unwrap().len(), 1);
    assert_eq!((p[0]["key"].as_str(), p[0]["terminalId"].as_str(), p[0]["agent"].as_str(), p[0]["title"].as_str()), (Some("pty-1"), Some("t1"), Some("claude"), Some("app")));
    assert!(!p[0]["question"].as_str().unwrap().contains("abcdef123456"));
    assert_eq!(p[0]["menu"]["items"].as_array().unwrap().len(), 3);
    assert!(p[0]["menu"]["sig"].as_str().unwrap().len() <= 16);
}

#[test]
fn four_choices_give_no_menu_so_push_never_offers_a_partial_set() {
    let panes = vec![pane("pty-1", 10, true, Some(menu(4)))];
    let v = summary(0, &facts(), &panes, &|_| Some("t1".to_owned()));
    assert!(v["tabs"][0]["panes"][0].get("menu").is_none());
}

#[test]
fn the_feed_bumps_rev_only_when_the_content_changes() {
    let mut feed = PushFeed::default();
    let panes = vec![pane("pty-1", 10, true, None)];
    let of = |pid: u32| (pid == 10).then(|| "t1".to_owned());
    let first = feed.next(&facts(), &panes, &of).expect("first");
    assert_eq!(first["rev"], 1);
    assert!(feed.next(&facts(), &panes, &of).is_none());
    let more = vec![pane("pty-1", 10, true, Some(menu(2)))];
    assert_eq!(feed.next(&facts(), &more, &of).unwrap()["rev"], 2);
    assert_eq!(feed.next(&facts(), &[], &of).unwrap()["rev"], 3);
}

#[test]
fn the_phone_push_menu_reader_accepts_the_summary() {
    let panes = vec![pane("pty-1", 10, true, Some(menu(3)))];
    let v = summary(1, &facts(), &panes, &|_| Some("t1".to_owned()));
    let menu = crate::remote::push_menu_of(&v, "pty-1", &|s: &str| s.to_owned()).expect("menu");
    assert_eq!(menu["items"].as_array().unwrap().len(), 3);
    assert_eq!(crate::remote::pane_link::pane_of(&v, "t1").as_deref(), Some("pty-1"));
}
