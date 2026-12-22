use super::doc::ViewMode;
use super::view::{FilesView, Viewer};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, LineProblem, LineProblems};
use crate::ui::tokens::Space;
use crate::vm::status::Status;
use core_vm::editor::problems::{FileProblems, Problem, ProblemRun, problems_for, step_problem};
use core_vm::git_view::changes::path_key;
use crate::vm::problem_merge::root_prefix;
use crate::vm::{problem_store, share};
use gpui::{AnyElement, Context, IntoElement, SharedString, div, prelude::*};
use std::collections::BTreeMap;
use std::rc::Rc;

#[derive(Default)]
pub(super) struct ProblemState {
    pub runs: Vec<ProblemRun>,
    pub file: Option<FileProblems>,
    pub at: usize,
    pub lines: LineProblems,
}

fn by_line(items: &[Problem]) -> LineProblems {
    let mut out: BTreeMap<usize, (bool, String)> = BTreeMap::new();
    for p in items {
        let slot = out.entry((p.line as usize).saturating_sub(1)).or_default();
        slot.0 |= p.severity == "error";
        if !slot.1.is_empty() {
            slot.1.push('\n');
        }
        slot.1.push_str(&p.message);
    }
    Rc::new(out.into_iter().map(|(line, (error, text))| (line, LineProblem { error, text: text.into() })).collect())
}

pub fn runs_under(mut runs: Vec<ProblemRun>, root: &str) -> Vec<ProblemRun> {
    let mac = cfg!(target_os = "macos");
    let prefix = root_prefix(root, mac);
    for run in &mut runs {
        run.errors.retain(|e| path_key(&e.file, mac).starts_with(&prefix));
    }
    runs
}

pub(super) fn bar_line(cx: &gpui::App, item: &Problem) -> SharedString {
    SharedString::from(format!("{}: {}", item.line as usize, share::shown(cx, &item.message)))
}

impl ProblemState {
    pub fn recompute(&mut self, path: Option<&str>) {
        let next = path.and_then(|p| problems_for(&self.runs, p, cfg!(target_os = "macos")));
        if next.as_ref().map(|f| &f.items) != self.file.as_ref().map(|f| &f.items) {
            self.at = 0;
            self.lines = next.as_ref().map(|f| by_line(&f.items)).unwrap_or_default();
        }
        self.file = next;
    }

    pub fn step(&mut self, line0: f64, dir: i32) -> Option<usize> {
        let items = &self.file.as_ref()?.items;
        let ix = usize::try_from(step_problem(items, line0 + 1.0, dir)).ok()?;
        self.at = ix;
        Some(items[ix].line as usize)
    }
}

impl FilesView {
    pub fn set_problem_runs(&mut self, runs: Vec<ProblemRun>, cx: &mut Context<Self>) {
        self.problems.runs = runs_under(runs, &self.tree.root);
        self.refresh_problems(cx);
    }

    pub(super) fn refresh_problems(&mut self, cx: &mut Context<Self>) {
        let path = self.open.clone();
        self.problems.recompute(path.as_deref());
        self.sync_problem_marks(cx);
        cx.notify();
    }

    pub(super) fn sync_problem_marks(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.edit.as_ref() else { return };
        let marks = if self.open.as_deref() == Some(e.path.as_str()) { self.problems.lines.clone() } else { LineProblems::default() };
        e.editor.update(cx, |ed, cx| ed.set_problem_marks(marks, cx));
    }

    pub fn problem_lines(&self) -> &LineProblems {
        &self.problems.lines
    }

    pub fn problem_summary(&self) -> Option<(usize, usize)> {
        self.problems.file.as_ref().map(|f| (f.errors, f.warnings))
    }

    pub fn step_problem(&mut self, dir: i32, cx: &mut Context<Self>) {
        let caret = match self.edit.as_ref() {
            Some(e) => e.editor.read(cx).caret().line as f64,
            None => self.target.map_or(-1.0, |l| l as f64),
        };
        let Some(line) = self.problems.step(caret, dir) else { return };
        let line = line.saturating_sub(1);
        if let Some(e) = self.edit.as_ref() {
            e.editor.update(cx, |ed, cx| ed.go_to_line(line, cx));
        } else if self.viewer == Viewer::Text {
            if self.doc.md_on() || self.doc.tree_on() {
                self.set_doc_mode(ViewMode::Source, cx);
            }
            self.target = Some(line);
            self.scroll_to_target();
        }
        cx.notify();
    }

    pub(super) fn problem_bar(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.problems.file.clone()?;
        let item = f.items.get(self.problems.at)?.clone();
        let (icon, status) = if f.errors > 0 { (Icon::Error, Status::Error) } else { (Icon::Waiting, Status::Waiting) };
        let summary = t_args(cx, "files.problems.summary", &[("errors", f.errors.to_string()), ("warnings", f.warnings.to_string()), ("label", f.label.clone())]);
        let line = bar_line(cx, &item);
        Some(
            kit::banner(icon, status, cx)
                .id("files-problems")
                .debug_selector(|| "files-problems".into())
                .mx(Space::LG)
                .mb(Space::XS)
                .child(div().flex_none().child(summary))
                .child(kit::truncate(line))
                .child(kit::icon_button("files-problem-prev", Icon::ChevronUp, cx).tooltip(kit::tip(t(cx, "files.problems.prev"))).on_click(cx.listener(|this, _, _, cx| this.step_problem(-1, cx))))
                .child(kit::icon_button("files-problem-next", Icon::ChevronDown, cx).tooltip(kit::tip(t(cx, "files.problems.next"))).on_click(cx.listener(|this, _, _, cx| this.step_problem(1, cx))))
                .child(kit::icon_button("files-problem-clear", Icon::Close, cx).debug_selector(|| "files-problem-clear".into()).tooltip(kit::tip(t(cx, "files.problems.clear"))).on_click(cx.listener(|this, _, _, cx| this.clear_problems(cx))))
                .into_any_element(),
        )
    }

    pub fn clear_problems(&mut self, cx: &mut Context<Self>) {
        let root = self.tree.root.clone();
        crate::term::problem_scan::dismiss(&root, cx);
        if let Some(store) = problem_store::store(cx) {
            store.update(cx, |s, cx| s.clear_under(&root, cx));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_vm::editor::problems::Problem;

    fn run() -> ProblemRun {
        let p = |file: &str, line: f64, sev: &str| Problem { file: file.into(), line, col: 1.0, message: "m".into(), severity: sev.into() };
        ProblemRun { label: "tsc".into(), at: 1.0, errors: vec![p("/r/a.rs", 3.0, "error"), p("/r/a.rs", 9.0, "warning"), p("/r/b.rs", 1.0, "error")] }
    }

    #[test]
    fn recompute_filters_by_file_and_step_wraps() {
        let mut s = ProblemState { runs: vec![run()], ..Default::default() };
        s.recompute(Some("/r/a.rs"));
        assert_eq!(s.file.as_ref().map(|f| (f.errors, f.warnings)), Some((1, 1)));
        assert_eq!(s.step(0.0, 1), Some(3));
        assert_eq!(s.step(2.0, 1), Some(9));
        assert_eq!(s.at, 1);
        assert_eq!(s.step(8.0, 1), Some(3));
        assert_eq!(s.step(0.0, -1), Some(9));
        let lines: Vec<(usize, bool)> = s.lines.iter().map(|(l, m)| (*l, m.error)).collect();
        assert_eq!(lines, [(2, true), (8, false)]);
        s.recompute(Some("/r/none.rs"));
        assert!(s.lines.is_empty());
        assert!(s.file.is_none());
        assert_eq!(s.step(0.0, 1), None);
    }

    #[gpui::test]
    fn share_mode_masks_the_message_in_the_bar(cx: &mut gpui::TestAppContext) {
        let item = Problem { file: "/r/a.rs".into(), line: 4.0, col: 1.0, message: format!("token {}_{}", "ghp", "abcdefghij".repeat(3)), severity: "error".into() };
        cx.update(|cx| {
            assert!(bar_line(cx, &item).contains("abcdefghij"));
            share::install(std::sync::Arc::new(share::MemoryShare::default()), cx);
            share::toggle(cx);
            let shown = bar_line(cx, &item);
            assert!(shown.starts_with("4: ") && !shown.contains("abcdefghij"), "{shown}");
        });
    }

    #[test]
    fn files_outside_the_project_are_dropped() {
        let mut r = run();
        r.errors.push(Problem { file: "/rx/c.rs".into(), line: 1.0, col: 1.0, message: "m".into(), severity: "error".into() });
        r.errors.push(Problem { file: "/other/a.rs".into(), line: 1.0, col: 1.0, message: "m".into(), severity: "error".into() });
        let kept = runs_under(vec![r], "/r");
        assert!(kept[0].errors.iter().all(|e| e.file.starts_with("/r/")));
        assert_eq!(kept[0].errors.len(), 3);
    }
}
