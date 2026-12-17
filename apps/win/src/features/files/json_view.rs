use super::view::FilesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::{Theme, theme};
use crate::ui::tokens::Space;
use core_vm::json_tree::Segment;
use gpui::{AnyElement, ClipboardItem, Context, Hsla, IntoElement, KeyDownEvent, ScrollStrategy, SharedString, div, prelude::*, uniform_list};
use std::ops::Range;

fn kind_color(kind: &str, th: &Theme) -> Hsla {
    match kind {
        "string" => th.syntax.string,
        "number" => th.syntax.number,
        "boolean" | "null" => th.syntax.keyword,
        _ => th.ink_faint,
    }
}

fn key_label(key: &Option<Segment>) -> String {
    match key {
        Some(Segment::Idx(i)) => i.to_string(),
        Some(Segment::Key(k)) => k.clone(),
        None => String::new(),
    }
}

impl FilesView {
    fn json_rows_el(&self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(j) = &self.doc.json else { return Vec::new() };
        let th = theme(cx).clone();
        range
            .filter_map(|ix| j.rows().get(ix).map(|r| (ix, r.clone())))
            .map(|(ix, r)| {
                let more = r.kind == "more";
                let mut fold = kit::fold_slot(("fj-fold", ix));
                if r.size > 0 && !more {
                    fold = fold.child(kit::icon(if r.expanded { Icon::ChevronDown } else { Icon::ChevronRight }, Tone::Tertiary, cx));
                }
                let mut row = kit::list_row(("fj-row", ix), j.selected == ix, cx).pl(kit::indent(u8::try_from(r.depth).unwrap_or(u8::MAX))).child(fold);
                if more {
                    let label = t_args(cx, "files.tree.more", &[("n", r.size.to_string())]);
                    row = row.child(kit::mono(label, Tone::Primary, cx).flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_color(th.accent));
                } else {
                    let key = key_label(&r.key);
                    if !key.is_empty() {
                        row = row.child(kit::mono(SharedString::from(key), Tone::Primary, cx).flex_none().text_color(th.syntax.key)).child(kit::mono(":", Tone::Tertiary, cx).flex_none());
                    }
                    row = row.child(kit::mono(SharedString::from(r.preview.clone()), Tone::Primary, cx).flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_color(kind_color(&r.kind, &th)));
                }
                if j.copy_path(ix).is_some() {
                    row = row.child(
                        kit::icon_button(("fj-copy", ix), Icon::Copy, cx)
                            .tooltip(kit::tip(t(cx, "files.tree.copyPath")))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.copy_json_path(ix, cx);
                            })),
                    );
                }
                row.on_click(cx.listener(move |this, _, window, cx| {
                    window.focus(&this.json_focus, cx);
                    this.json_activate(ix, cx);
                }))
                .into_any_element()
            })
            .collect()
    }

    pub(super) fn json_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(j) = &self.doc.json else { return div().into_any_element() };
        let (n, no_match, truncated) = (j.rows().len(), j.no_match(), j.truncated());
        let list = uniform_list("files-json-rows", n, cx.processor(|this, r: Range<usize>, _, cx| this.json_rows_el(r, cx))).track_scroll(&self.json_scroll).size_full();
        let mut col = div()
            .id("files-json")
            .key_context("FilesJson")
            .track_focus(&self.json_focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| this.on_json_key(ev, cx)))
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col();
        if no_match {
            col = col.child(kit::notice(t(cx, "files.tree.noMatch"), cx).m(Space::MD));
        }
        if truncated {
            col = col.child(kit::notice(t(cx, "files.tree.truncated"), cx).m(Space::MD));
        }
        let notes = self.doc.notes.clone();
        if notes.repeated > 0 {
            col = col.child(kit::notice(t_args(cx, "files.tree.repeated", &[("key", notes.first), ("n", notes.repeated.to_string())]), cx).m(Space::MD));
        }
        if notes.rounded {
            col = col.child(kit::notice(t(cx, "files.tree.rounded"), cx).m(Space::MD));
        }
        col.child(div().flex_1().min_h_0().child(list)).into_any_element()
    }

    pub(super) fn json_activate(&mut self, ix: usize, cx: &mut Context<Self>) {
        if let Some(j) = self.doc.json.as_mut() {
            j.activate(ix);
        }
        cx.notify();
    }

    pub(super) fn copy_json_path(&mut self, ix: usize, cx: &mut Context<Self>) {
        if let Some(p) = self.doc.json.as_ref().and_then(|j| j.copy_path(ix)) {
            cx.write_to_clipboard(ClipboardItem::new_string(p));
        }
    }

    pub(super) fn json_expand_all(&mut self, cx: &mut Context<Self>) {
        if let Some(j) = self.doc.json.as_mut() {
            j.expand_all();
        }
        cx.notify();
    }

    pub(super) fn json_collapse_all(&mut self, cx: &mut Context<Self>) {
        if let Some(j) = self.doc.json.as_mut() {
            j.collapse_all();
        }
        cx.notify();
    }

    pub fn on_json_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let Some(j) = self.doc.json.as_mut() else { return };
        let (sel, len) = (j.selected, j.rows().len());
        let m = &ev.keystroke.modifiers;
        let handled = match ev.keystroke.key.as_str() {
            "down" => j.select_by(1) || len > 0,
            "up" => j.select_by(-1) || len > 0,
            "home" => j.select_by(isize::MIN / 2) || len > 0,
            "end" => j.select_by(isize::MAX / 2) || len > 0,
            "right" => {
                let closed = j.rows().get(sel).is_some_and(|r| r.size > 0 && r.kind != "more" && !r.expanded);
                if closed { j.set_open(sel, true) } else { j.select_by(1) || len > 0 }
            }
            "left" => {
                let open = j.rows().get(sel).is_some_and(|r| r.expanded);
                if open {
                    j.set_open(sel, false)
                } else if let Some(p) = j.parent_of(sel) {
                    j.selected = p;
                    true
                } else {
                    len > 0
                }
            }
            "enter" | "space" => j.activate(sel) || len > 0,
            "c" if m.control || m.platform => {
                self.copy_json_path(sel, cx);
                true
            }
            _ => false,
        };
        if !handled {
            return;
        }
        if let Some(j) = &self.doc.json {
            self.json_scroll.scroll_to_item(j.selected, ScrollStrategy::Nearest);
        }
        cx.stop_propagation();
        cx.notify();
    }
}
