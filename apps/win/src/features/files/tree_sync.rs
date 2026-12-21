use super::browse::Listed;
use super::load::hub_of;
use super::tree::FileTree;
use super::view::{FilesView, TreePhase};
use crate::vm::file_list::list_view;
use crate::vm::files::FileEntry;
use gpui::{AppContext, Context};
use serde_json::Value;
use std::rc::Rc;

pub fn norm(p: &str) -> String {
    p.replace('\\', "/").trim_end_matches('/').to_lowercase()
}

pub fn parent_norm(p: &str) -> Option<String> {
    norm(p).rsplit_once('/').map(|(d, _)| d.to_owned()).filter(|d| !d.is_empty())
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub reload: Vec<String>,
    pub forget: Vec<String>,
}

pub fn plan(tree: &FileTree, paths: &[String]) -> Plan {
    let parents: Vec<String> = paths.iter().filter_map(|p| parent_norm(p)).collect();
    let mut out = Plan::default();
    for key in tree.children.keys() {
        if !paths.is_empty() && !parents.contains(&norm(key)) {
            continue;
        }
        if *key == tree.root || tree.expanded.contains(key) {
            out.reload.push(key.clone());
        } else {
            out.forget.push(key.clone());
        }
    }
    out.reload.sort();
    out.forget.sort();
    out
}

fn under(key: &str, gone: &str) -> bool {
    let (k, g) = (norm(key), norm(gone));
    k == g || k.starts_with(&format!("{g}/"))
}

pub fn apply(tree: &mut FileTree, dir: &str, list: Vec<FileEntry>) -> bool {
    if tree.children.get(dir) == Some(&list) {
        return false;
    }
    let gone: Vec<String> = tree.children.get(dir).into_iter().flatten().filter(|e| e.is_dir && !list.iter().any(|n| n.path == e.path)).map(|e| e.path.clone()).collect();
    for g in &gone {
        tree.children.retain(|k, _| !under(k, g));
        tree.expanded.retain(|k| !under(k, g));
        tree.loading.retain(|k| !under(k, g));
    }
    tree.children.insert(dir.to_owned(), list);
    true
}

pub fn paths_of(payload: &Value) -> Vec<String> {
    payload.get("paths").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default()
}

impl FilesView {
    pub(super) fn tree_changed(&mut self, payload: &Value, cx: &mut Context<Self>) {
        if self.phase != TreePhase::Ready && self.phase != TreePhase::Empty {
            return;
        }
        let Plan { reload, forget } = plan(&self.tree, &paths_of(payload));
        for k in &forget {
            self.tree.children.remove(k);
        }
        if reload.is_empty() {
            return;
        }
        self.dirty_dirs.extend(reload);
        if !self.tree_syncing {
            self.sync_dirs(cx);
        }
    }

    pub(super) fn resync(&mut self, dir: String, cx: &mut Context<Self>) {
        self.dirty_dirs.insert(dir);
        if !self.tree_syncing {
            self.sync_dirs(cx);
        }
    }

    fn sync_dirs(&mut self, cx: &mut Context<Self>) {
        let dirs: Vec<String> = std::mem::take(&mut self.dirty_dirs).into_iter().collect();
        if dirs.is_empty() {
            self.tree_syncing = false;
            return;
        }
        self.tree_syncing = true;
        let (src, root, hub) = (self.src.clone(), self.tree.root.clone(), hub_of(cx));
        let task = cx.background_spawn(async move {
            dirs.into_iter()
                .map(|d| {
                    let found = list_view(hub.as_ref(), &*src, &root, &d);
                    (d, found)
                })
                .collect::<Vec<(String, Listed)>>()
        });
        cx.spawn(async move |this, cx| {
            let lists = task.await;
            let _ = this.update(cx, |v, cx| v.synced(lists, cx));
        })
        .detach();
    }

    fn synced(&mut self, lists: Vec<(String, Listed)>, cx: &mut Context<Self>) {
        let mut changed = false;
        for (dir, found) in lists {
            let live = dir == self.tree.root || self.tree.expanded.contains(&dir);
            if let (Ok(list), true) = (found, live) {
                changed |= apply(&mut self.tree, &dir, list);
            }
        }
        self.tree_syncs += 1;
        self.load_marks(cx);
        if changed {
            self.rows = Rc::new(self.tree.rows());
            if self.phase == TreePhase::Empty && !self.rows.is_empty() {
                self.phase = TreePhase::Ready;
            }
            cx.notify();
        }
        self.tree_syncing = false;
        if !self.dirty_dirs.is_empty() {
            self.sync_dirs(cx);
        }
    }

    pub fn tree_syncs(&self) -> usize {
        self.tree_syncs
    }

    pub fn tree_scroll_top(&self) -> f32 {
        f32::from(self.tree_scroll.0.borrow().base_handle.offset().y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(path: &str, dir: bool) -> FileEntry {
        FileEntry { name: path.rsplit('/').next().unwrap_or(path).into(), path: path.into(), is_dir: dir, size: None }
    }

    fn tree() -> FileTree {
        let mut t = FileTree::new("/r");
        t.children.insert("/r".into(), vec![e("/r/a", true), e("/r/b", true), e("/r/x.txt", false)]);
        t.children.insert("/r/a".into(), vec![e("/r/a/c", true), e("/r/a/f.txt", false)]);
        t.children.insert("/r/a/c".into(), vec![e("/r/a/c/g.txt", false)]);
        t.children.insert("/r/b".into(), vec![e("/r/b/h.txt", false)]);
        t.expanded.extend(["/r/a".to_owned(), "/r/a/c".to_owned()]);
        t
    }

    #[test]
    fn only_the_folders_holding_a_changed_path_are_planned() {
        let t = tree();
        let p = |paths: &[&str]| plan(&t, &paths.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
        assert_eq!(p(&["/r/a/new.txt"]), Plan { reload: vec!["/r/a".into()], forget: vec![] });
        assert_eq!(p(&["\\r\\a\\c\\g.txt"]).reload, ["/r/a/c"]);
        assert_eq!(p(&["/R/A/C/g.txt", "/r/x2.txt"]).reload, ["/r", "/r/a/c"]);
        assert_eq!(p(&["/r/b/new.txt"]), Plan { reload: vec![], forget: vec!["/r/b".into()] });
        assert_eq!(p(&["/r/zzz/deep/f.txt"]), Plan::default());
        assert_eq!(p(&[]).reload, ["/r", "/r/a", "/r/a/c"]);
    }

    #[test]
    fn a_removed_folder_takes_its_cached_listing_and_open_state_with_it() {
        let mut t = tree();
        let kept = vec![e("/r/b", true), e("/r/x.txt", false)];
        assert!(apply(&mut t, "/r", kept.clone()));
        assert!(!t.children.contains_key("/r/a") && !t.children.contains_key("/r/a/c"));
        assert!(t.expanded.is_empty() && t.children.contains_key("/r/b"));
        assert!(!apply(&mut t, "/r", kept));
    }
}
