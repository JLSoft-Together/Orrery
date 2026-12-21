use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{ButtonKind, SheetAct, SheetModel, SheetRow, Step};
use crate::vm::channels::{Reply, bool_of, list_of, num_of, str_of};
use crate::vm::turn::{TurnFile, parse_files, turn_summary};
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
    pub pair: Option<(String, String)>,
    pub files: Vec<TurnFile>,
    pub error: Option<String>,
    stage: Stage,
}

impl TurnReviewSheet {
    pub fn new(root: String) -> TurnReviewSheet {
        TurnReviewSheet { root, checkpoint: None, pair: None, files: Vec::new(), error: None, stage: Stage::State }
    }

    pub fn for_pair(root: String, before: String, after: String) -> TurnReviewSheet {
        TurnReviewSheet { root, checkpoint: None, pair: Some((before, after)), files: Vec::new(), error: None, stage: Stage::Diff }
    }

    fn abs(&self, path: &str) -> String {
        if std::path::Path::new(path).is_absolute() { path.to_owned() } else { format!("{}/{}", self.root.trim_end_matches(['/', '\\']), path) }
    }
}

pub fn newest_checkpoint(v: &Value) -> Option<String> {
    list_of(v, "list").iter().filter_map(|c| Some((num_of(c, "at").unwrap_or(0.0) as i64, str_of(c, "id")?.to_owned()))).max_by_key(|(at, _)| *at).map(|(_, id)| id)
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
        if let Some((before, after)) = &self.pair {
            return Some(("ccm:cp-diff", vec![json!({ "root": self.root, "id": before, "to": after })]));
        }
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
        if self.pair.is_some() {
            self.files = parse_files(data);
            return false;
        }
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
            None if self.pair.is_some() => t(cx, "agent.turn.pairHint"),
            None => t(cx, "agent.turn.hint"),
        })
    }

    fn field(&self, cx: &App) -> Option<SharedString> {
        self.pair.is_none().then(|| t(cx, "agent.turn.message"))
    }

    fn rows(&self, cx: &App) -> Vec<SheetRow> {
        self.files
            .iter()
            .map(|f| {
                let mut actions = vec![SheetAct::new("diff", t(cx, "agent.turn.diff"), ButtonKind::Ghost).icon(Icon::Diff)];
                if self.pair.is_none() {
                    actions.push(SheetAct::new("undo", t(cx, "agent.turn.undo"), ButtonKind::Danger).enabled(self.checkpoint.is_some()));
                }
                SheetRow {
                    id: f.path.clone(),
                    title: f.path.clone(),
                    badge: Some(SharedString::from(f.status.clone())),
                    meta: Some(format!("+{} -{}", f.added.unwrap_or(0), f.removed.unwrap_or(0))),
                    actions,
                    ..Default::default()
                }
            })
            .collect()
    }

    fn foot(&self, _: &[String], field: &str, cx: &App) -> Vec<SheetAct> {
        if self.pair.is_some() {
            return vec![SheetAct::new("keep", t(cx, "agent.turn.keep"), ButtonKind::Ghost)];
        }
        let ready = !self.files.is_empty() && !field.trim().is_empty() && self.pair.is_none();
        vec![
            SheetAct::new("take", t(cx, "agent.turn.take"), ButtonKind::Ghost).icon(Icon::Clock),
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
            ("take", _) if self.pair.is_none() => Step::Call { channel: "ccm:cp-take", args: vec![json!({ "root": self.root, "label": "manual" })] },
            ("commit" | "push", _) if !field.trim().is_empty() && !self.files.is_empty() && self.pair.is_none() => {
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
        if act == "take" {
            if !bool_of(v, "ok") {
                return Step::Note(t_args(cx, "agent.turn.takeFailed", &[("error", str_of(v, "error").unwrap_or("failed").to_owned())]));
            }
            self.checkpoint = None;
            self.stage = Stage::State;
            return Step::Seq(vec![Step::Note(t(cx, "agent.turn.taken")), Step::Reload]);
        }
        if !bool_of(v, "ok") {
            let err = str_of(v, "error").unwrap_or("failed");
            let key = if err == "secrets" { "agent.turn.secrets" } else { "agent.turn.failed" };
            return Step::Note(t_args(cx, key, &[("error", err.to_owned()), ("count", list_of(v, "hits").len().to_string())]));
        }
        match (act, self.stage) {
            ("undo", _) => Step::Seq(vec![Step::Note(t(cx, "agent.turn.undone")), Step::Reload]),
            (_, Stage::Push) if str_of(v, "hash").is_some() => {
                self.stage = Stage::Commit;
                Step::Seq(vec![Step::Note(t(cx, "agent.turn.pushing")), Step::Event("git.push", self.root.clone())])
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

    #[gpui::test]
    fn take_calls_cp_take_then_restarts_from_the_new_checkpoint(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| crate::ui::i18n::set_locale(ui_base::i18n::Locale::En, cx));
        let mut s = TurnReviewSheet::new("/r".into());
        s.checkpoint = Some("old".into());
        let step = cx.update(|cx| s.act("take", None, &[], "", cx));
        assert_eq!(step, Step::Call { channel: "ccm:cp-take", args: vec![json!({ "root": "/r", "label": "manual" })] });
        let done = cx.update(|cx| s.replied("take", &Ok(json!({ "ok": true, "id": "n" })), cx));
        assert!(matches!(done, Step::Seq(_)));
        assert_eq!(s.checkpoint, None);
        assert_eq!(s.load().map(|l| l.0), Some("ccm:cp-state"));
        let failed = cx.update(|cx| s.replied("take", &Ok(json!({ "ok": false, "error": "no repo" })), cx));
        assert!(matches!(failed, Step::Note(_)));
        let mut pair = TurnReviewSheet::for_pair("/r".into(), "b".into(), "a".into());
        assert_eq!(cx.update(|cx| pair.act("take", None, &[], "", cx)), Step::Nothing);
    }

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

    #[gpui::test]
    fn pair_sheet_diffs_before_to_after_and_blocks_commit_undo(cx: &mut gpui::TestAppContext) {
        let mut s = TurnReviewSheet::for_pair("/r".into(), "b1".into(), "a1".into());
        assert_eq!(s.load(), Some(("ccm:cp-diff", vec![json!({ "root": "/r", "id": "b1", "to": "a1" })])));
        assert!(!s.parse(&json!({ "ok": true, "files": [{ "path": "src/a.rs", "status": "M", "added": 2, "removed": 1 }] })));
        assert_eq!(s.files.len(), 1);
        assert_eq!(s.checkpoint, None);
        assert_eq!(cx.update(|cx| s.act("commit", None, &[], "msg", cx)), Step::Nothing);
        assert_eq!(cx.update(|cx| s.act("undo", Some("src/a.rs"), &[], "", cx)), Step::Nothing);
        assert!(!s.parse(&json!({ "ok": false, "error": "unknown" })));
        assert_eq!(s.error.as_deref(), Some("unknown"));
    }
}
