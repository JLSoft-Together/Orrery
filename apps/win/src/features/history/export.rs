use gpui::{App, AppContext, Task};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saved {
    Done,
    Cancelled,
    Failed,
}

pub fn payload(tag: &str, csv: &str) -> String {
    json!({ "name": format!("claude-sessions-{tag}.csv"), "text": format!("\u{feff}{csv}") }).to_string()
}

fn parts(payload: &str) -> Option<(String, String)> {
    let v: Value = serde_json::from_str(payload).ok()?;
    Some((v.get("name")?.as_str()?.to_owned(), v.get("text")?.as_str()?.to_owned()))
}

pub fn write_to(path: &Path, text: &str) -> Saved {
    match std::fs::write(path, text) {
        Ok(()) => Saved::Done,
        Err(_) => Saved::Failed,
    }
}

pub fn save_csv(payload: &str, cx: &mut App) -> Task<Saved> {
    let Some((name, text)) = parts(payload) else { return Task::ready(Saved::Failed) };
    let dir = dirs::download_dir().or_else(dirs::home_dir).unwrap_or_else(|| PathBuf::from("."));
    let picked = cx.prompt_for_new_path(&dir, Some(&name));
    cx.background_spawn(async move {
        match picked.await {
            Ok(Ok(Some(path))) => write_to(&path, &text),
            Ok(Ok(None)) => Saved::Cancelled,
            _ => Saved::Failed,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_carries_the_name_and_a_bom_and_write_errors_are_reported() {
        let (name, text) = parts(&payload("2026-12-22", "a,b")).unwrap();
        assert_eq!((name.as_str(), text.as_str()), ("claude-sessions-2026-12-22.csv", "\u{feff}a,b"));
        assert!(parts("{}").is_none());
        assert_eq!(write_to(Path::new("/nonexistent-orrery/x.csv"), "a"), Saved::Failed);
    }
}
