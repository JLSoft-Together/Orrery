use super::view::FilesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit;
use crate::ui::tokens::Space;
use crate::vm::status::Status;
use core_vm::editor::problems::{FileProblems, ProblemRun, problems_for, step_problem};
use gpui::{AnyElement, Context, IntoElement, SharedString, div, prelude::*};

#[derive(Default)]
pub(super) struct ProblemState {
    pub runs: Vec<ProblemRun>,
    pub file: Option<FileProblems>,
    pub at: usize,
}

impl ProblemState {
    pub fn recompute(&mut self, path: Option<&str>) {
        self.file = path.and_then(|p| problems_for(&self.runs, p, cfg!(target_os = "macos")));
        self.at = 0;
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
        self.problems.runs = runs;
        let path = self.open.clone();
        self.problems.recompute(path.as_deref());
        cx.notify();
    }

    pub fn problem_summary(&self) -> Option<(usize, usize)> {
        self.problems.file.as_ref().map(|f| (f.errors, f.warnings))
    }

    pub fn step_problem(&mut self, dir: i32, cx: &mut Context<Self>) {
        let caret = self.edit.as_ref().map_or(0.0, |e| e.editor.read(cx).caret().line as f64);
        let Some(line) = self.problems.step(caret, dir) else { return };
        if let Some(e) = self.edit.as_ref() {
            e.editor.update(cx, |ed, cx| ed.seek(line.saturating_sub(1), cx));
        }
        cx.notify();
    }

    pub(super) fn problem_bar(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.problems.file.clone()?;
        let item = f.items.get(self.problems.at)?.clone();
        let (icon, status) = if f.errors > 0 { (Icon::Error, Status::Error) } else { (Icon::Waiting, Status::Waiting) };
        let summary = t_args(cx, "files.problems.summary", &[("errors", f.errors.to_string()), ("warnings", f.warnings.to_string()), ("label", f.label.clone())]);
        let line = SharedString::from(format!("{}: {}", item.line as usize, item.message));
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
                .into_any_element(),
        )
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
        s.recompute(Some("/r/none.rs"));
        assert!(s.file.is_none());
        assert_eq!(s.step(0.0, 1), None);
    }
}
