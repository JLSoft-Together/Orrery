pub mod blocks;
pub mod fold;
pub mod inline;
pub mod model;
pub mod opts;
pub mod parse;
pub mod split;
pub mod text_diff;
pub mod word;

pub use blocks::{block_at, block_patch, change_blocks, split_modified, view_blocks, Block, BlockType};
pub use fold::{fold_rows, FoldSegment, SegKind, MIN_FOLD};
pub use model::{DiffFile, DiffHunk, DiffLine, LineType};
pub use opts::{read_diff_opts, write_diff_opts, DiffHighlight, DiffLayout, DiffOpts, DiffWhitespace, CONTEXTS, DIFF_OPTS_KEY};
pub use parse::{first_changed_line, hunk_patch, parse_unified_diff};
pub use split::{connector_path, map_row, mid_row, scroll_top_for, split_model, visible_fragments, Fragment, Side, SplitModel, SplitOpts, SplitRow};
pub use word::{word_diff, WordDiff, WordMark, WordMode, WORD_DIFF_LIMIT};
pub use text_diff::{line_ops, text_diff, EditOp, TextDiff, TEXT_DIFF_CONTEXT};
pub use inline::{fold_key, inline_base, inline_items, inline_model, word_marks, InlineBase, InlineItem, InlineKind, InlineModel, Marks};
