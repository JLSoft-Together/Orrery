use super::detail::{file_paths, step_hunk, step_path};
use super::model::{LogKey, valid_day, clamp_side_px, clamp_split, key_of, move_target, page_size};
use super::view::{LogView, Menu};
use crate::ui::kit::delayed;
use crate::vm::prefs_store;
use gpui::{ClipboardItem, Context, KeyDownEvent, ScrollStrategy, Window};
use serde_json::{Value, json};
use std::time::Duration;

const COPIED_MS: u64 = 1500;

impl LogView {
    pub(super) fn selected_index(&self) -> Option<usize> {
        let hash = self.state.selected.as_deref()?;
        self.state.commits.iter().position(|c| c.hash == hash)
    }

    pub fn select_index(&mut self, ix: usize, cx: &mut Context<Self>) {
        let Some(hash) = self.state.commits.get(ix).map(|c| c.hash.clone()) else { return };
        self.menu = None;
        self.clear_range();
        let cmds = self.state.select(Some(hash));
        self.after_state(cx);
        self.dispatch(cmds, cx);
        self.table.scroll_to_item(self.display_index(ix), ScrollStrategy::Nearest);
    }

    fn flash_copied(&mut self, cx: &mut Context<Self>) {
        self.copied = true;
        cx.notify();
        delayed(cx, Duration::from_millis(COPIED_MS), |v: &mut LogView, cx| {
            v.copied = false;
            cx.notify();
        });
    }

    pub fn copy_hash(&mut self, ix: Option<usize>, cx: &mut Context<Self>) {
        let at = ix.or_else(|| self.selected_index());
        let Some(hash) = at.and_then(|i| self.state.commits.get(i)).map(|c| c.hash.clone()) else { return };
        cx.write_to_clipboard(ClipboardItem::new_string(hash));
        self.menu = None;
        self.flash_copied(cx);
    }

    pub fn copy_message(&mut self, ix: usize, cx: &mut Context<Self>) {
        let Some(c) = self.state.commits.get(ix) else { return };
        let full = self.info.as_ref().filter(|i| i.hash == c.hash).map(|i| i.message.clone());
        cx.write_to_clipboard(ClipboardItem::new_string(full.unwrap_or_else(|| c.subject.clone())));
        self.menu = None;
        self.flash_copied(cx);
    }

    pub fn show_diff(&mut self, ix: usize, cx: &mut Context<Self>) {
        self.menu = None;
        self.select_index(ix, cx);
    }

    pub fn toggle_menu(&mut self, menu: Menu, cx: &mut Context<Self>) {
        self.menu = if self.menu.as_ref() == Some(&menu) { None } else { Some(menu) };
        cx.notify();
    }

    pub fn toggle_regex(&mut self, cx: &mut Context<Self>) {
        let on = !self.state.filters.regex;
        self.patch(json!({ "regex": on }), cx);
    }

    pub fn toggle_case(&mut self, cx: &mut Context<Self>) {
        let on = !self.state.filters.match_case;
        self.patch(json!({ "matchCase": on }), cx);
    }

    pub fn set_branch(&mut self, branch: Option<String>, cx: &mut Context<Self>) {
        self.menu = None;
        self.patch(json!({ "branch": branch }), cx);
    }

    pub fn set_user(&mut self, user: Option<String>, cx: &mut Context<Self>) {
        self.menu = None;
        self.patch(json!({ "author": user }), cx);
    }

    pub fn set_day(&mut self, key: &str, q: &str, cx: &mut Context<Self>) {
        let ok = valid_day(q);
        let input = if key == "from" { self.from_input.clone() } else { self.to_input.clone() };
        input.update(cx, |i, cx| i.set_invalid(!ok, cx));
        if ok {
            let mut one = serde_json::Map::new();
            one.insert(key.to_owned(), Value::String(q.trim().to_owned()));
            self.patch_new(Value::Object(one), cx);
        }
    }

    pub fn set_date(&mut self, preset: &str, cx: &mut Context<Self>) {
        self.patch(json!({ "date": preset }), cx);
    }

    pub fn clear_filters(&mut self, cx: &mut Context<Self>) {
        self.text_input.update(cx, |i, cx| i.set_text("", cx));
        self.path_input.update(cx, |i, cx| i.set_text("", cx));
        self.from_input.update(cx, |i, cx| i.set_text("", cx));
        self.to_input.update(cx, |i, cx| i.set_text("", cx));
        let all: Value = json!({ "text": "", "regex": false, "matchCase": false, "branch": null, "notRef": null, "author": null, "date": "any", "from": "", "to": "", "paths": [] });
        self.menu = None;
        self.patch(all, cx);
    }

    pub fn toggle_dir(&mut self, path: &str, cx: &mut Context<Self>) {
        if !self.collapsed.remove(path) {
            self.collapsed.insert(path.to_owned());
        }
        self.rebuild_tree();
        cx.notify();
    }

    pub fn step_file(&mut self, delta: i32, cx: &mut Context<Self>) {
        let paths = file_paths(&self.tree);
        if let Some(next) = step_path(&paths, self.diff.path.as_deref(), delta) {
            self.open_file(&next, cx);
        }
    }

    fn step_hunk_row(&mut self, delta: i32, cx: &mut Context<Self>) {
        let wrap = prefs_store::try_get(cx).is_some_and(|p| p.code_wrap);
        let cur = self.code.visible(wrap).start;
        if let Some(row) = step_hunk(&self.diff.hunks, cur, delta) {
            self.code.scroll_to(row);
            cx.notify();
        }
    }

    pub fn set_side_width(&mut self, w: Option<f32>, cx: &mut Context<Self>) {
        let w = w.map(clamp_side_px);
        prefs_store::update(cx, |p| p.log_side.width = w);
        cx.notify();
    }

    pub fn set_split(&mut self, frac: f32, cx: &mut Context<Self>) {
        let f = clamp_split(frac);
        prefs_store::update(cx, |p| p.log_split = Some(f));
        cx.notify();
    }

    pub fn reset_split(&mut self, cx: &mut Context<Self>) {
        prefs_store::update(cx, |p| p.log_split = None);
        cx.notify();
    }

    pub(super) fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let m = ev.keystroke.modifiers;
        let Some(key) = key_of(&ev.keystroke.key, m.control, m.alt, m.shift) else { return };
        let handled = match key {
            LogKey::Up | LogKey::Down | LogKey::PageUp | LogKey::PageDown | LogKey::Home | LogKey::End | LogKey::CommitPrev | LogKey::CommitNext => {
                let page = page_size(self.table_h.get());
                if let Some(ix) = move_target(key, self.selected_index(), self.state.commits.len(), page) {
                    self.select_index(ix, cx);
                }
                true
            }
            LogKey::Open => {
                if self.info.is_some() {
                    if self.diff.path.is_none() {
                        self.step_file(1, cx);
                    }
                    self.diff_full = true;
                    window.focus(&self.focus, cx);
                    cx.notify();
                }
                true
            }
            LogKey::CopyHash => {
                self.copy_hash(None, cx);
                true
            }
            LogKey::HunkNext | LogKey::HunkPrev => {
                self.step_hunk_row(if key == LogKey::HunkNext { 1 } else { -1 }, cx);
                true
            }
            LogKey::FileNext | LogKey::FilePrev => {
                self.step_file(if key == LogKey::FileNext { 1 } else { -1 }, cx);
                true
            }
            LogKey::Escape => {
                let had = self.menu.take().is_some() || std::mem::take(&mut self.diff_full);
                if had {
                    cx.notify();
                }
                had
            }
        };
        if handled {
            cx.stop_propagation();
        }
    }
}
