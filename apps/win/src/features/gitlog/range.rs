use super::compact::short_hash;
use super::detail::{CommitInfo, file_paths, kind_of};
use super::filediff::FileDiff;
use super::view::LogView;
use crate::ui::i18n::{t, t_args};
use crate::vm::git_range::{RangeFile, RangeInfo};
use core_vm::git_view::ChangeEntry;
use gpui::{AppContext, Context};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangeKind {
    Outgoing,
    Incoming,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RangeSel {
    pub kind: RangeKind,
    pub tip: String,
    pub base: Option<String>,
    pub loading: bool,
    pub failed: bool,
}

fn kind_name(letter: char) -> &'static str {
    match letter {
        'A' => "added",
        'D' => "deleted",
        'R' => "renamed",
        'C' => "copied",
        _ => "modified",
    }
}

fn entry_of(f: &RangeFile) -> ChangeEntry {
    let mut e = ChangeEntry::new(&f.path, ".", ".", kind_of(kind_name(f.kind)));
    e.orig_path = f.orig.clone();
    e.added = f.added.map(|n| n as i64);
    e.removed = f.removed.map(|n| n as i64);
    e
}

pub fn files_of(info: &RangeInfo) -> Vec<ChangeEntry> {
    info.files.iter().map(entry_of).collect()
}

impl LogView {
    pub fn range(&self) -> Option<&RangeSel> {
        self.range.as_ref()
    }

    pub(super) fn drop_stale_range(&mut self) {
        let alive = match self.range.as_ref().map(|r| r.kind) {
            Some(RangeKind::Outgoing) => self.boundary.is_some(),
            Some(RangeKind::Incoming) => self.incoming,
            None => true,
        };
        if !alive {
            self.clear_range();
        }
    }

    pub(super) fn refresh_range(&mut self, cx: &mut Context<Self>) {
        let Some(kind) = self.range.as_ref().map(|r| r.kind) else { return };
        let want = self.tracking_info().map(|t| match kind {
            RangeKind::Outgoing => t.head.clone(),
            RangeKind::Incoming => t.upstream_hash.clone(),
        });
        if want.is_some() && want.as_deref() != self.range.as_ref().map(|r| r.tip.as_str()) {
            self.select_range(kind, cx);
        }
    }

    pub(super) fn clear_range(&mut self) {
        if self.range.take().is_none() {
            return;
        }
        self.range_token += 1;
        self.diff_token += 1;
        self.info = None;
        self.info_hash = None;
        self.diff = FileDiff::default();
        self.tree.clear();
    }

    pub fn select_range(&mut self, kind: RangeKind, cx: &mut Context<Self>) {
        let available = match kind {
            RangeKind::Outgoing => self.boundary.is_some(),
            RangeKind::Incoming => self.incoming,
        };
        let (Some(root), Some(t)) = (self.state.root.clone(), self.tracking_info().cloned()) else { return };
        if !available || self.compact.is_some() {
            return;
        }
        let (tip, count) = match kind {
            RangeKind::Outgoing => (t.head.clone(), t.ahead),
            RangeKind::Incoming => (t.upstream_hash.clone(), t.behind),
        };
        self.menu = None;
        self.range_token += 1;
        self.diff_token += 1;
        self.contains_token += 1;
        let mine = self.range_token;
        self.range = Some(RangeSel { kind, tip: tip.clone(), base: None, loading: true, failed: false });
        self.info = None;
        self.contains = None;
        self.diff = FileDiff::default();
        self.tree.clear();
        let (src, head, up) = (self.deps.src.clone(), t.head.clone(), t.upstream_hash.clone());
        let task = cx.background_spawn(async move { src.range(&root, &head, &up, &tip) });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            let _ = this.update(cx, |v, cx| v.range_loaded(mine, kind, count, res, cx));
        })
        .detach();
        cx.notify();
    }

    fn range_loaded(&mut self, mine: u64, kind: RangeKind, count: usize, res: Result<RangeInfo, String>, cx: &mut Context<Self>) {
        if self.range_token != mine {
            return;
        }
        let Some(sel) = self.range.as_mut() else { return };
        sel.loading = false;
        match res {
            Ok(info) => {
                sel.base = Some(info.base.clone());
                let (title, key) = match kind {
                    RangeKind::Outgoing => ("log.row.outgoing", "log.range.outgoing"),
                    RangeKind::Incoming => ("log.row.incoming", "log.range.incoming"),
                };
                let summary = t_args(cx, key, &[("count", count.to_string()), ("base", short_hash(&info.base))]);
                let tip = sel.tip.clone();
                self.info = Some(CommitInfo { hash: tip, message: format!("{}\n\n{}", t(cx, title), summary), files: files_of(&info), truncated: info.truncated, ..CommitInfo::default() });
                self.rebuild_tree();
                if let Some(first) = file_paths(&self.tree).into_iter().next() {
                    self.open_file(&first, cx);
                }
            }
            Err(_) => sel.failed = true,
        }
        cx.notify();
    }

    pub(super) fn open_range_file(&mut self, path: &str, cx: &mut Context<Self>) {
        let (Some(sel), Some(info), Some(root)) = (self.range.clone(), self.info.as_ref(), self.state.root.clone()) else { return };
        let Some(base) = sel.base else { return };
        let orig = info.files.iter().find(|f| f.path == path).and_then(|f| f.orig_path.clone());
        self.diff = FileDiff::loading(path);
        self.diff_token += 1;
        let mine = self.diff_token;
        let (src, p, tip) = (self.deps.src.clone(), path.to_owned(), sel.tip);
        let task = cx.background_spawn(async move {
            match src.range_diff(&root, &base, &tip, &p, orig.as_deref()) {
                Ok(d) => FileDiff::build(&p, d),
                Err(e) => FileDiff::failed(&p, e),
            }
        });
        cx.spawn(async move |this, cx| {
            let built = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.diff_token == mine {
                    v.code.sync(built.rows.len());
                    v.diff = built;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }
}
