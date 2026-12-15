pub mod support;

mod commit_graph;
mod diff;
mod diff_blocks;
mod entities;
mod recap;
mod session_sort;
mod split_diff;
mod timeline;
mod usage;

use serde_json::Value;
use support::{Env, Outcome};

pub fn call(module: &str, f: &str, args: &[Value], env: &Env) -> Outcome {
    match module {
        "commit_graph" => commit_graph::call(f, args, env),
        "diff" => diff::call(f, args, env),
        "diff_blocks" => diff_blocks::call(f, args, env),
        "entities" => entities::call(f, args, env),
        "recap" => recap::call(f, args, env),
        "session_sort" => session_sort::call(f, args, env),
        "split_diff" => split_diff::call(f, args, env),
        "timeline" => timeline::call(f, args, env),
        "usage" => usage::call(f, args, env),
        _ => None,
    }
}
