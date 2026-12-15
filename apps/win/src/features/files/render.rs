use super::view::{FilesView, FindInFile, TreePhase, Viewer};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, CodeLine, LineTone, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::files::FileError;
use crate::vm::tree::project_name;
use gpui::{AnyElement, Context, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*, uniform_list};
use std::ops::Range;

fn error_key(e: FileError) -> &'static str {
    match e {
        FileError::NotFound => "files.err.notFound",
        FileError::Denied => "files.err.denied",
        FileError::Unavailable => "files.err.unavailable",
    }
}

fn size_label(n: u64) -> String {
    if n >= 1 << 20 { format!("{:.1} MB", n as f64 / f64::from(1u32 << 20)) } else { format!("{} KB", n.div_ceil(1024)) }
}

impl FilesView {
    fn tree_rows_el(&self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        range
            .filter_map(|ix| self.rows.get(ix).map(|r| (ix, r.clone())))
            .map(|(ix, r)| {
                let sel = self.open.as_deref() == Some(r.entry.path.as_str());
                let mut fold = kit::fold_slot(("ft-fold", ix));
                if r.entry.is_dir {
                    fold = fold.child(kit::icon(if r.expanded { Icon::ChevronDown } else { Icon::ChevronRight }, Tone::Tertiary, cx));
                }
                let path = r.entry.path.clone();
                let is_dir = r.entry.is_dir;
                kit::list_row(("ft-row", ix), sel, cx)
                    .pl(kit::indent(r.depth))
                    .child(fold)
                    .child(kit::icon(if is_dir { Icon::Folder } else { Icon::File }, Tone::Tertiary, cx))
                    .child(kit::truncate(SharedString::from(r.entry.name.clone())))
                    .when(r.loading, |d| d.child(kit::icon(Icon::Working, Tone::Tertiary, cx)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if is_dir {
                            this.toggle(&path, cx);
                        } else {
                            this.open_file(&path, None, cx);
                        }
                    }))
                    .into_any_element()
            })
            .collect()
    }

    fn code_rows(&self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let lines = self.lines.clone();
        let current = self.find.current().cloned();
        range
            .filter_map(|ix| lines.get(ix).map(|l| (ix, l)))
            .map(|(ix, l)| {
                let marks = self.find.on_line(ix);
                let cur = current.as_ref().filter(|m| m.line == ix).map(|m| m.range.clone());
                let tone = if self.target == Some(ix) { LineTone::Target } else { LineTone::Plain };
                let gutters = [u32::try_from(ix + 1).ok()];
                kit::code_line(("fv-line", ix), CodeLine { gutters: &gutters, text: l, tone, marks: &marks, current: cur }, cx).into_any_element()
            })
            .collect()
    }

    fn tree_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let body: AnyElement = match &self.phase {
            TreePhase::Loading => kit::shimmer(6, cx).into_any_element(),
            TreePhase::Empty => kit::caption(t(cx, "files.emptyDir"), cx).p(Space::MD).into_any_element(),
            TreePhase::Failed(e) => kit::caption(t(cx, error_key(*e)), cx).p(Space::MD).into_any_element(),
            TreePhase::Ready => uniform_list("files-tree", self.rows.len(), cx.processor(|this, r: Range<usize>, _, cx| this.tree_rows_el(r, cx)))
                .track_scroll(&self.tree_scroll)
                .size_full()
                .into_any_element(),
        };
        kit::sidebar(cx).w(Size::TREE).child(body).into_any_element()
    }

    fn viewer_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let msg = |icon, title: SharedString, body: SharedString, cx: &mut Context<Self>| kit::empty_state(icon, title, body, cx).into_any_element();
        match &self.viewer {
            Viewer::None => msg(Icon::File, t(cx, "files.pick.title"), t(cx, "files.pick.body"), cx),
            Viewer::Loading => kit::shimmer(10, cx).p(Space::XL).into_any_element(),
            Viewer::Binary(n) => msg(Icon::File, t(cx, "files.binary"), SharedString::from(size_label(*n)), cx),
            Viewer::TooLarge(n) => msg(Icon::File, t(cx, "files.tooLarge"), SharedString::from(size_label(*n)), cx),
            Viewer::Failed(e) => msg(Icon::Error, t(cx, "files.err.title"), t(cx, error_key(*e)), cx),
            Viewer::Text => uniform_list("files-code", self.lines.len(), cx.processor(|this, r: Range<usize>, _, cx| this.code_rows(r, cx)))
                .track_scroll(&self.code_scroll)
                .size_full()
                .py(Space::SM)
                .into_any_element(),
        }
    }

    fn find_label(&self, cx: &mut Context<Self>) -> SharedString {
        let n = self.find.matches.len();
        if self.query.is_empty() {
            return SharedString::default();
        }
        if n == 0 {
            return t(cx, "find.none");
        }
        t_args(cx, "find.count", &[("at", (self.find.at + 1).to_string()), ("total", n.to_string())])
    }

    fn on_find_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match ev.keystroke.key.as_str() {
            "enter" => self.step(!ev.keystroke.modifiers.shift, cx),
            "escape" => {
                self.set_query("", cx);
                window.focus(&self.focus, cx);
            }
            _ => return,
        }
        cx.stop_propagation();
    }
}

impl Render for FilesView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = self.open.as_deref().map(|p| p.strip_prefix(self.tree.root.as_str()).unwrap_or(p).trim_start_matches(['/', '\\']).to_owned()).unwrap_or_default();
        let label = self.find_label(cx);
        let head = kit::pane_header(cx)
            .child(kit::icon(Icon::Folder, Tone::Tertiary, cx))
            .child(kit::strong(SharedString::from(project_name(&self.tree.root)), Tone::Primary, cx).flex_none())
            .child(kit::crumb_sep(cx))
            .child(kit::truncate(SharedString::from(name)))
            .child(
                div()
                    .id("files-find")
                    .w(Size::FIND_W)
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(Space::XS)
                    .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.on_find_key(ev, window, cx)))
                    .child(div().flex_1().min_w_0().child(self.input.clone()))
                    .child(kit::caption(label, cx).flex_none())
                    .child(kit::icon_button("files-prev", Icon::ChevronUp, cx).on_click(cx.listener(|this, _, _, cx| this.step(false, cx))))
                    .child(kit::icon_button("files-next", Icon::ChevronDown, cx).on_click(cx.listener(|this, _, _, cx| this.step(true, cx)))),
            );
        div()
            .id("files")
            .key_context("Files")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &FindInFile, window, cx| this.focus_find(window, cx)))
            .size_full()
            .flex()
            .flex_col()
            .child(head)
            .child(div().flex_1().min_h_0().flex().child(self.tree_panel(cx)).child(div().flex_1().min_w_0().h_full().child(self.viewer_panel(cx))))
    }
}
