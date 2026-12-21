use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptSearchStore {
    pub search_id: String,
    pub hits: Vec<Value>,
    pub files_done: u64,
    pub files_total: u64,
    pub state: Option<String>,
}

const MAX_HITS: usize = 200;

fn num(v: &Value, key: &str) -> u64 {
    v.get(key).and_then(Value::as_f64).map_or(0, |n| n.max(0.0) as u64)
}

fn base(prev: Option<&PromptSearchStore>, payload: &Value) -> Option<PromptSearchStore> {
    let id = payload.get("searchId")?.as_str()?;
    let mut next = match prev {
        Some(p) if p.search_id == id => p.clone(),
        _ => PromptSearchStore { search_id: id.to_owned(), ..Default::default() },
    };
    next.files_done = num(payload, "filesDone");
    next.files_total = num(payload, "filesTotal");
    Some(next)
}

impl PromptSearchStore {
    pub fn progress(prev: Option<&PromptSearchStore>, payload: &Value) -> Option<PromptSearchStore> {
        let mut next = base(prev, payload)?;
        for hit in payload.get("hits").and_then(Value::as_array).into_iter().flatten() {
            let Some(sid) = hit.get("sessionId").and_then(Value::as_str) else { continue };
            match next.hits.iter().position(|h| h.get("sessionId").and_then(Value::as_str) == Some(sid)) {
                Some(i) => next.hits[i] = hit.clone(),
                None => next.hits.push(hit.clone()),
            }
        }
        next.hits.truncate(MAX_HITS);
        Some(next)
    }

    pub fn done(prev: Option<&PromptSearchStore>, payload: &Value) -> Option<PromptSearchStore> {
        let mut next = base(prev, payload)?;
        next.state = payload.get("state").and_then(Value::as_str).map(str::to_owned);
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn progress_accumulates_hits_and_dedupes_by_session() {
        let a = PromptSearchStore::progress(None, &json!({"searchId": "s1", "filesDone": 1, "filesTotal": 4, "hits": [{"sessionId": "a"}]})).unwrap();
        let b = PromptSearchStore::progress(Some(&a), &json!({"searchId": "s1", "filesDone": 3, "filesTotal": 4, "hits": [{"sessionId": "a"}, {"sessionId": "b"}]})).unwrap();
        assert_eq!(b.hits.len(), 2);
        assert_eq!((b.files_done, b.files_total), (3, 4));
        assert_eq!(b.state, None);
    }

    #[test]
    fn later_hit_of_same_session_replaces_the_earlier_one() {
        let a = PromptSearchStore::progress(None, &json!({"searchId": "s1", "filesDone": 1, "filesTotal": 4, "hits": [{"sessionId": "a", "matches": 1}]})).unwrap();
        let b = PromptSearchStore::progress(Some(&a), &json!({"searchId": "s1", "filesDone": 2, "filesTotal": 4, "hits": [{"sessionId": "a", "matches": 3}]})).unwrap();
        assert_eq!(b.hits.len(), 1);
        assert_eq!(b.hits[0]["matches"], 3);
    }

    #[test]
    fn hits_are_capped() {
        let hits: Vec<_> = (0..250).map(|i| json!({"sessionId": format!("s{i}")})).collect();
        let a = PromptSearchStore::progress(None, &json!({"searchId": "s1", "filesDone": 1, "filesTotal": 4, "hits": hits})).unwrap();
        assert_eq!(a.hits.len(), 200);
    }

    #[test]
    fn a_new_search_id_resets_the_hits() {
        let a = PromptSearchStore::progress(None, &json!({"searchId": "s1", "filesDone": 1, "filesTotal": 4, "hits": [{"sessionId": "a"}]})).unwrap();
        let b = PromptSearchStore::progress(Some(&a), &json!({"searchId": "s2", "filesDone": 0, "filesTotal": 4, "hits": []})).unwrap();
        assert!(b.hits.is_empty());
        assert_eq!(b.search_id, "s2");
    }

    #[test]
    fn done_keeps_hits_and_sets_state() {
        let a = PromptSearchStore::progress(None, &json!({"searchId": "s1", "filesDone": 4, "filesTotal": 4, "hits": [{"sessionId": "a"}]})).unwrap();
        let d = PromptSearchStore::done(Some(&a), &json!({"searchId": "s1", "state": "done", "filesDone": 4, "filesTotal": 4, "sessions": 1})).unwrap();
        assert_eq!(d.hits.len(), 1);
        assert_eq!(d.state.as_deref(), Some("done"));
    }

    #[test]
    fn payload_without_search_id_is_ignored() {
        assert!(PromptSearchStore::progress(None, &json!({"hits": []})).is_none());
        assert!(PromptSearchStore::done(None, &json!({"state": "done"})).is_none());
    }
}
