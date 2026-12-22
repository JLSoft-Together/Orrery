use crate::ui::i18n::{t, t_args};
use crate::ui::kit::{ButtonKind, SheetAct, SheetRow, Step};
use crate::vm::channels::{bool_of, str_of};
use crate::vm::git::GitPatchAction;
use crate::vm::git_patch::DiffPatch;
use gpui::{App, SharedString};
use serde_json::{Value, json};

const PREVIEW_LINES: usize = 3;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HunkView {
    pub path: String,
    pub patch: DiffPatch,
    pub too_large: bool,
    pub pending: Option<usize>,
    pub live: Option<Live>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Live {
    pub from: String,
    pub seen: String,
}

impl HunkView {
    pub fn new(path: &str) -> HunkView {
        HunkView { path: path.to_owned(), ..Default::default() }
    }

    pub fn live(path: &str, from: &str) -> HunkView {
        HunkView { live: Some(Live { from: from.to_owned(), seen: String::new() }), ..HunkView::new(path) }
    }

    pub fn load_live(&self, root: &str) -> Option<(&'static str, Vec<Value>)> {
        let live = self.live.as_ref()?;
        Some(("ccm:cp-file-diff", vec![json!({ "root": root, "from": live.from, "path": self.path })]))
    }

    pub fn load(&self, root: &str, before: &str, after: &str) -> (&'static str, Vec<Value>) {
        ("ccm:cp-file-diff", vec![json!({ "root": root, "from": before, "to": after, "path": self.path })])
    }

    pub fn parse(&mut self, data: &Value) {
        if let Some(live) = &mut self.live {
            live.seen = str_of(data, "seen").unwrap_or_default().to_owned();
        }
        self.too_large = data.get("tooLarge").and_then(Value::as_bool).unwrap_or(false);
        self.patch = if self.too_large { DiffPatch::default() } else { DiffPatch::parse(str_of(data, "text").unwrap_or("")) };
    }

    pub fn rows(&self, cx: &App) -> Vec<SheetRow> {
        (0..self.patch.hunks.len())
            .map(|i| SheetRow {
                id: i.to_string(),
                title: self.patch.hunks[i].first().cloned().unwrap_or_default(),
                detail: Some(self.patch.preview(i, PREVIEW_LINES).join("   ")),
                actions: vec![SheetAct::new("revhunk", t(cx, "agent.turn.hunkRevert"), ButtonKind::Danger).enabled(self.patch.can_apply())],
                ..Default::default()
            })
            .collect()
    }

    pub fn foot(&self, cx: &App) -> Vec<SheetAct> {
        vec![SheetAct::new("hunkback", t(cx, "agent.turn.hunkBack"), ButtonKind::Ghost)]
    }

    pub fn hint(&self, cx: &App) -> SharedString {
        if self.too_large {
            return t(cx, "agent.turn.hunkTooLarge");
        }
        t_args(cx, if self.live.is_some() { "agent.turn.hunkLiveHint" } else { "agent.turn.hunkHint" }, &[("path", self.path.clone())])
    }

    pub fn revert(&mut self, root: &str, row: &str) -> Step {
        let Some(i) = row.parse::<usize>().ok() else { return Step::Nothing };
        let Some(patch) = self.patch.patch(i, GitPatchAction::Discard) else { return Step::Nothing };
        self.pending = Some(i);
        let mut req = json!({ "root": root, "path": self.path, "patch": patch });
        if let Some(live) = &self.live {
            req["from"] = json!(live.from);
            req["seen"] = json!(live.seen);
        }
        Step::Call { channel: "ccm:cp-revert-hunk", args: vec![req] }
    }

    pub fn reverted(&mut self, v: &Value, cx: &App) -> Step {
        let Some(i) = self.pending.take() else { return Step::Nothing };
        if bool_of(v, "ok") {
            if i < self.patch.hunks.len() {
                self.patch.hunks.remove(i);
            }
            return self.settled(t(cx, "agent.turn.hunkReverted"));
        }
        match str_of(v, "error") {
            Some("cancelled") => Step::Nothing,
            Some("stale") if self.live.is_some() => self.settled(t(cx, "agent.turn.hunkLiveStale")),
            Some("stale") => Step::Note(t(cx, "agent.turn.hunkStale")),
            other => Step::Note(t_args(cx, "agent.turn.hunkFailed", &[("error", other.unwrap_or("failed").to_owned())])),
        }
    }

    fn settled(&self, note: SharedString) -> Step {
        if self.live.is_some() { Step::Seq(vec![Step::Note(note), Step::Reload]) } else { Step::Note(note) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAW: &str = "diff --git a/x b/x\nindex 1..2 100644\n--- a/x\n+++ b/x\n@@ -1,2 +1,2 @@\n-a\n+b\n c\n@@ -9 +9 @@\n-y\n+z\n";

    #[test]
    fn parse_splits_hunks_and_load_names_the_pair() {
        let mut h = HunkView::new("src/x.rs");
        assert_eq!(h.load("/r", "b", "a").1, vec![json!({ "root": "/r", "from": "b", "to": "a", "path": "src/x.rs" })]);
        h.parse(&json!({ "ok": true, "text": RAW, "tooLarge": false }));
        assert_eq!(h.patch.hunks.len(), 2);
        h.parse(&json!({ "ok": true, "text": "", "tooLarge": true }));
        assert!(h.too_large && h.patch.hunks.is_empty());
    }

    #[gpui::test]
    fn revert_confirms_once_then_drops_the_hunk_on_ok(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| crate::ui::i18n::set_locale(ui_base::i18n::Locale::En, cx));
        let mut h = HunkView::new("src/x.rs");
        h.parse(&json!({ "ok": true, "text": RAW, "tooLarge": false }));
        let rows = cx.update(|cx| h.rows(cx));
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].title, "@@ -1,2 +1,2 @@");
        let Step::Call { channel, args } = h.revert("/r", "1") else { panic!("expected a call") };
        assert_eq!(channel, "ccm:cp-revert-hunk");
        assert_eq!(args[0]["path"], "src/x.rs");
        assert!(args[0]["patch"].as_str().unwrap().contains("@@ -9 +9 @@\n-y\n+z"));
        let done = cx.update(|cx| h.reverted(&json!(true), cx));
        assert!(matches!(done, Step::Note(_)));
        let ok = cx.update(|cx| h.reverted(&json!({ "ok": true }), cx));
        assert_eq!(ok, Step::Nothing);
        h.pending = Some(1);
        let _ = cx.update(|cx| h.reverted(&json!({ "ok": true }), cx));
        assert_eq!(h.patch.hunks.len(), 1);
        assert_eq!(h.revert("/r", "9"), Step::Nothing);
        assert_eq!(h.revert("/r", "x"), Step::Nothing);
        h.pending = Some(0);
        let cancelled = cx.update(|cx| h.reverted(&json!({ "ok": false, "error": "cancelled" }), cx));
        assert_eq!(cancelled, Step::Nothing);
        assert_eq!(h.patch.hunks.len(), 1);
    }

    #[gpui::test]
    fn a_live_hunk_carries_what_was_shown_and_reloads_after(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| crate::ui::i18n::set_locale(ui_base::i18n::Locale::En, cx));
        let mut h = HunkView::live("src/x.rs", "cp1");
        assert_eq!(h.load_live("/r"), Some(("ccm:cp-file-diff", vec![json!({ "root": "/r", "from": "cp1", "path": "src/x.rs" })])));
        assert_eq!(HunkView::new("src/x.rs").load_live("/r"), None);
        h.parse(&json!({ "ok": true, "text": RAW, "tooLarge": false, "seen": "100644 blob 7" }));
        let Step::Call { args, .. } = h.revert("/r", "0") else { panic!("expected a call") };
        assert_eq!((args[0]["from"].as_str(), args[0]["seen"].as_str()), (Some("cp1"), Some("100644 blob 7")));
        for reply in [json!({ "ok": true }), json!({ "ok": false, "error": "stale" })] {
            h.pending = Some(0);
            let Step::Seq(steps) = cx.update(|cx| h.reverted(&reply, cx)) else { panic!("expected a note and a reload") };
            assert!(matches!(steps.as_slice(), [Step::Note(_), Step::Reload]));
        }
        h.pending = Some(0);
        assert_eq!(cx.update(|cx| h.reverted(&json!({ "ok": false, "error": "cancelled" }), cx)), Step::Nothing);
    }

    #[gpui::test]
    fn stale_and_failed_replies_keep_the_hunk(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| crate::ui::i18n::set_locale(ui_base::i18n::Locale::En, cx));
        let mut h = HunkView::new("src/x.rs");
        h.parse(&json!({ "ok": true, "text": RAW, "tooLarge": false }));
        h.pending = Some(0);
        let stale = cx.update(|cx| h.reverted(&json!({ "ok": false, "error": "stale" }), cx));
        assert_eq!(stale, Step::Note(cx.update(|cx| t(cx, "agent.turn.hunkStale"))));
        h.pending = Some(0);
        let busy = cx.update(|cx| h.reverted(&json!({ "ok": false, "error": "busy" }), cx));
        assert!(matches!(busy, Step::Note(n) if n.contains("busy")));
        assert_eq!(h.patch.hunks.len(), 2);
    }
}
