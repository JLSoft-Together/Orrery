use super::explore::SearchOpt;
use super::look;
use super::view::FilesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::shell::Files;
use crate::ui::tokens::{Size, Space, Type};
use crate::vm::explorer_find::Phase;
use crate::vm::explorer_tabs::{ExplorerTab, enabled, next_tab};
use crate::vm::status::Status;
use crate::vm::tree::project_name;
use core_vm::search_view::{HitRun, SearchRow, hit_runs};
use core_vm::todo_view::TODO_TAGS;
use gpui::{AnyElement, Context, FontWeight, IntoElement, KeyDownEvent, SharedString, div, list, prelude::*};

fn split_name(path: &str) -> (String, String) {
    match path.rsplit_once('/') {
        Some((dir, name)) => (name.to_owned(), dir.to_owned()),
        None => (path.to_owned(), String::new()),
    }
}

impl FilesView {
    pub(super) fn side_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let body = match self.explore.tab {
            ExplorerTab::Files => self.tree_panel(cx),
            ExplorerTab::Search => self.search_panel(cx),
            ExplorerTab::Todo => self.todo_panel(cx),
        };
        let reason = (self.explore.repo == Some(false)).then(|| kit::caption(t(cx, "files.tab.noRepo"), cx).px(Space::MD).pb(Space::XS));
        let actions = self.toolbar_actions(cx);
        let bar = look::tree_toolbar(SharedString::from(project_name(&self.tree.root)), cx).children(actions);
        let entry = self.entry_bar(cx);
        div().debug_selector(|| "files-side-col".into()).size_full().flex().flex_col().child(bar).child(self.tabs_el(cx)).children(reason).children(entry).child(div().flex_1().min_h_0().child(body)).into_any_element()
    }

    fn tabs_el(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let faint = theme(cx).ink_faint;
        let mut strip = kit::segmented(cx);
        for tab in ExplorerTab::ALL {
            let label = t(cx, tab.key());
            let id = ("files-tab", tab as usize);
            if enabled(tab, self.explore.repo) {
                strip = strip.child(kit::segment(id, label, tab == self.explore.tab, cx).on_click(cx.listener(move |this, _, window, cx| {
                    window.focus(&this.explore.tabs_focus, cx);
                    this.set_tab(tab, cx);
                })));
            } else {
                strip = strip.child(div().id(id).px(Space::MD).h(Size::SEG).flex().items_center().text_size(Type::SM).text_color(faint).tooltip(kit::tip(t(cx, "files.tab.noRepo"))).child(label));
            }
        }
        div()
            .id("files-tabs")
            .track_focus(&self.explore.tabs_focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                let forward = match ev.keystroke.key.as_str() {
                    "right" => true,
                    "left" => false,
                    _ => return,
                };
                let next = next_tab(this.explore.tab, this.explore.repo, forward);
                this.set_tab(next, cx);
                cx.stop_propagation();
            }))
            .flex_none()
            .px(Space::MD)
            .py(Space::XS)
            .child(strip)
            .into_any_element()
    }

    fn opt_chip(&self, id: &'static str, label: &'static str, on: bool, opt: SearchOpt, tip_key: &str, cx: &mut Context<Self>) -> AnyElement {
        kit::filter_chip(id, None, label, None, on, cx).tooltip(kit::tip(t(cx, tip_key))).on_click(cx.listener(move |this, _, _, cx| this.toggle_opt(opt, cx))).into_any_element()
    }

    fn search_status(&self, cx: &mut Context<Self>) -> SharedString {
        let s = &self.explore.search;
        match s.phase {
            Phase::Idle => t(cx, "files.search.hint"),
            Phase::Busy => t(cx, "files.search.busy"),
            Phase::Failed(e) => t(cx, e.key()),
            Phase::Done => {
                let (n, files) = s.summary();
                let mut text = if n == 0 { t(cx, "files.search.none").to_string() } else { t_args(cx, "files.search.summary", &[("n", n.to_string()), ("files", files.to_string())]).to_string() };
                if s.truncated {
                    text.push_str(" - ");
                    text.push_str(&t(cx, "files.search.cut"));
                }
                SharedString::from(text)
            }
        }
    }

    fn search_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let o = self.explore.search.opts;
        let toggles = div()
            .flex()
            .items_center()
            .gap(Space::XS)
            .child(self.opt_chip("files-opt-case", "Aa", o.case, SearchOpt::Case, "files.search.case", cx))
            .child(self.opt_chip("files-opt-word", "ab", o.word, SearchOpt::Word, "files.search.word", cx))
            .child(self.opt_chip("files-opt-regex", ".*", o.regex, SearchOpt::Regex, "files.search.regex", cx));
        let status = kit::caption(self.search_status(cx), cx).px(Space::MD).py(Space::XS);
        let list = list(self.explore.search_list.clone(), cx.processor(|this, ix: usize, _, cx| this.search_row_el(ix, cx)))
            .size_full();
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().flex_none().px(Space::MD).child(self.explore.input.clone()))
            .child(div().flex_none().px(Space::MD).py(Space::XS).child(toggles))
            .child(status)
            .child(div().flex_1().min_h_0().child(list))
            .into_any_element()
    }

    fn file_row(&self, ix: usize, id: &'static str, path: &str, count: usize, collapsed: bool, cx: &mut Context<Self>) -> AnyElement {
        let (name, dir) = split_name(path);
        let p = path.to_owned();
        kit::list_row((id, ix), false, cx)
            .h(Files::FIND_HIT_H)
            .debug_selector(move || format!("{id}-{ix}"))
            .child(kit::icon(if collapsed { Icon::ChevronRight } else { Icon::ChevronDown }, Tone::Tertiary, cx))
            .child(kit::icon(super::kind::file_icon(&name), Tone::Tertiary, cx))
            .child(kit::strong(SharedString::from(name), Tone::Primary, cx).flex_none())
            .child(kit::caption(SharedString::from(dir), cx).flex_1().min_w_0().overflow_hidden())
            .child(kit::count(count, cx))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_hit_file(&p, cx)))
            .into_any_element()
    }

    fn hit_text(&self, text: &str) -> Vec<HitRun> {
        let text = text.trim_start();
        match &self.explore.search.searched {
            Some(q) => hit_runs(text, q),
            None => vec![HitRun { text: text.to_owned(), hit: false }],
        }
    }

    fn marked(&self, runs: Vec<HitRun>, cx: &mut Context<Self>) -> AnyElement {
        let accent = theme(cx).accent;
        let mut body = div().flex().flex_1().min_w_0().overflow_hidden().whitespace_nowrap();
        for r in runs {
            let piece = div().child(SharedString::from(r.text));
            body = body.child(if r.hit { piece.text_color(accent).font_weight(FontWeight::SEMIBOLD) } else { piece });
        }
        body.into_any_element()
    }

    fn match_row(&self, ix: usize, id: &'static str, at: (&str, f64), runs: Vec<HitRun>, lead: Option<AnyElement>, cx: &mut Context<Self>) -> AnyElement {
        let (rel, ln) = (at.0.to_owned(), at.1);
        let body = if let [only] = runs.as_slice()
            && !only.hit
        {
            kit::truncate(SharedString::from(only.text.clone())).into_any_element()
        } else {
            self.marked(runs, cx)
        };
        kit::list_row((id, ix), false, cx)
            .h(Files::FIND_LINE_H)
            .debug_selector(move || format!("{id}-{ix}"))
            .text_size(Type::SM)
            .pl(kit::indent(1))
            .children(lead)
            .child(kit::caption(SharedString::from((ln as u64).to_string()), cx).w(Size::AGE).flex_none())
            .child(body)
            .on_click(cx.listener(move |this, _, _, cx| this.open_hit(&rel, ln, cx)))
            .into_any_element()
    }

    fn search_row_el(&self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        match self.explore.search.rows.get(ix).cloned() {
            Some(SearchRow::File { path, count, collapsed, .. }) => self.file_row(ix, "fs-file", &path, count, collapsed, cx),
            Some(SearchRow::Match { path, line, text, .. }) => {
                let runs = self.hit_text(&text);
                self.match_row(ix, "fs-match", (&path, line), runs, None, cx)
            }
            None => div().into_any_element(),
        }
    }

    fn todo_status(&self, cx: &mut Context<Self>) -> SharedString {
        let t0 = &self.explore.todo;
        match t0.phase {
            Phase::Idle | Phase::Busy => t(cx, "files.todo.scanning"),
            Phase::Failed(e) => t(cx, e.key()),
            Phase::Done => {
                let (n, files) = t0.summary();
                let mut text = if t0.items.is_empty() { t(cx, "files.todo.none").to_string() } else { t_args(cx, "files.todo.summary", &[("n", n.to_string()), ("files", files.to_string())]).to_string() };
                if t0.truncated {
                    text.push_str(" - ");
                    text.push_str(&t(cx, "files.search.cut"));
                }
                SharedString::from(text)
            }
        }
    }

    fn todo_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let busy = self.explore.todo.phase == Phase::Busy;
        let all_on = self.explore.todo.tag.is_none();
        let mut chips = div().debug_selector(|| "files-todo-chips".into()).flex().flex_nowrap().items_center().gap(Space::XS).child(
            kit::filter_chip("files-todo-all", None, t(cx, "files.todo.all"), Some(self.explore.todo.items.len()), all_on, cx).on_click(cx.listener(|this, _, _, cx| this.pick_todo_tag(None, cx))),
        );
        let shown_tag = self.explore.todo.tag.as_deref().and_then(|c| TODO_TAGS.into_iter().find(|t| *t == c)).unwrap_or(TODO_TAGS[0]);
        let shown_ix = TODO_TAGS.iter().position(|t| *t == shown_tag).unwrap_or(0);
        let on = self.explore.todo.tag.as_deref() == Some(shown_tag);
        chips = chips.child(
            kit::filter_chip(("files-todo-tag", shown_ix), None, shown_tag, Some(self.explore.todo.count_of(shown_tag)), on, cx)
                .on_click(cx.listener(move |this, _, _, cx| this.pick_todo_tag(Some(shown_tag), cx))),
        );
        let more = kit::icon_button("files-todo-more", Icon::More, cx).debug_selector(|| "files-todo-more".into()).tooltip(kit::tip(t(cx, "files.todo.more"))).on_click(cx.listener(|this, _, _, cx| {
            this.explore.todo_more = !this.explore.todo_more;
            cx.notify();
        }));
        let refresh = kit::icon_button("files-todo-refresh", if busy { Icon::Working } else { Icon::Refresh }, cx)
            .tooltip(kit::tip(t(cx, "files.todo.refresh")))
            .on_click(cx.listener(|this, _, _, cx| this.scan_todo(cx)));
        let menu = self.explore.todo_more.then(|| {
            let mut list = kit::popover(cx).debug_selector(|| "files-todo-menu".into()).on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.explore.todo_more = false;
                cx.notify();
            }));
            for (i, tag) in TODO_TAGS.into_iter().enumerate().filter(|(_, tag)| *tag != shown_tag) {
                let count = self.explore.todo.count_of(tag);
                list = list.child(
                    kit::menu_item(("files-todo-more-item", i), false, cx).child(kit::truncate(SharedString::from(format!("{tag} {count}")))).on_click(cx.listener(move |this, _, _, cx| {
                        this.explore.todo_more = false;
                        this.pick_todo_tag(Some(tag), cx);
                    })),
                );
            }
            gpui::deferred(div().absolute().top(Size::CONTROL + Space::MD).right(Space::MD).child(list)).with_priority(1)
        });
        let head = div()
            .relative()
            .flex_none()
            .px(Space::MD)
            .py(Space::XS)
            .flex()
            .items_center()
            .gap(Space::XS)
            .child(div().flex_1().min_w_0().overflow_hidden().child(chips))
            .child(more)
            .children(menu);
        let status = div().flex_none().flex().items_center().gap(Space::XS).pl(Space::MD).pr(Space::MD).child(kit::caption(self.todo_status(cx), cx).flex_1().min_w_0().py(Space::XS)).child(refresh);
        let list = list(self.explore.todo_list.clone(), cx.processor(|this, ix: usize, _, cx| this.todo_row_el(ix, cx)))
            .size_full();
        div().size_full().flex().flex_col().child(head).child(status).child(div().flex_1().min_h_0().child(list)).into_any_element()
    }

    fn todo_row_el(&self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        match self.explore.todo.rows.get(ix).cloned() {
            Some(SearchRow::File { path, count, collapsed, .. }) => self.file_row(ix, "ft-todo-file", &path, count, collapsed, cx),
            Some(SearchRow::Match { path, line, text, index }) => {
                let tag = self.explore.todo.shown.get(index).map(|m| m.tag.clone()).unwrap_or_default();
                let tone = if tag == "TODO" { Tone::Accent } else { Tone::Status(Status::Waiting) };
                let lead = kit::strong(SharedString::from(tag), tone, cx).w(Size::METER_W).flex_none().into_any_element();
                let runs = vec![HitRun { text: text.trim_start().to_owned(), hit: false }];
                self.match_row(ix, "ft-todo-match", (&path, line), runs, Some(lead), cx)
            }
            None => div().into_any_element(),
        }
    }
}
