pub mod bless;
pub mod lock;
pub mod runner;
pub mod support;

mod accounts;
mod agent_tools;
mod agent_tools_more;
mod attention;
mod commit_graph;
mod diff;
mod diff_blocks;
mod entities;
mod git_more;
mod git_refs;
mod git_view;
mod header_status;
mod inbox;
mod inbox_answer;
mod monitor_rows;
mod p10_misc;
mod p11_lib;
mod p_search;
mod p73;
mod p8;
mod p21;
mod p220;
mod p53;
mod p54;
mod p5c;
mod p6;
mod p8_chat;
mod p40;
mod p4_monitor;
mod p4_rail_ui;
mod rail;
mod rail_live;
mod recap;
mod run_a;
mod run_b;
mod run_c;
mod run_d;
mod remote;
mod rows;
mod session_groups;
mod session_sort;
mod settings;
mod shortcuts;
mod split_diff;
mod status;
mod text;
mod timeline;
mod usage;
mod usage_view;
mod workspace;
mod ws_model;
mod ws_store;

use serde_json::Value;
use support::{Env, Outcome};

pub fn call(module: &str, f: &str, args: &[Value], env: &Env) -> Outcome {
    match module {
        "attention" => attention::call(f, args, env),
        "commit_graph" => commit_graph::call(f, args, env),
        "diff" | "diff_real" => diff::call(f, args, env),
        "diff_blocks" => diff_blocks::call(f, args, env),
        "entities" => entities::call(f, args, env),
        "header_status" => header_status::call(f, args, env),
        "inbox" => inbox::call(f, args, env),
        "inbox_answer" => inbox_answer::call(f, args, env),
        "monitor_rows" => monitor_rows::call(f, args, env),
        "rail" => rail::call(f, args, env),
        "rail_order" => rail::order(f, args, env),
        "rail_repo" => rail::repo(f, args, env),
        "rail_live" => rail_live::live(f, args, env),
        "rail_peek" => rail_live::peek(f, args, env),
        "rail_mode" => rail_live::mode(f, args, env),
        "recap" => recap::call(f, args, env),
        "session_groups" => session_groups::call(f, args, env),
        "session_sort" => session_sort::call(f, args, env),
        "split_diff" => split_diff::call(f, args, env),
        "status" => status::call(f, args, env),
        "timeline" => timeline::call(f, args, env),
        "secret_mask" => text::secret_mask(f, args, env),
        "fold" => text::fold_call(f, args, env),
        "usage" => usage::call(f, args, env),
        "usage_view" => usage_view::call(f, args, env),
        "ws_layout" => workspace::layout(f, args, env),
        "ws_presets" => workspace::presets(f, args, env),
        "ws_snap" => workspace::snap(f, args, env),
        "ws_split_hint" => workspace::snap(f, args, env),
        "ws_undo" => workspace::undo(f, args, env),
        "ws_stage" => workspace::stage(f, args, env),
        "ws_model" => ws_model::scenario(f, args, env),
        "ws_store" => ws_store::call(f, args, env),
        "git_changes" | "git_tree" | "diff_imports" | "blame" | "image_compare" | "stash" | "row_window" | "text_diff" => git_view::call(module, f, args, env),
        "git_refs" | "log_query" | "ref_prefs" | "branch_name" | "log_state" => git_refs::call(module, f, args, env),
        "merge_conflicts" | "pr_view" | "pr_prefs" => git_more::call(module, f, args, env),
        _ => settings::call(module, f, args, env)
            .or_else(|| shortcuts::call(module, f, args, env))
            .or_else(|| remote::call(module, f, args, env))
            .or_else(|| accounts::call(module, f, args, env))
            .or_else(|| agent_tools::call(module, f, args, env))
            .or_else(|| run_a::call(module, f, args, env))
            .or_else(|| run_b::call(module, f, args, env))
            .or_else(|| run_c::call(module, f, args, env))
            .or_else(|| run_d::call(module, f, args, env))
            .or_else(|| p10_misc::call(module, f, args, env))
            .or_else(|| p40::call(module, f, args, env))
            .or_else(|| p4_monitor::call(module, f, args, env))
            .or_else(|| p4_rail_ui::call(module, f, args))
            .or_else(|| p11_lib::call(module, f, args, env))
            .or_else(|| p_search::call(module, f, args))
            .or_else(|| p8::call(module, f, args))
            .or_else(|| p8_chat::call(module, f, args))
            .or_else(|| p220::call(module, f, args))
            .or_else(|| p53::call(module, f, args))
            .or_else(|| p54::call(module, f, args))
            .or_else(|| p5c::call(module, f, args, env))
            .or_else(|| p73::call(module, f, args))
            .or_else(|| p21::call(module, f, args))
            .or_else(|| p6::call(module, f, args)),
    }
}
