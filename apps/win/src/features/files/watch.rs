use crate::vm::channels::Channels;
use parking_lot::Mutex;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;

#[derive(Default)]
pub struct FolderWatch {
    want: Mutex<Option<String>>,
    held: Mutex<Option<String>>,
}

impl FolderWatch {
    pub fn want(&self, dir: Option<String>) -> bool {
        let mut want = self.want.lock();
        if *want == dir {
            return false;
        }
        *want = dir;
        true
    }

    pub fn settle(&self, hub: &Arc<dyn Channels>) {
        let mut held = self.held.lock();
        loop {
            let want = self.want.lock().clone();
            if *held == want {
                return;
            }
            if let Some(old) = held.take() {
                let _ = hub.call("ccm:unwatch", &[json!(old)]);
            }
            let Some(dir) = want else { continue };
            if hub.call("ccm:watch", &[json!(dir)]) != Ok(Value::Bool(true)) {
                let mut want = self.want.lock();
                if want.as_deref() == Some(dir.as_str()) {
                    *want = None;
                }
                continue;
            }
            *held = Some(dir);
        }
    }
}

pub fn folder_of(path: &str) -> Option<String> {
    Path::new(path).parent().filter(|p| !p.as_os_str().is_empty()).map(|p| p.to_string_lossy().into_owned())
}

pub fn touches(payload: &Value, path: &str) -> bool {
    let name = |p: &str| p.rsplit(['/', '\\']).next().unwrap_or(p).to_lowercase();
    let mine = name(path);
    match payload.get("paths").and_then(Value::as_array) {
        Some(paths) if !paths.is_empty() => paths.iter().filter_map(Value::as_str).any(|p| name(p) == mine),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::channels::FakeChannels;

    fn log(f: &FakeChannels) -> Vec<String> {
        f.calls().iter().map(|(c, a)| format!("{} {}", c.trim_start_matches("ccm:"), a[0].as_str().unwrap_or(""))).collect()
    }

    #[test]
    fn one_folder_is_held_and_released_whatever_the_order() {
        let f = Arc::new(FakeChannels::default().with("ccm:watch", json!(true)).with("ccm:unwatch", json!(true)));
        let hub: Arc<dyn Channels> = f.clone();
        let w = FolderWatch::default();
        assert!(w.want(Some("/r".into())));
        assert!(!w.want(Some("/r".into())));
        w.settle(&hub);
        w.settle(&hub);
        assert!(w.want(Some("/r/a".into())) && w.want(Some("/r/b".into())));
        w.settle(&hub);
        w.want(None);
        w.settle(&hub);
        assert_eq!(log(&f), ["watch /r", "unwatch /r", "watch /r/b", "unwatch /r/b"]);
    }

    #[test]
    fn a_refused_watch_is_not_released_and_can_be_asked_again() {
        let f = Arc::new(FakeChannels::default().with("ccm:watch", json!(false)));
        let hub: Arc<dyn Channels> = f.clone();
        let w = FolderWatch::default();
        w.want(Some("/r".into()));
        w.settle(&hub);
        assert!(w.want(Some("/r".into())));
        w.settle(&hub);
        w.want(None);
        w.settle(&hub);
        assert_eq!(log(&f), ["watch /r", "watch /r"]);
    }

    #[test]
    fn only_events_about_the_open_file_matter() {
        let p = json!({"root": "D:\\r", "paths": ["D:\\r\\A.md", "D:\\r\\b.md"]});
        assert!(touches(&p, "d:/r/a.md"));
        assert!(!touches(&p, "d:/r/c.md"));
        assert!(touches(&json!({"root": "/r", "paths": []}), "/r/c.md"));
        assert_eq!(folder_of("/r/a.md").as_deref(), Some("/r"));
    }
}
