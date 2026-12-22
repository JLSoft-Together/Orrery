use super::model::is_code;
use crate::ui::kit::{DiffItem, DiffModel, InlineOpts, SplitItems, diff_build_cached, diff_inline_base, side_marks, split_items, trim_cr, widest_line};
use crate::ui::syntax::{Lang, LineState, line_states};
use crate::vm::diff::{DiffRow, DiffRowKind, parse_diff};
use crate::vm::git::GitError;
use crate::vm::git_flow::{TOO_LARGE, is_lossy};
use crate::vm::git_patch::DiffPatch;
use crate::vm::git_process::MAX_OUTPUT;
use core_vm::diff::{DiffLayout, DiffOpts, DiffWhitespace, Side, SplitOpts, SplitRow, read_diff_opts};

pub const REVERT_CONTEXT: usize = 3;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiffBuild {
    pub rows: Vec<DiffRow>,
    pub hunk_of_row: Vec<Option<usize>>,
    pub patch: DiffPatch,
    pub states: Vec<LineState>,
    pub widest: usize,
    pub text: std::sync::Arc<str>,
    pub hunk_row: Vec<usize>,
    pub inline: DiffModel,
    pub file: std::sync::Arc<core_vm::diff::DiffFile>,
    pub base: std::sync::Arc<core_vm::diff::InlineBase>,
    pub opts: Option<core_vm::diff::DiffOpts>,
    pub split: std::sync::Arc<core_vm::diff::SplitModel>,
    pub split_marks: std::sync::Arc<(crate::ui::kit::SideMarks, crate::ui::kit::SideMarks)>,
    pub split_items: std::sync::Arc<SplitItems>,
    pub split_src: std::sync::Arc<SplitSources>,
    pub hidden_imports: usize,
    pub failed: Option<&'static str>,
    pub lossy: bool,
}

pub fn build_diff(text: &str, path: &str) -> DiffBuild {
    build_diff_opts(text, path, &core_vm::diff::read_diff_opts(None, None))
}

pub fn build_diff_opts(text: &str, path: &str, opts: &core_vm::diff::DiffOpts) -> DiffBuild {
    let rows = parse_diff(text);
    let mut hunk = None;
    let hunk_of_row = rows
        .iter()
        .map(|r| {
            if r.kind == DiffRowKind::Hunk {
                hunk = Some(hunk.map_or(0, |h| h + 1));
                return hunk;
            }
            None
        })
        .collect();
    let hunk_row = rows.iter().enumerate().filter(|(_, r)| r.kind == DiffRowKind::Hunk).map(|(i, _)| i).collect::<Vec<_>>();
    let states = Lang::detect(path).map(|l| line_states(l, rows.iter().map(|r| r.text.as_str()))).unwrap_or_default();
    let mut build = DiffBuild {
        rows,
        hunk_of_row,
        patch: DiffPatch::parse(text),
        states,
        widest: 0,
        text: std::sync::Arc::from(text),
        hunk_row,
        inline: DiffModel::default(),
        file: Default::default(),
        base: Default::default(),
        opts: Some(*opts),
        split: Default::default(),
        split_marks: Default::default(),
        split_items: Default::default(),
        split_src: Default::default(),
        hidden_imports: 0,
        failed: None,
        lossy: is_lossy(text),
    };
    build.parse_inline();
    build
}

pub fn build_fetched(res: Result<String, GitError>, path: &str, opts: &DiffOpts) -> DiffBuild {
    let failed = match res {
        Ok(text) if text.len() < MAX_OUTPUT => return build_diff_opts(&text, path, opts),
        Ok(_) => TOO_LARGE,
        Err(e) => super::model::error_key(&e),
    };
    DiffBuild { failed: Some(failed), ..build_diff_opts("", path, opts) }
}

pub fn inline_opts(o: &DiffOpts) -> InlineOpts {
    InlineOpts { hunk_bars: true, highlight: o.highlight, collapse: o.collapse, context: o.context as usize }
}

fn attach_sources(rows: &[DiffRow], hunk_row: &[usize], model: &mut DiffModel) {
    for it in &mut model.items {
        let DiffItem::Row(r) = it else { continue };
        let Some(ix) = hunk_row.get(r.hunk).map(|h| h + 1 + r.line) else { continue };
        r.src = rows.get(ix).filter(|row| is_code(row.kind) || row.kind == DiffRowKind::Note).filter(|row| trim_cr(&row.text) == r.text).map(|_| ix);
    }
}

pub type SplitSources = (Vec<Option<usize>>, Vec<Option<usize>>);

pub fn side_number(row: &DiffRow, side: Side) -> Option<u32> {
    match side {
        Side::Left => row.old_line,
        Side::Right => row.new_line,
    }
}

pub fn split_sources(rows: &[DiffRow], side: Side, split: &[SplitRow]) -> Vec<Option<usize>> {
    let by_line: std::collections::HashMap<u32, usize> =
        rows.iter().enumerate().filter(|(_, r)| is_code(r.kind)).filter_map(|(i, r)| side_number(r, side).map(|n| (n, i))).collect();
    split
        .iter()
        .map(|row| {
            let SplitRow::Line { line, .. } = row else { return None };
            let number = match side {
                Side::Left => line.old,
                Side::Right => line.new,
            };
            let at = *by_line.get(&u32::try_from(number?).ok()?)?;
            (trim_cr(&rows[at].text) == trim_cr(&line.text)).then_some(at)
        })
        .collect()
}

impl DiffBuild {
    pub fn opts(&self) -> DiffOpts {
        self.opts.unwrap_or_else(|| read_diff_opts(None, None))
    }

    pub fn parse_inline(&mut self) {
        let parsed = core_vm::diff::parse_unified_diff(&self.text).into_iter().next().unwrap_or_default();
        let opts = self.opts();
        let (file, hidden) = if opts.whitespace == DiffWhitespace::Imports { core_vm::git_view::hide_import_changes(&parsed) } else { (parsed, 0) };
        self.hidden_imports = hidden;
        self.base = std::sync::Arc::new(diff_inline_base(&file, &inline_opts(&opts)));
        self.file = std::sync::Arc::new(file);
        self.set_expanded(&[]);
        self.build_split(&[]);
    }

    pub fn set_expanded(&mut self, expanded: &[String]) {
        let mut inline = diff_build_cached(&self.file, &self.base, &inline_opts(&self.opts()), expanded);
        if self.hidden_imports == 0 {
            attach_sources(&self.rows, &self.hunk_row, &mut inline);
        }
        self.widest = if inline.items.is_empty() { widest_line(&self.rows.iter().map(|r| r.text.as_str()).collect::<Vec<_>>()) } else { inline.widest };
        self.inline = inline;
    }

    pub fn build_split(&mut self, expanded: &[String]) {
        let o = self.opts();
        if o.layout != DiffLayout::Split {
            self.split = Default::default();
            self.split_marks = Default::default();
            self.split_items = Default::default();
            self.split_src = Default::default();
            return;
        }
        let so = SplitOpts { collapse: o.collapse, context: o.context as usize, expanded: expanded.to_vec(), align: o.align };
        let split = core_vm::diff::split_model(&self.file, &self.base.blocks, &so);
        self.split_marks = std::sync::Arc::new(side_marks(&self.file, &self.base, &split));
        self.split_items = std::sync::Arc::new(split_items(&split));
        self.split_src = std::sync::Arc::new(if self.hidden_imports == 0 {
            (split_sources(&self.rows, Side::Left, &split.left), split_sources(&self.rows, Side::Right, &split.right))
        } else {
            (vec![None; split.left.len()], vec![None; split.right.len()])
        });
        self.split = std::sync::Arc::new(split);
    }

    pub fn list_len(&self) -> usize {
        if self.inline.items.is_empty() { self.rows.len() } else { self.inline.items.len() }
    }

    pub fn revert_patch(&self, block: usize) -> Option<String> {
        let b = self.base.blocks.get(block)?;
        Some(core_vm::diff::block_patch(&self.file, b, REVERT_CONTEXT))
    }
}
