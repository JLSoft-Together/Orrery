use std::collections::BTreeMap;

use super::clash::{parse_ignored, serialize_ignored, IgnoredFile, IGNORED_KEY};
use super::ctx::{parse_warned, serialize_warned, CONTEXT_WARNED_KEY};
use super::queue::{parse_queue, queue_key, serialize_queue, PromptQueue, QUEUE_STORAGE_PREFIX};
use super::resume::{clean_text, parse_entries, serialize_entries, ResumeEntry, RESUME_STORAGE_KEY, RESUME_TEXT_KEY};

pub const PREF_KEYS: [&str; 4] = [RESUME_STORAGE_KEY, RESUME_TEXT_KEY, CONTEXT_WARNED_KEY, IGNORED_KEY];
pub const PREF_PREFIXES: [&str; 1] = [QUEUE_STORAGE_PREFIX];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefWrite {
    pub key: String,
    pub value: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AgentToolsPrefs {
    pub queues: BTreeMap<String, PromptQueue>,
    pub resume: Vec<ResumeEntry>,
    pub resume_text: Option<String>,
    pub warned: Vec<String>,
    pub ignored: Vec<IgnoredFile>,
}

pub fn owns_key(key: &str) -> bool {
    PREF_KEYS.contains(&key) || PREF_PREFIXES.iter().any(|p| key.starts_with(p))
}

pub fn load<'a>(entries: impl IntoIterator<Item = (&'a str, &'a str)>, now_ms: f64) -> AgentToolsPrefs {
    let mut out = AgentToolsPrefs::default();
    for (key, raw) in entries {
        if let Some(pane) = key.strip_prefix(QUEUE_STORAGE_PREFIX) {
            let q = parse_queue(Some(raw));
            if !pane.is_empty() && serialize_queue(&q).is_some() {
                out.queues.insert(pane.to_string(), q);
            }
            continue;
        }
        match key {
            RESUME_STORAGE_KEY => out.resume = parse_entries(Some(raw), now_ms),
            RESUME_TEXT_KEY => out.resume_text = Some(clean_text(raw)).filter(|t| !t.is_empty()),
            CONTEXT_WARNED_KEY => out.warned = parse_warned(Some(raw)),
            IGNORED_KEY => out.ignored = parse_ignored(Some(raw)),
            _ => {}
        }
    }
    out
}

pub fn queue_write(pane_key: &str, q: &PromptQueue) -> PrefWrite {
    PrefWrite { key: queue_key(pane_key), value: serialize_queue(q) }
}

pub fn resume_write(list: &[ResumeEntry]) -> PrefWrite {
    PrefWrite { key: RESUME_STORAGE_KEY.into(), value: (!list.is_empty()).then(|| serialize_entries(list)) }
}

pub fn resume_text_write(text: &str, default_text: &str) -> PrefWrite {
    PrefWrite { key: RESUME_TEXT_KEY.into(), value: (text != default_text).then(|| text.to_string()) }
}

pub fn warned_write(armed: &[String]) -> PrefWrite {
    PrefWrite { key: CONTEXT_WARNED_KEY.into(), value: Some(serialize_warned(armed)) }
}

pub fn ignored_write(list: &[IgnoredFile]) -> PrefWrite {
    PrefWrite { key: IGNORED_KEY.into(), value: (!list.is_empty()).then(|| serialize_ignored(list)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: f64 = 1_790_000_000_000.0;

    fn web_values() -> Vec<(&'static str, &'static str)> {
        vec![
            ("ccm.promptQueue.pane-a", r#"{"items":[{"id":"q1","text":"chạy test"},{"id":"q2","text":"  "}],"paused":false}"#),
            ("ccm.promptQueue.pane-b", r#"{"items":[],"paused":false}"#),
            ("ccm.resumeSchedule", r#"[{"paneKey":"pane-a","text":"tiếp tục\nđi","at":1790000100000,"createdAt":1789999000000},{"paneKey":"old","text":"x","at":1780000000000,"createdAt":1}]"#),
            ("ccm.resumeText", "Continue where you left off"),
            ("ccm.contextWarned", r#"["s1","s2",7,"s1"]"#),
            ("ccm.clash.ignored", r#"[{"key":"/r/a.ts|t1|t2","ids":["t1","t2",3]},{"bad":true}]"#),
            ("ccm.theme", "galaxy"),
        ]
    }

    #[test]
    fn web_values_load_without_change_of_meaning() {
        let p = load(web_values(), NOW);
        assert_eq!(p.queues.len(), 1);
        assert_eq!(p.queues["pane-a"].items.len(), 1);
        assert_eq!(p.resume.len(), 1);
        assert_eq!(p.resume[0].text, "tiếp tục đi");
        assert_eq!(p.resume_text.as_deref(), Some("Continue where you left off"));
        assert_eq!(p.warned, vec!["s1".to_string(), "s2".to_string()]);
        assert_eq!(p.ignored, vec![IgnoredFile { key: "/r/a.ts|t1|t2".into(), ids: vec!["t1".into(), "t2".into()] }]);
    }

    #[test]
    fn writes_round_trip_and_clear_empty_state() {
        let p = load(web_values(), NOW);
        let w = queue_write("pane-a", &p.queues["pane-a"]);
        assert_eq!(w.value.as_deref(), Some(r#"{"items":[{"id":"q1","text":"chạy test"}],"paused":false}"#));
        assert_eq!(queue_write("pane-a", &PromptQueue::default()).value, None);
        let again = load([(w.key.as_str(), w.value.as_deref().unwrap_or(""))], NOW);
        assert_eq!(again.queues["pane-a"], p.queues["pane-a"]);
        let r = resume_write(&p.resume);
        assert_eq!(load([(r.key.as_str(), r.value.as_deref().unwrap_or(""))], NOW).resume, p.resume);
        assert_eq!(resume_write(&[]).value, None);
        assert_eq!(resume_text_write("hi", "hi").value, None);
        assert_eq!(warned_write(&p.warned).value.as_deref(), Some(r#"["s1","s2"]"#));
        assert_eq!(ignored_write(&[]).value, None);
    }

    #[test]
    fn owns_only_agent_tools_keys() {
        assert!(owns_key("ccm.promptQueue.x"));
        assert!(owns_key("ccm.clash.ignored"));
        assert!(!owns_key("ccm.theme"));
    }
}
