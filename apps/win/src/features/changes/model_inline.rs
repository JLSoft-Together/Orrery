use super::model::{DiffBuild, is_code};
use crate::ui::kit::{DiffItem, DiffModel, InlineOpts, diff_build_cached, diff_inline_base, trim_cr, widest_line};
use crate::vm::diff::{DiffRow, DiffRowKind};

pub const REVERT_CONTEXT: usize = 3;

pub fn inline_opts() -> InlineOpts {
    InlineOpts { hunk_bars: true, ..InlineOpts::default() }
}

fn attach_sources(rows: &[DiffRow], hunk_row: &[usize], model: &mut DiffModel) {
    for it in &mut model.items {
        let DiffItem::Row(r) = it else { continue };
        let Some(ix) = hunk_row.get(r.hunk).map(|h| h + 1 + r.line) else { continue };
        r.src = rows.get(ix).filter(|row| is_code(row.kind) || row.kind == DiffRowKind::Note).filter(|row| trim_cr(&row.text) == r.text).map(|_| ix);
    }
}

impl DiffBuild {
    pub fn parse_inline(&mut self) {
        let file = core_vm::diff::parse_unified_diff(&self.text).into_iter().next().unwrap_or_default();
        self.base = std::sync::Arc::new(diff_inline_base(&file, &inline_opts()));
        self.file = std::sync::Arc::new(file);
        self.set_expanded(&[]);
    }

    pub fn set_expanded(&mut self, expanded: &[String]) {
        let mut inline = diff_build_cached(&self.file, &self.base, &inline_opts(), expanded);
        attach_sources(&self.rows, &self.hunk_row, &mut inline);
        self.widest = if inline.items.is_empty() { widest_line(&self.rows.iter().map(|r| r.text.as_str()).collect::<Vec<_>>()) } else { inline.widest };
        self.inline = inline;
    }

    pub fn list_len(&self) -> usize {
        if self.inline.items.is_empty() { self.rows.len() } else { self.inline.items.len() }
    }

    pub fn revert_patch(&self, block: usize) -> Option<String> {
        let b = self.base.blocks.get(block)?;
        Some(core_vm::diff::block_patch(&self.file, b, REVERT_CONTEXT))
    }
}
