use super::model::{Confirm, Note};
use super::view::ChangesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::kit::{self, DiffItem, DiffRowItem, RowPaint};
use crate::ui::syntax::{Lang, START, tokenize};
use crate::vm::git::GitPatchAction;
use gpui::{AnyElement, ClickEvent, ClipboardItem, Context, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point, SharedString, Window, div, prelude::*};

enum CopyWhat {
    Line(String),
    Selection,
    Block(usize),
    All,
}

impl ChangesView {
    pub(super) fn item_row(&mut self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let diff = self.state.diff.clone();
        match diff.inline.items.get(ix) {
            None => div().into_any_element(),
            Some(DiffItem::Fold { hunk, line, count }) => {
                let key = kit::diff_fold_key(*hunk, *line);
                kit::fold_row(("chg-fold", ix), t_args(cx, "diff.fold", &[("count", count.to_string())]), cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.expand_fold(&key, cx)))
                    .into_any_element()
            }
            Some(DiffItem::Gap { hunk }) => {
                let label = diff.hunk_row.get(*hunk).and_then(|r| diff.rows.get(*r)).map(|r| r.text.clone()).unwrap_or_default();
                let mut content = div().flex().flex_1().min_w_0().items_center().child(kit::truncate(SharedString::from(label)).flex_1());
                if self.state.can_apply_hunks() {
                    content = content.child(self.hunk_buttons(ix, *hunk, cx));
                }
                kit::gap_row(("chg-gap", ix), content, cx).into_any_element()
            }
            Some(DiffItem::Row(r)) => self.code_item(ix, r, cx),
        }
    }

    fn code_item(&mut self, ix: usize, r: &DiffRowItem, cx: &mut Context<Self>) -> AnyElement {
        let lang = self.state.selected.as_deref().and_then(Lang::detect);
        let states = &self.state.diff.states;
        let spans = match (lang, r.src, r.kind) {
            (Some(l), Some(s), k) if k != kit::DiffKind::Note => tokenize(l, &r.text, states.get(s).copied().unwrap_or(START)).0,
            _ => Vec::new(),
        };
        let can_revert = self.state.can_revert_blocks();
        let action = can_revert.then(|| match (r.first_in_block, r.block) {
            (true, Some(b)) => Some(
                kit::revert_button(("chg-rv", b), t(cx, "diff.revert"), !self.state.busy, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.request_revert(b, cx)))
                    .into_any_element(),
            ),
            _ => None,
        });
        let paint = RowPaint {
            spans: &spans,
            wrap: self.wrap(cx),
            selected: r.src.is_some_and(|s| self.state.is_selected(s)),
            current: r.block.is_some() && r.block == self.state.current,
            action,
            text_sel: self.tsel.sel.and_then(|s| s.span(ix, r.text.len())),
        };
        let (src, block) = (r.src, r.block);
        kit::diff_row(("chg-row", ix), r, paint, cx)
            .cursor_text()
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, window, cx| this.text_down(ix, ev, window, cx)))
            .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, window, cx| this.text_move(ix, ev, window, cx)))
            .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| this.click_item(src, block, ev.modifiers().shift, window, cx)))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, ev: &MouseDownEvent, _, cx| this.open_ctx(ev.position, ix, cx)))
            .into_any_element()
    }

    fn click_item(&mut self, src: Option<usize>, block: Option<usize>, extend: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.tsel.take_handled() || self.tsel.has_text() {
            return;
        }
        if let Some(b) = block {
            self.state.focus_block(b);
        }
        match src {
            Some(s) => self.click_row(s, extend, window, cx),
            None => {
                window.focus(&self.focus, cx);
                cx.notify();
            }
        }
    }

    pub fn expand_fold(&mut self, key: &str, cx: &mut Context<Self>) {
        self.ctx = None;
        self.tsel.reset();
        self.state.expand(key);
        self.code.sync(self.state.diff.list_len());
        cx.notify();
    }

    pub fn request_revert(&mut self, block: usize, cx: &mut Context<Self>) {
        self.state.focus_block(block);
        if self.state.busy || !self.state.can_revert_blocks() {
            cx.notify();
            return;
        }
        let (Some(patch), Some(path)) = (self.state.diff.revert_patch(block), self.state.selected.clone()) else {
            self.state.note = Some(Note::Key("changes.err.failed"));
            cx.notify();
            return;
        };
        if !self.is_shown(&path, self.state.side) {
            cx.notify();
            return;
        }
        let preview = patch.lines().filter(|l| l.starts_with(['+', '-']) && !l.starts_with("+++") && !l.starts_with("---")).take(12).map(str::to_owned).collect();
        self.state.confirm = Some(Confirm::RevertBlock { path, block, side: self.state.side, patch, preview });
        cx.notify();
    }

    pub(super) fn apply_revert(&mut self, path: &str, block: usize, side: crate::vm::git::GitDiffSide, patch: String, cx: &mut Context<Self>) {
        let same = self.is_shown(path, side)
            && self.state.can_revert_blocks()
            && self.state.diff.revert_patch(block).as_deref() == Some(patch.as_str());
        if same {
            self.apply_patch(patch, GitPatchAction::Discard, cx);
        } else {
            self.state.note = Some(Note::Key("changes.err.moved"));
            cx.notify();
        }
    }

    fn open_ctx(&mut self, at: Point<Pixels>, ix: usize, cx: &mut Context<Self>) {
        self.ctx = Some((at, ix));
        cx.notify();
    }

    pub(super) fn close_ctx(&mut self) -> bool {
        self.ctx.take().is_some()
    }

    fn copy(&mut self, text: String, cx: &mut Context<Self>) {
        self.ctx = None;
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        cx.notify();
    }

    fn selection_text(&self) -> Option<String> {
        if let Some(text) = self.text_selection_string() {
            return Some(text);
        }
        let (a, b) = self.state.sel_range()?;
        let picked: Vec<&str> = self.state.diff.inline.rows().filter(|r| r.kind != kit::DiffKind::Note && r.src.is_some_and(|s| (a..=b).contains(&s))).map(|r| r.text.as_str()).collect();
        (!picked.is_empty()).then(|| picked.join("\n"))
    }

    fn ctx_item(id: &'static str, key: &str, what: CopyWhat, cx: &mut Context<Self>) -> AnyElement {
        kit::menu_item(id, false, cx)
            .child(kit::body(t(cx, key), cx))
            .on_click(cx.listener(move |this, _, _, cx| {
                let text = this.copy_source(&what);
                this.copy(text, cx)
            }))
            .into_any_element()
    }

    fn copy_source(&self, what: &CopyWhat) -> String {
        match what {
            CopyWhat::Line(text) => text.clone(),
            CopyWhat::Selection => self.selection_text().unwrap_or_default(),
            CopyWhat::Block(b) => self.state.diff.inline.copy_block(*b),
            CopyWhat::All => self.state.diff.inline.copy_all(),
        }
    }

    pub(super) fn ctx_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (at, ix) = self.ctx?;
        let diff = self.state.diff.clone();
        let Some(DiffItem::Row(r)) = diff.inline.items.get(ix) else { return None };
        let out = cx.listener(|this: &mut Self, _: &gpui::MouseDownEvent, _, cx| {
            this.ctx = None;
            cx.notify();
        });
        let mut items = div().flex().flex_col().on_mouse_down_out(out).child(Self::ctx_item("chg-cp-line", "diff.copy.line", CopyWhat::Line(r.text.clone()), cx));
        if self.has_text_selection() || self.state.sel_range().is_some() {
            items = items.child(Self::ctx_item("chg-cp-sel", "diff.copy.selection", CopyWhat::Selection, cx));
        }
        if let Some(b) = r.block {
            items = items.child(Self::ctx_item("chg-cp-block", "diff.copy.block", CopyWhat::Block(b), cx));
        }
        items = items.child(Self::ctx_item("chg-cp-all", "diff.copy.all", CopyWhat::All, cx));
        Some(kit::context_menu(at, items, cx))
    }
}
