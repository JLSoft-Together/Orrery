use super::doc::Ask;
use super::load::{hub_of, settle};
use super::view::{FilesView, TreePhase};
use crate::vm::channels::request;
use crate::vm::doc_links::in_root_spelling;
use crate::vm::file_list::list_view;
use crate::vm::file_view::ReadError;
use crate::vm::files::{FileEntry, FileError};
use gpui::{AppContext, Context, ScrollStrategy};
use serde_json::{Value, json};
use std::rc::Rc;

pub(super) type Listed = Result<Vec<FileEntry>, ReadError>;
pub(super) type ThenOpen = Option<(String, Option<u32>, u64)>;

fn phase_of(e: ReadError) -> TreePhase {
    match e {
        ReadError::File(e) => TreePhase::Failed(e),
        ReadError::NotReady => TreePhase::NotReady,
    }
}

impl FilesView {
    pub fn load_root(&mut self, cx: &mut Context<Self>) {
        self.tree_token += 1;
        self.phase = TreePhase::Loading;
        let mine = self.tree_token;
        let (src, root, hub) = (self.src.clone(), self.tree.root.clone(), hub_of(cx));
        let task = cx.background_spawn(async move { list_view(hub.as_ref(), &*src, &root, &root) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.tree_token != mine {
                    return;
                }
                v.phase = match result {
                    Ok(list) => {
                        let empty = list.is_empty();
                        v.tree.children.insert(v.tree.root.clone(), list);
                        if empty { TreePhase::Empty } else { TreePhase::Ready }
                    }
                    Err(e) => phase_of(e),
                };
                v.rows = Rc::new(v.tree.rows());
                if matches!(v.phase, TreePhase::Ready | TreePhase::Empty) {
                    let root = v.tree.root.clone();
                    settle(&v.tree_watch, Some(root), cx);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn toggle(&mut self, path: &str, cx: &mut Context<Self>) {
        if self.tree.expanded.remove(path) {
            self.rows = Rc::new(self.tree.rows());
            cx.notify();
            return;
        }
        self.expand(vec![path.to_owned()], None, cx);
    }

    fn expand(&mut self, dirs: Vec<String>, then_open: ThenOpen, cx: &mut Context<Self>) {
        let missing: Vec<String> = dirs.iter().filter(|d| !self.tree.children.contains_key(*d)).cloned().collect();
        for d in &dirs {
            self.tree.expanded.insert(d.clone());
        }
        self.tree.loading.extend(missing.iter().cloned());
        self.rows = Rc::new(self.tree.rows());
        self.tree_note = None;
        cx.notify();
        let (src, root, hub) = (self.src.clone(), self.tree.root.clone(), hub_of(cx));
        let task = cx.background_spawn(async move {
            let list = |d: String| {
                let found = list_view(hub.as_ref(), &*src, &root, &d);
                (d, found)
            };
            missing.into_iter().map(list).collect::<Vec<(String, Listed)>>()
        });
        cx.spawn(async move |this, cx| {
            let lists = task.await;
            let _ = this.update(cx, |v, cx| v.expanded(lists, then_open, cx));
        })
        .detach();
    }

    fn expanded(&mut self, lists: Vec<(String, Listed)>, then_open: ThenOpen, cx: &mut Context<Self>) {
        for (dir, found) in lists {
            self.tree.loading.remove(&dir);
            match found {
                Ok(list) => {
                    self.tree.children.insert(dir, list);
                }
                Err(e) => {
                    self.tree.expanded.remove(&dir);
                    self.tree_note.get_or_insert((dir, e));
                }
            }
        }
        self.rows = Rc::new(self.tree.rows());
        if let Some((p, line, asked)) = then_open
            && asked == self.reveal_token
        {
            self.open_file(&p, line, cx);
            if let Some(ix) = self.rows.iter().position(|r| r.entry.path == p) {
                self.tree_scroll.scroll_to_item(ix, ScrollStrategy::Center);
            }
        }
        cx.notify();
    }

    pub fn reveal(&mut self, path: &str, line: Option<u32>, cx: &mut Context<Self>) {
        let path = in_root_spelling(&self.tree.root, path);
        let dirs = self.tree.ancestors(&path);
        self.reveal_token += 1;
        let asked = self.reveal_token;
        self.expand(dirs, Some((path, line, asked)), cx);
    }

    pub fn retry_tree(&mut self, cx: &mut Context<Self>) {
        match self.tree_note.take() {
            Some((dir, _)) if self.phase == TreePhase::Ready => self.expand(vec![dir], None, cx),
            _ => self.load_root(cx),
        }
    }

    pub fn allow_root(&mut self, cx: &mut Context<Self>) {
        if self.tree_ask == Ask::Asking {
            return;
        }
        self.tree_ask = Ask::Asking;
        cx.notify();
        let root = self.tree.root.clone();
        request(cx, "ccm:request-access", vec![json!(root)], |v: &mut FilesView, reply, cx| {
            if matches!(reply, Ok(Value::Bool(true))) {
                v.tree_ask = Ask::Idle;
                v.load_root(cx);
            } else {
                v.tree_ask = Ask::Refused;
                cx.notify();
            }
        });
    }

    pub fn tree_phase(&self) -> &TreePhase {
        &self.phase
    }

    pub fn tree_note(&self) -> Option<ReadError> {
        self.tree_note.as_ref().map(|(_, e)| *e)
    }

    pub fn root_is_denied(&self) -> bool {
        self.phase == TreePhase::Failed(FileError::Denied)
    }
}
