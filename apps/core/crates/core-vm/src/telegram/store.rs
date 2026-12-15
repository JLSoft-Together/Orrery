use serde::{Deserialize, Serialize};

use super::helpers::Topic;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Chat {
    pub chat_id: String,
    pub title: String,
    pub is_forum: bool,
    pub bot_admin: bool,
    pub can_manage_topics: bool,
    pub topics: Vec<Topic>,
}

pub fn pick_chat(list: &[Chat], current: Option<&str>, route_chats: &[String]) -> Option<String> {
    if list.iter().any(|c| Some(c.chat_id.as_str()) == current) {
        return current.map(String::from);
    }
    let routed = route_chats.iter().find(|r| list.iter().any(|c| &c.chat_id == *r));
    routed.cloned().or_else(|| list.iter().find(|c| c.is_forum).map(|c| c.chat_id.clone())).or_else(|| list.first().map(|c| c.chat_id.clone()))
}

pub fn add_topic(chats: &[Chat], chat_id: &str, topic: &Topic) -> Vec<Chat> {
    chats
        .iter()
        .map(|c| {
            if c.chat_id == chat_id && !c.topics.iter().any(|t| t.thread_id == topic.thread_id) {
                let mut next = c.clone();
                next.topics.push(topic.clone());
                next
            } else {
                c.clone()
            }
        })
        .collect()
}
