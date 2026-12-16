use std::collections::BTreeSet;

use core_vm::devices::inspect::SearchQuery;
use core_vm::editor::edit_block::{disk_change_action, edit_block, ViewInfo};
use core_vm::editor::problems::{problem_files, problems_for, step_problem, Problem, ProblemRun};
use core_vm::explorer::reveal::{next_reveal_step, RevealState};
use core_vm::explorer::tree::{flatten_tree as flatten_files, create_target_directory, file_glyph, is_within_entry, moved_path, open_directories, parent_directory, relative_to, renamed_pane_patches, resolve_focus_index, root_name, sort_entries, toggle_expanded, trashed_pane_keys, visible_entries, DirEntry, Listings, RenamablePane, TreeRow};
use core_vm::explorer::tree_width::{row_content_width, tree_content_width};
use core_vm::http_file::{build_request, env_names, env_vars, is_http_file, is_secret_name, parse_env_file, parse_http_file, pretty_json, request_at, resolve, status_tone, Drawn, HttpEnvs, HttpFile, HttpFileRequest, Vars};
use core_vm::json_tree::{flatten_tree, path_of, paths_to_depth, preview_of, tree_format, FlattenOptions, Segment};
use core_vm::markdown_sync::{preview_scroll_for, SourceAnchor};
use core_vm::search_view::{file_count, file_tick, hit_runs, replace_plan, replace_runs, search_rows};
use core_vm::todo_view::{only_tag, tag_counts, tag_of, todo_matches, Match, TodoMatch};
use serde_json::{json, Value};

use super::agent_tools::calls_of;
use super::support::{arg, opt_arg, val, Outcome};

fn f(args: &[Value], i: usize) -> Result<f64, String> {
    args.get(i).and_then(Value::as_f64).ok_or_else(|| format!("arg {i}: number"))
}

fn flag(args: &[Value], i: usize) -> bool {
    args.get(i).and_then(Value::as_bool).unwrap_or(false)
}

fn sorted_strings(set: BTreeSet<String>) -> Vec<String> {
    let mut v: Vec<String> = set.into_iter().collect();
    v.sort_by(|a, b| core_vm::collate::locale_compare(&format!("{a:?}"), &format!("{b:?}")));
    v
}

fn editor(f_: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f_ {
        "editBlock" => (|| {
            let view = opt_arg::<ViewInfo>(args, 0)?;
            val(edit_block(view.as_ref(), f(args, 1)?, flag(args, 2)))
        })(),
        "diskChangeAction" => (|| {
            let next = opt_arg::<ViewInfo>(args, 0)?;
            let known = args.get(1).and_then(Value::as_f64);
            val(disk_change_action(next.as_ref(), known, flag(args, 2)))
        })(),
        "problemsFor" => (|| val(problems_for(&arg::<Vec<ProblemRun>>(args, 0)?, &arg::<String>(args, 1)?, false)))(),
        "problemFiles" => arg::<Vec<ProblemRun>>(args, 0).and_then(|r| val(problem_files(&r, false))),
        "stepProblem" => (|| val(step_problem(&arg::<Vec<Problem>>(args, 0)?, f(args, 1)?, f(args, 2)? as i32)))(),
        "previewScrollFor" => (|| val(preview_scroll_for(&arg::<Vec<SourceAnchor>>(args, 0)?, f(args, 1)?, f(args, 2)?, f(args, 3)?, f(args, 4)?)))(),
        _ => return None,
    })
}

fn search(f_: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f_ {
        "searchRows" => (|| val(search_rows(&arg::<Vec<Match>>(args, 0)?, &arg::<BTreeSet<String>>(args, 1)?)))(),
        "fileCount" => arg::<Vec<Match>>(args, 0).and_then(|m| val(file_count(&m))),
        "fileTick" => (|| val(file_tick(f(args, 0)? as usize, f(args, 1)? as usize, &arg::<BTreeSet<usize>>(args, 2)?)))(),
        "replacePlan" => (|| val(replace_plan(&arg::<Vec<Match>>(args, 0)?, &arg::<BTreeSet<usize>>(args, 1)?)))(),
        "hitRunsQ" => (|| val(hit_runs(&arg::<String>(args, 0)?, &arg::<SearchQuery>(args, 1)?)))(),
        "replaceRunsQ" => (|| val(replace_runs(&arg::<String>(args, 0)?, &arg::<SearchQuery>(args, 1)?, &arg::<String>(args, 2)?)))(),
        "tagOf" => arg::<Match>(args, 0).and_then(|m| val(tag_of(&m))),
        "todoMatches" => arg::<Vec<Match>>(args, 0).and_then(|m| val(todo_matches(&m))),
        "tagCounts" => arg::<Vec<TodoMatch>>(args, 0).and_then(|m| val(tag_counts(&m))),
        "onlyTag" => (|| val(only_tag(&arg::<Vec<TodoMatch>>(args, 0)?, opt_arg::<String>(args, 1)?.as_deref())))(),
        _ => return None,
    })
}

fn tree(f_: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f_ {
        "pathOf" => arg::<Vec<Segment>>(args, 0).and_then(|s| val(path_of(&s))),
        "previewOf" => Ok(json!(preview_of(args.first().unwrap_or(&Value::Null)))),
        "treeFormat" => arg::<String>(args, 0).and_then(|p| val(tree_format(&p))),
        "pathsToDepth" => (|| {
            let max = opt_arg::<usize>(args, 2)?;
            val(sorted_strings(paths_to_depth(args.first().unwrap_or(&Value::Null), f(args, 1)? as usize, max)))
        })(),
        "flattenTree" => (|| {
            let o = args.get(1).cloned().unwrap_or(Value::Null);
            let opts = FlattenOptions {
                expanded: o.get("expanded").map(|v| serde_json::from_value::<BTreeSet<String>>(v.clone())).transpose().map_err(|e| e.to_string())?.unwrap_or_default(),
                filter: o.get("filter").and_then(Value::as_str).map(String::from),
                shown: o.get("shown").map(|v| serde_json::from_value(v.clone())).transpose().map_err(|e| e.to_string())?.unwrap_or_default(),
                limit: o.get("limit").and_then(Value::as_u64).map(|n| n as usize),
            };
            val(flatten_tree(args.first().unwrap_or(&Value::Null), &opts))
        })(),
        _ => return None,
    })
}

fn envs(args: &[Value], i: usize) -> Result<Option<HttpEnvs>, String> {
    opt_arg::<HttpEnvs>(args, i)
}

fn http(f_: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f_ {
        "parseHttpFile" => arg::<String>(args, 0).and_then(|t| val(parse_http_file(&t))),
        "envVars" => (|| {
            let (p, q) = (envs(args, 0)?, envs(args, 1)?);
            val(env_vars(p.as_ref(), q.as_ref(), opt_arg::<String>(args, 2)?.as_deref()))
        })(),
        "parseEnvFile" => arg::<String>(args, 0).and_then(|t| val(parse_env_file(&t))),
        "envNames" => (|| {
            let all = (0..args.len()).map(|i| envs(args, i)).collect::<Result<Vec<_>, _>>()?;
            let refs: Vec<Option<&HttpEnvs>> = all.iter().map(Option::as_ref).collect();
            val(env_names(&refs))
        })(),
        "isSecretName" => arg::<String>(args, 0).and_then(|n| val(is_secret_name(&n))),
        "isHttpFile" => arg::<String>(args, 0).and_then(|n| val(is_http_file(&n))),
        "statusTone" => f(args, 0).and_then(|n| val(status_tone(n))),
        "prettyJson" => (|| val(pretty_json(&arg::<String>(args, 0)?, opt_arg::<String>(args, 1)?.as_deref())))(),
        "requestAt" => (|| {
            let file = HttpFile { requests: arg::<Vec<HttpFileRequest>>(&[args.first().and_then(|v| v.get("requests")).cloned().unwrap_or(Value::Null)], 0)?, vars: Vars::new() };
            val(request_at(&file, f(args, 1)? as usize))
        })(),
        "resolve" => (|| {
            let none = |_: &str| None;
            let mut drawn = Drawn::new(&none);
            val(resolve(&arg::<String>(args, 0)?, &arg::<Vars>(args, 1)?, opt_arg::<usize>(args, 2)?.unwrap_or(0), &mut drawn))
        })(),
        "buildRequest" => (|| {
            let none = |_: &str| None;
            val(build_request(&arg::<HttpFileRequest>(args, 0)?, &arg::<Vars>(args, 1)?, &arg::<Vars>(args, 2)?, &none))
        })(),
        _ => return None,
    })
}

fn s(args: &[Value], i: usize) -> Result<String, String> {
    arg::<String>(args, i)
}

fn explorer(f_: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f_ {
        "sortEntries" => arg::<Vec<DirEntry>>(args, 0).and_then(|e| val(sort_entries(&e))),
        "visibleEntries" => (|| val(visible_entries(&arg::<Vec<DirEntry>>(args, 0)?, flag(args, 1))))(),
        "rootName" => s(args, 0).and_then(|r| val(root_name(&r))),
        "flattenTree" => (|| val(flatten_files(&s(args, 0)?, &arg::<Listings>(args, 1)?, &arg::<BTreeSet<String>>(args, 2)?, flag(args, 3), flag(args, 4))))(),
        "toggleExpanded" => (|| val(sorted_strings(toggle_expanded(&arg::<BTreeSet<String>>(args, 0)?, &s(args, 1)?))))(),
        "openDirectories" => (|| val(open_directories(&arg::<Vec<TreeRow>>(args, 0)?, &s(args, 1)?)))(),
        "resolveFocusIndex" => (|| val(resolve_focus_index(&arg::<Vec<TreeRow>>(args, 0)?, opt_arg::<String>(args, 1)?.as_deref(), f(args, 2)?)))(),
        "createTargetDirectory" => (|| val(create_target_directory(&arg::<Vec<TreeRow>>(args, 0)?, opt_arg::<String>(args, 1)?.as_deref(), &s(args, 2)?)))(),
        "parentDirectory" => s(args, 0).and_then(|p| val(parent_directory(&p))),
        "relativeTo" => (|| val(relative_to(&s(args, 0)?, &s(args, 1)?)))(),
        "fileGlyph" => s(args, 0).and_then(|p| val(file_glyph(&p))),
        "movedPath" => (|| val(moved_path(&s(args, 0)?, &s(args, 1)?, &s(args, 2)?, false)))(),
        "isWithinEntry" => (|| val(is_within_entry(&s(args, 0)?, &s(args, 1)?, false)))(),
        "renamedPanePatches" => (|| val(renamed_pane_patches(&arg::<Vec<RenamablePane>>(args, 0)?, &s(args, 1)?, &s(args, 2)?, false)))(),
        "trashedPaneKeys" => (|| val(trashed_pane_keys(&arg::<Vec<RenamablePane>>(args, 0)?, &s(args, 1)?, false)))(),
        "nextRevealStep" => arg::<RevealState>(args, 0).and_then(|st| val(next_reveal_step(&st))),
        "rowContentWidth" | "treeContentWidth" => (|| {
            let o = args.get(1).cloned().unwrap_or(Value::Null);
            let indent = o.get("indent").and_then(Value::as_f64).unwrap_or(0.0);
            let measure_t = o.get("measure").map(calls_of).unwrap_or_default();
            let measure = |t: &str, b: bool| measure_t.iter().find(|(i, _)| i.as_slice() == [json!(t), json!(b)]).and_then(|(_, out)| out.as_f64()).unwrap_or(0.0);
            let extra_t = o.get("extra").filter(|v| v.get("$fn").is_some()).map(calls_of);
            let extra_f = |r: &TreeRow| {
                let key = serde_json::to_value(r).unwrap_or(Value::Null);
                extra_t.as_ref().and_then(|t| t.iter().find(|(i, _)| i.first().is_some_and(|x| same_row(x, &key)))).and_then(|(_, out)| out.as_f64()).unwrap_or(0.0)
            };
            let extra: Option<&dyn Fn(&TreeRow) -> f64> = if extra_t.is_some() { Some(&extra_f) } else { None };
            if f_ == "rowContentWidth" {
                val(row_content_width(&arg::<TreeRow>(args, 0)?, indent, &measure, extra))
            } else {
                val(tree_content_width(&arg::<Vec<TreeRow>>(args, 0)?, indent, &measure, extra))
            }
        })(),
        _ => return None,
    })
}

fn same_row(recorded: &Value, row: &Value) -> bool {
    ["path", "name", "depth"].iter().all(|k| recorded.get(*k) == row.get(*k))
}

pub fn call(module: &str, f: &str, args: &[Value]) -> Outcome {
    match module {
        "file_editor" | "file_problems" | "markdown_sync" => editor(f, args),
        "search_view" | "search_runs" | "todo_view" => search(f, args),
        "json_tree" | "json_flat" => tree(f, args),
        "http_file" | "http_build" => http(f, args),
        "explorer_tree" | "explorer_reveal" | "explorer_width" => explorer(f, args),
        _ => None,
    }
}
