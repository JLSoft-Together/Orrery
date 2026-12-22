use super::code_editor::CodeEditor;
use super::editor_buf::Pos;
use super::text::{Tone, icon};
use super::tip::tip;
use crate::ui::icons::Icon;
use crate::ui::tokens::Space;
use crate::ui::tokens::shell::Files;
use crate::vm::status::Status;
use gpui::{AnyElement, App, Context, ElementId, IntoElement, Pixels, SharedString, div, prelude::*, px};
use std::collections::BTreeMap;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub struct LineProblem {
    pub error: bool,
    pub text: SharedString,
}

pub type LineProblems = Rc<BTreeMap<usize, LineProblem>>;

pub fn mark_slot(marks: &LineProblems) -> Pixels {
    if marks.is_empty() { px(0.0) } else { Files::ROW_ICON + Space::XS }
}

pub fn problem_mark(id: impl Into<ElementId>, line: usize, mark: &LineProblem, row: Pixels, cx: &App) -> AnyElement {
    let (glyph, status, kind) = if mark.error { (Icon::Error, Status::Error, "error") } else { (Icon::Waiting, Status::Waiting, "warning") };
    div()
        .id(id)
        .debug_selector(move || format!("problem-mark-{line}-{kind}"))
        .absolute()
        .top_0()
        .left_0()
        .w(Files::ROW_ICON + Space::XS)
        .h(row)
        .flex()
        .items_center()
        .justify_center()
        .child(icon(glyph, Tone::Status(status), cx).size(Files::ROW_ICON))
        .tooltip(tip(SharedString::from(crate::vm::share::shown(cx, &mark.text))))
        .into_any_element()
}

impl CodeEditor {
    pub fn go_to_line(&mut self, line: usize, cx: &mut Context<Self>) {
        self.st.move_to(Pos { line: line.min(self.line_count() - 1), col: 0 }, false);
        self.after(false, cx);
        self.seek(line, cx);
    }

    pub fn set_problem_marks(&mut self, marks: LineProblems, cx: &mut Context<Self>) {
        if self.marks != marks {
            self.marks = marks;
            cx.notify();
        }
    }

    pub fn replace_all(&mut self, text: &str, cx: &mut Context<Self>) {
        let all = 0..self.st.buf().utf16_len();
        self.st.commit(Some(all), &text.replace('\r', ""));
        self.after(true, cx);
    }

    pub fn is_composing(&self) -> bool {
        self.st.is_composing()
    }

    pub fn problem_marks(&self) -> &LineProblems {
        &self.marks
    }
}
