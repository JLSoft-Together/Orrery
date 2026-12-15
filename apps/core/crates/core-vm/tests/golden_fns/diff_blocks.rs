use std::collections::BTreeSet;

use core_vm::diff::{block_at, block_patch, change_blocks, fold_rows, split_modified, view_blocks, word_diff, Block, DiffFile, DiffHighlight, WordMode};
use serde_json::Value;

use super::support::{arg, out, Env, Outcome};

pub fn call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    match f {
        "changeBlocks" => match arg::<DiffFile>(args, 0) {
            Ok(file) => out(change_blocks(&file)),
            Err(e) => Some(Err(e)),
        },
        "splitModified" => match (arg::<DiffFile>(args, 0), arg::<Vec<Block>>(args, 1)) {
            (Ok(file), Ok(blocks)) => out(split_modified(&file, &blocks)),
            (Err(e), _) | (_, Err(e)) => Some(Err(e)),
        },
        "viewBlocks" => match (arg::<DiffFile>(args, 0), arg::<DiffHighlight>(args, 1)) {
            (Ok(file), Ok(h)) => out(view_blocks(&file, h)),
            (Err(e), _) | (_, Err(e)) => Some(Err(e)),
        },
        "blockAt" => match (arg::<Vec<Block>>(args, 0), arg::<i64>(args, 1)) {
            (Ok(blocks), Ok(line)) => out(block_at(&blocks, line)),
            (Err(e), _) | (_, Err(e)) => Some(Err(e)),
        },
        "blockPatch" => match (arg::<DiffFile>(args, 0), arg::<Block>(args, 1), arg::<Option<usize>>(args, 2)) {
            (Ok(file), Ok(block), Ok(ctx)) => out(block_patch(&file, &block, ctx.unwrap_or(3))),
            (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => Some(Err(e)),
        },
        "wordDiff" => match (arg::<Vec<String>>(args, 0), arg::<Vec<String>>(args, 1), arg::<Option<WordMode>>(args, 2)) {
            (Ok(old), Ok(new), Ok(mode)) => out(word_diff(&old, &new, mode.unwrap_or_default())),
            (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => Some(Err(e)),
        },
        "foldRows" => match (arg::<Vec<bool>>(args, 0), arg::<usize>(args, 1), arg::<Option<Vec<usize>>>(args, 2)) {
            (Ok(changed), Ok(ctx), Ok(open)) => out(fold_rows(&changed, ctx, &open.unwrap_or_default().into_iter().collect::<BTreeSet<_>>())),
            (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => Some(Err(e)),
        },
        _ => None,
    }
}
