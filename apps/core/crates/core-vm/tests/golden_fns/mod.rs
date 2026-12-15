pub mod support;

mod attention;
mod commit_graph;
mod diff;
mod diff_blocks;
mod entities;
mod header_status;
mod inbox;
mod inbox_answer;
mod monitor_rows;
mod recap;
mod rows;
mod session_groups;
mod session_sort;
mod split_diff;
mod status;
mod timeline;
mod usage;
mod usage_view;

use serde_json::Value;
use support::{Env, Outcome};

pub fn call(module: &str, f: &str, args: &[Value], env: &Env) -> Outcome {
    match module {
        "attention" => attention::call(f, args, env),
        "commit_graph" => commit_graph::call(f, args, env),
        "diff" => diff::call(f, args, env),
        "diff_blocks" => diff_blocks::call(f, args, env),
        "entities" => entities::call(f, args, env),
        "header_status" => header_status::call(f, args, env),
        "inbox" => inbox::call(f, args, env),
        "inbox_answer" => inbox_answer::call(f, args, env),
        "monitor_rows" => monitor_rows::call(f, args, env),
        "recap" => recap::call(f, args, env),
        "session_groups" => session_groups::call(f, args, env),
        "session_sort" => session_sort::call(f, args, env),
        "split_diff" => split_diff::call(f, args, env),
        "status" => status::call(f, args, env),
        "timeline" => timeline::call(f, args, env),
        "usage" => usage::call(f, args, env),
        "usage_view" => usage_view::call(f, args, env),
        _ => None,
    }
}
