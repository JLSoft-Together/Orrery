use super::*;
use serde_json::json;

#[test]
fn routes_show_label_place_and_broken_state() {
    let st = json!({ "routes": [
        { "project": "/w/orrery", "label": "orrery", "chatId": "-1001234567", "threadId": 7, "broken": true, "lastError": "topic closed" },
        { "project": "/w/app", "label": "", "chatId": "-1009999999", "threadId": null, "where": "Team, General" },
        { "label": "no project" }
    ] });
    let r = routes(&st, "General");
    assert_eq!(r.len(), 2);
    assert_eq!((r[0].label.as_str(), r[0].place.as_str(), r[0].broken), ("orrery", "-1001234567, #7", true));
    assert_eq!(r[0].error.as_deref(), Some("topic closed"));
    assert_eq!((r[1].label.as_str(), r[1].place.as_str()), ("app", "Team, General"));
}

#[test]
fn route_args_need_project_and_one_link() {
    assert_eq!(route_args(" /w/app ", " https://t.me/c/123/4 "), Ok(vec![json!({ "project": "/w/app", "link": "https://t.me/c/123/4" })]));
    assert_eq!(route_args("", "x"), Err("w9.tele.err.project"));
    assert_eq!(route_args("/w", ""), Err("w9.tele.err.link"));
    assert_eq!(route_args("/w", "a b"), Err("w9.tele.err.link"));
    assert_eq!(route_args("/w", &"x".repeat(LINK_MAX + 1)), Err("w9.tele.err.link"));
    assert_eq!(remove_args("/w/app"), vec![json!("/w/app")]);
}

#[test]
fn only_forum_chats_can_get_topics() {
    let reply = json!({ "ok": true, "chats": [
        { "chatId": "-1001", "title": "Team", "isForum": true, "botAdmin": true, "canManageTopics": true, "topics": [] },
        { "chatId": "-1002", "title": "Plain", "isForum": false },
        { "chatId": "-1003", "title": "NoRights", "isForum": true, "botAdmin": false, "canManageTopics": false }
    ] });
    let c = forum_chats(&reply);
    assert_eq!(c.iter().map(|c| (c.id.as_str(), c.ready)).collect::<Vec<_>>(), vec![("-1001", true), ("-1003", false)]);
    assert_eq!(topic_args("-1001", "/w/orrery/"), Ok(vec![json!({ "chatId": "-1001", "project": "/w/orrery/", "name": "orrery" })]));
    assert_eq!(topic_args("-1001", " "), Err("w9.tele.err.project"));
}

#[test]
fn templates_add_and_remove_send_the_whole_list() {
    let st = json!({ "templates": [{ "id": "t1", "label": "Yes", "text": "go on" }] });
    let list = templates(&st);
    assert_eq!(list.len(), 1);
    assert_eq!(
        template_add(&list, "  Stop \u{7} now ", " wait\r\nplease "),
        Ok(vec![json!({ "templates": [{ "id": "t1", "label": "Yes", "text": "go on" }, { "id": "t2", "label": "Stop now", "text": "wait\nplease" }] })])
    );
    assert_eq!(template_add(&list, "", "x"), Err("w9.tele.tpl.err.label"));
    assert_eq!(template_add(&list, &"x".repeat(LABEL_MAX + 1), "x"), Err("w9.tele.tpl.err.label"));
    assert_eq!(template_add(&list, "ok", &"x".repeat(TEXT_MAX + 1)), Err("w9.tele.tpl.err.text"));
    let full: Vec<Template> = (1..=TEMPLATES_MAX).map(|n| Template { id: format!("t{n}"), label: "a".into(), text: "b".into() }).collect();
    assert_eq!(template_add(&full, "a", "b"), Err("w9.tele.tpl.err.full"));
    assert_eq!(template_remove(&list, "t1"), vec![json!({ "templates": [] })]);
}
