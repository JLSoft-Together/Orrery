use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{Reply, bool_of, list_of, num_of, str_of};
use crate::vm::turn::{TurnFile, turn_summary};
use gpui::{App, SharedString};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    State,
    Diff,
    Commit,
    Push,
}

pub struct TurnReviewSheet {
    pub root: String,
    pub checkpoint: Option<String>,
    pub files: Vec<TurnFile>,
    pub error: Option<String>,
    stage: Stage,
}

impl TurnReviewSheet {
    pub fn new(root: String) -> TurnReviewSheet {
        TurnReviewSheet { root, checkpoint: None, files: Vec::new(), error: None, stage: Stage::State }
    }

    fn abs(&self, path: &str) -> String {
        if std::path::Path::new(path).is_absolute() { path.to_owned() } else { format!("{}/{}", self.root.trim_end_matches(['/', '\\']), path) }
    }
}

pub fn newest_checkpoint(v: &Value) -> Option<String> {
    list_of(v, "list").iter().filter_map(|c| Some((num_of(c, "at").unwrap_or(0.0) as i64, str_of(c, "id")?.to_owned()))).max_by_key(|(at, _)| *at).map(|(_, id)| id)
}

pub fn parse_files(v: &Value) -> Vec<TurnFile> {
    list_of(v, "files")
        .iter()
        .filter_map(|f| {
            Some(TurnFile {
                path: str_of(f, "path")?.to_owned(),
                status: str_of(f, "status").unwrap_or("M").to_owned(),
                added: num_of(f, "added").map(|n| n as u64),
                removed: num_of(f, "removed").map(|n| n as u64),
            })
        })
        .collect()
}

impl SheetModel for TurnReviewSheet {
    fn id(&self) -> &'static str {
        "turn"
    }

    fn icon(&self) -> Icon {
        Icon::Check
    }

    fn title(&self, cx: &App) -> SharedString {
        t(cx, "agent.turn.title")
    }

    fn wide(&self) -> bool {
        true
    }

    fn load(&self) -> Option<(&'static str, Vec<Value>)> {
        match &self.checkpoint {
            None => Some(("ccm:cp-state", vec![json!(self.root)])),
            Some(id) => Some(("ccm:cp-diff", vec![json!({ "root": self.root, "id": id })])),
        }
    }

    fn parse(&mut self, data: &Value) -> bool {
        if !bool_of(data, "ok") {
            self.error = Some(str_of(data, "error").unwrap_or("failed").to_owned());
            return false;
        }
        self.error = None;
        if self.checkpoint.is_none() {
            self.checkpoint = newest_checkpoint(data);
            self.stage = Stage::Diff;
            return self.checkpoint.is_some();
        }
        self.files = parse_files(data);
        false
    }

    fn stats(&self, cx: &App) -> Vec<(SharedString, SharedString)> {
        turn_summary(&self.files).map_or_else(Vec::new, |s| {
            vec![(t(cx, "agent.turn.files"), SharedString::from(s.files.to_string())), (t(cx, "agent.turn.lines"), SharedString::from(format!("+{} -{}", s.added, s.removed)))]
        })
    }

    fn hint(&self, cx: &App) -> Option<SharedString> {
        Some(match &self.error {
            Some(e) => t_args(cx, "agent.turn.error", &[("error", e.clone())]),
            None => t(cx, "agent.turn.hint"),
        })
    }

    fn field(&self, cx: &App) -> Option<SharedString> {
        Some(t(cx, "agent.turn.message"))
    }

    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        self.files
            .iter()
            .map(|f| SheetRow {
                id: f.path.clone(),
                title: f.path.clone(),
                badge: Some(SharedString::from(f.status.clone())),
                meta: Some(format!("+{} -{}", f.added.unwrap_or(0), f.removed.unwrap_or(0))),
                actions: vec![
                    SheetAct::new("diff", t(cx, "agent.turn.diff"), ButtonKind::Ghost).icon(Icon::Diff),
                    SheetAct::new("undo", t(cx, "agent.turn.undo"), ButtonKind::Danger).enabled(self.checkpoint.is_some()),
                ],
                ..Default::default()
            })
            .collect()
    }

    fn foot(&self, _: &[String], field: &str, cx: &App) -> Vec<SheetAct> {
        let ready = !self.files.is_empty() && !field.trim().is_empty();
        vec![
            SheetAct::new("keep", t(cx, "agent.turn.keep"), ButtonKind::Ghost),
            SheetAct::new("push", t(cx, "agent.turn.commitPush"), ButtonKind::Secondary).enabled(ready),
            SheetAct::new("commit", t(cx, "agent.turn.commit"), ButtonKind::Primary).icon(Icon::Commit).enabled(ready),
        ]
    }

    fn act(&mut self, act: &str, row: Option<&str>, _: &[String], field: &str, _: &App) -> Step {
        match (act, row) {
            ("diff", Some(p)) => Step::Open(self.abs(p)),
            ("undo", Some(p)) => match &self.checkpoint {
                Some(id) => Step::Call { channel: "ccm:cp-restore", args: vec![json!({ "root": self.root, "id": id, "paths": [p] })] },
                None => Step::Nothing,
            },
            ("keep", _) => Step::Close,
            ("commit" | "push", _) if !field.trim().is_empty() && !self.files.is_empty() => {
                self.stage = if act == "push" { Stage::Push } else { Stage::Commit };
                Step::Call { channel: "ccm:git-commit", args: vec![json!({ "root": self.root, "message": field.trim(), "scan": true })] }
            }
            _ => Step::Nothing,
        }
    }

    fn replied(&mut self, act: &str, reply: &Reply, cx: &App) -> Step {
        let v = match reply {
            Ok(v) => v,
            Err(e) => return Step::Note(t_args(cx, e.key(), &[("detail", e.detail())])),
        };
        if !bool_of(v, "ok") {
            let err = str_of(v, "error").unwrap_or("failed");
            let key = if err == "secrets" { "agent.turn.secrets" } else { "agent.turn.failed" };
            return Step::Note(t_args(cx, key, &[("error", err.to_owned()), ("count", list_of(v, "hits").len().to_string())]));
        }
        match (act, self.stage) {
            ("undo", _) => Step::Seq(vec![Step::Note(t(cx, "agent.turn.undone")), Step::Reload]),
            (_, Stage::Push) if str_of(v, "hash").is_some() => {
                self.stage = Stage::Commit;
                Step::Seq(vec![Step::Note(t(cx, "agent.turn.pushing")), Step::Call { channel: "ccm:git-push", args: vec![json!({ "root": self.root })] }])
            }
            (_, Stage::Commit) if str_of(v, "hash").is_some() => {
                Step::Seq(vec![Step::Field(String::new()), Step::Note(t_args(cx, "agent.turn.committed", &[("hash", str_of(v, "hash").unwrap_or("").chars().take(8).collect())]))])
            }
            _ => Step::Note(t(cx, "agent.turn.pushed")),
        }
    }

    fn empty(&self, cx: &App) -> (SharedString, SharedString) {
        (t(cx, "agent.turn.emptyTitle"), t(cx, "agent.turn.emptyBody"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_newest_checkpoint_then_diff() {
        let mut s = TurnReviewSheet::new("/r".into());
        assert_eq!(s.load().map(|l| l.0), Some("ccm:cp-state"));
        assert!(s.parse(&json!({ "ok": true, "list": [{ "id": "a", "at": 1 }, { "id": "b", "at": 9 }] })));
        assert_eq!(s.checkpoint.as_deref(), Some("b"));
        assert_eq!(s.load().map(|l| l.1), Some(vec![json!({ "root": "/r", "id": "b" })]));
        assert!(!s.parse(&json!({ "ok": true, "files": [{ "path": "src/a.rs", "status": "M", "added": 3 }] })));
        assert_eq!(s.files.len(), 1);
        assert_eq!(s.abs("src/a.rs"), "/r/src/a.rs");
        let mut none = TurnReviewSheet::new("/r".into());
        assert!(!none.parse(&json!({ "ok": true, "list": [] })));
        assert!(!none.parse(&json!({ "ok": false, "error": "denied" })));
        assert_eq!(none.error.as_deref(), Some("denied"));
    }
}
