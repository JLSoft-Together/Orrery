use super::doc::{Ask, Doc, Gate, ViewMode};
use super::md_rows::MdDoc;
use super::parsed::Parsed;
use super::prepare::{Prepared, prepare, prepare_if_new};
use super::tree::FindCursor;
use super::view::{FilesView, Viewer};
use super::watch::{FolderWatch, folder_of, touches};
use crate::ui::syntax::CodeSyntax;
use crate::vm::channels::{ChannelEvent, ChannelHub, Channels, request};
use crate::vm::doc_links::{LinkAction, link_action};
use crate::vm::file_view::{FileKind, not_ready};
use gpui::{App, AppContext, Context, RenderImage};
use serde_json::{Value, json};
use std::rc::Rc;
use std::sync::Arc;

pub fn gate_of(reply: &crate::vm::channels::Reply) -> Gate {
    match reply {
        Err(e) if not_ready(e) => Gate::NotReady,
        _ => Gate::Ready,
    }
}

pub(super) fn hub_of(cx: &App) -> Option<Arc<dyn Channels>> {
    cx.try_global::<ChannelHub>().map(|h| h.0.clone())
}

pub(super) fn settle(watch: &Arc<FolderWatch>, dir: Option<String>, cx: &App) {
    if !watch.want(dir) {
        return;
    }
    if let Some(hub) = hub_of(cx) {
        let watch = watch.clone();
        cx.background_spawn(async move { watch.settle(&hub) }).detach();
    }
}

impl FilesView {
    pub(super) fn start_load(&mut self, path: &str, cx: &mut Context<Self>) {
        if self.leave_for_open(path, cx) {
            return;
        }
        self.edit_block = None;
        self.outline.items = None;
        self.http_new_file();
        self.open = Some(path.to_owned());
        self.hist_file_changed();
        self.draft_forget();
        self.browsers_file_changed(path, cx);
        self.viewer = Viewer::Loading;
        self.lines = Arc::new(Vec::new());
        self.items = Arc::new(Vec::new());
        self.fsel.reset();
        self.find = FindCursor::default();
        self.token += 1;
        self.stale = false;
        self.stamp = None;
        self.drop_picture(cx);
        let mine = self.token;
        self.syntax = CodeSyntax::new("", "");
        self.mini_base.clear();
        self.mini = Rc::new(Vec::new());
        self.doc.begin(path);
        settle(&self.watch, folder_of(path), cx);
        let (src, p, hub) = (self.src.clone(), path.to_owned(), hub_of(cx));
        let task = cx.background_spawn(async move { prepare(hub, src, &p) });
        cx.spawn(async move |this, cx| {
            let ready = task.await;
            let _ = this.update(cx, |v, cx| v.land(mine, ready, cx));
        })
        .detach();
        cx.notify();
    }

    fn land(&mut self, mine: u64, p: Prepared, cx: &mut Context<Self>) {
        if self.token != mine {
            return;
        }
        let with_line = self.target.is_some();
        self.show(p, cx, |doc, kind, md, data| doc.install(kind, md, data, with_line));
        self.code.sync(self.lines.len());
        self.code.scroll_to(0);
        let (q, scroll) = (self.query.clone(), self.target.is_none());
        self.run_find(&q, scroll, cx);
        self.scroll_to_target();
        self.hist_landed(cx);
        self.draft_look(cx);
        if self.stale {
            self.refresh(cx);
        }
        cx.notify();
    }

    fn show(&mut self, p: Prepared, cx: &mut Context<Self>, put: impl FnOnce(&mut Doc, FileKind, Option<MdDoc>, Option<Result<Parsed, String>>)) {
        let Prepared { stamp, viewer, kind, lines, items, syntax, widest, mini, md, data, picture } = p;
        self.stamp = Some(stamp);
        self.viewer = viewer;
        self.lines = Arc::new(lines);
        self.items = Arc::new(items);
        self.syntax = syntax;
        self.widest = widest;
        self.mini_base = mini;
        self.mini = Rc::new(self.mini_base.clone());
        self.drop_picture(cx);
        self.picture = picture;
        put(&mut self.doc, kind, md, data);
        self.refresh_outline(cx);
        self.http_after_show(cx);
        self.refresh_problems(cx);
        if self.viewer == Viewer::Failed(crate::vm::files::FileError::Denied) {
            self.probe_gate(cx);
        }
    }

    pub(super) fn on_event(&mut self, ev: &ChannelEvent, cx: &mut Context<Self>) {
        if ev.name != "ccm:preview-changed" {
            return;
        }
        if self.open.as_deref().is_some_and(|p| touches(&ev.payload, p)) {
            self.refresh(cx);
            self.edit_disk_changed(cx);
            self.hist_disk_changed(cx);
        }
        self.tree_changed(&ev.payload, cx);
    }

    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        self.stale = true;
        let (Some(path), Some(known), false) = (self.open.clone(), self.stamp, self.refreshing) else { return };
        self.stale = false;
        self.refreshing = true;
        let (mine, src, hub) = (self.token, self.src.clone(), hub_of(cx));
        let task = cx.background_spawn(async move { prepare_if_new(hub, src, &path, Some(known)) });
        cx.spawn(async move |this, cx| {
            let fresh = task.await;
            let _ = this.update(cx, |v, cx| {
                v.refreshing = false;
                if let Some(p) = fresh.filter(|_| v.token == mine) {
                    v.reload(p, cx);
                }
                if v.stale {
                    v.refresh(cx);
                }
            });
        })
        .detach();
    }

    fn reload(&mut self, p: Prepared, cx: &mut Context<Self>) {
        self.show(p, cx, |doc, kind, md, data| doc.replace(kind, md, data));
        self.code.resync(self.lines.len());
        self.fsel.reset();
        self.reloads += 1;
        let q = self.query.clone();
        if self.doc.tree_on() {
            self.filter_tree(&q, cx);
        }
        self.run_find(&q, false, cx);
        self.hist_reloaded(cx);
        cx.notify();
    }

    fn drop_picture(&mut self, cx: &mut App) {
        if let Some(old) = self.picture.take() {
            cx.drop_image(old, None);
        }
    }

    pub(super) fn close(&mut self, cx: &mut App) {
        self.drop_picture(cx);
        settle(&self.watch, None, cx);
        settle(&self.tree_watch, None, cx);
    }

    pub fn picture(&self) -> Option<&Arc<RenderImage>> {
        self.picture.as_ref()
    }

    pub fn picture_frames(&self) -> Option<usize> {
        self.picture.as_ref().map(|p| p.frame_count())
    }

    pub fn reloads(&self) -> usize {
        self.reloads
    }

    pub fn md_rows_drawn(&self) -> usize {
        self.md_drawn
    }

    pub fn md_scroll(&self) -> &gpui::ListState {
        &self.doc.md_list
    }

    fn probe_gate(&mut self, cx: &mut Context<Self>) {
        let (mine, root) = (self.token, self.tree.root.clone());
        request(cx, "ccm:project-root", vec![json!(root)], move |v: &mut FilesView, reply, cx| {
            if v.token != mine {
                return;
            }
            v.doc.gate = gate_of(&reply);
            cx.notify();
        });
    }

    pub fn retry(&mut self, cx: &mut Context<Self>) {
        if let Some(p) = self.open.clone() {
            self.start_load(&p, cx);
        }
    }

    pub fn gate(&self) -> Gate {
        self.doc.gate
    }

    pub fn set_doc_mode(&mut self, mode: ViewMode, cx: &mut Context<Self>) {
        self.doc.set_mode(mode);
        self.fsel.reset();
        if self.doc.tree_on() {
            let q = self.query.clone();
            self.filter_tree(&q, cx);
        }
        cx.notify();
    }

    pub(super) fn filter_tree(&mut self, q: &str, cx: &mut Context<Self>) {
        if let Some(j) = self.doc.json.as_mut() {
            j.set_filter(q);
        }
        cx.notify();
    }

    pub fn open_link(&mut self, href: &str, cx: &mut Context<Self>) {
        let Some(file) = self.open.clone() else { return };
        match link_action(&self.tree.root, &file, href) {
            LinkAction::External(url) => cx.open_url(&url),
            LinkAction::Open(path) => self.reveal(&path, None, cx),
            LinkAction::Ignore => {}
        }
    }

    pub fn open_external(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.open.clone() else { return };
        self.doc.external = None;
        let mine = self.token;
        request(cx, "ccm:open-path", vec![json!(path)], move |v: &mut FilesView, reply, cx| {
            if v.token != mine {
                return;
            }
            v.doc.external = match reply {
                Ok(Value::String(s)) if s == "ok" => None,
                Ok(Value::String(s)) if s == "denied" => Some("files.external.denied"),
                _ => Some("files.external.failed"),
            };
            cx.notify();
        });
    }

    pub fn ask_access(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.open.clone() else { return };
        if self.doc.ask == Ask::Asking {
            return;
        }
        self.doc.ask = Ask::Asking;
        cx.notify();
        let mine = self.token;
        request(cx, "ccm:request-access", vec![json!(path)], move |v: &mut FilesView, reply, cx| {
            if v.token != mine {
                return;
            }
            if matches!(reply, Ok(Value::Bool(true))) {
                if let Some(p) = v.open.clone() {
                    v.start_load(&p, cx);
                }
            } else {
                v.doc.ask = Ask::Refused;
                cx.notify();
            }
        });
    }
}

impl FilesView {
    pub fn doc_mode(&self) -> ViewMode {
        self.doc.mode
    }

    pub fn tree_on(&self) -> bool {
        self.doc.tree_on()
    }

    pub fn md_on(&self) -> bool {
        self.doc.md_on()
    }

    pub fn md_block_count(&self) -> usize {
        self.doc.md.as_ref().map_or(0, |d| d.blocks.len())
    }

    pub fn tree_paths(&self) -> Vec<String> {
        self.doc.json.as_ref().map(|j| j.rows().iter().map(|r| r.path.clone()).collect()).unwrap_or_default()
    }

    pub fn tree_toggle(&mut self, path: &str, cx: &mut Context<Self>) {
        let ix = self.doc.json.as_ref().and_then(|j| j.rows().iter().position(|r| r.path == path));
        if let Some(ix) = ix {
            self.json_activate(ix, cx);
        }
    }

    pub fn tree_error(&self) -> Option<&str> {
        self.doc.parse_error.as_deref().filter(|_| self.doc.show_error)
    }

    pub fn ask_state(&self) -> Ask {
        self.doc.ask
    }

    pub fn external_note(&self) -> Option<&'static str> {
        self.doc.external
    }
}

impl FilesView {
    pub fn focus_tree(&self, window: &mut gpui::Window, cx: &mut Context<Self>) {
        window.focus(&self.json_focus, cx);
    }

    pub fn tree_selected(&self) -> Option<String> {
        let j = self.doc.json.as_ref()?;
        j.rows().get(j.selected).map(|r| r.path.clone())
    }
}

#[cfg(test)]
#[path = "load_tests.rs"]
mod tests;
