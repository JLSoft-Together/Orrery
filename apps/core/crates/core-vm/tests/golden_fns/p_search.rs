use core_vm::search::fuzzy::{fuzzy_filter, fuzzy_score, highlight_runs, parse_quick_open, FilterOpts};
use core_vm::search::next::{bucket_of, compare_sessions, cycle_next_scope, group_of_session, in_next_scope, parse_next_prefix, repo_name, session_terms, BucketInput, NextGroup, NextScope, Rankable, SessionBucket, TermSource};
use core_vm::search::palette::{cap, join_path, list_settings, match_files, match_text, parse_prefix, prefix_of, searchable, PaletteMode, Searchable, GROUP_CAP};
use core_vm::settings::registry::{SettingsEntry, SettingsEnv};
use serde::Deserialize;
use serde_json::{json, Value};

use super::agent_tools::calls_of;
use super::support::{arg, opt_arg, val, Outcome};

fn num(args: &[Value], i: usize) -> Result<f64, String> {
    args.get(i).and_then(Value::as_f64).ok_or_else(|| format!("arg {i}: number"))
}

fn flag(args: &[Value], i: usize) -> bool {
    args.get(i).and_then(Value::as_bool).unwrap_or(false)
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FileOpts {
    min: Option<usize>,
    limit: Option<usize>,
}

fn fuzzy(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "fuzzyScore" => (|| val(fuzzy_score(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?)))(),
        "fuzzyFilter" => (|| {
            let items = arg::<Vec<String>>(args, 0)?;
            let opts = opt_arg::<FilterOpts>(args, 2)?.unwrap_or_default();
            val(fuzzy_filter(&items, &arg::<String>(args, 1)?, &opts))
        })(),
        "parseQuickOpen" => arg::<String>(args, 0).and_then(|s| val(parse_quick_open(&s))),
        "highlightRuns" => (|| val(highlight_runs(&arg::<String>(args, 0)?, &arg::<Vec<usize>>(args, 1)?)))(),
        _ => return None,
    })
}

fn palette(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "parsePrefix" => arg::<String>(args, 0).and_then(|q| val(parse_prefix(&q))),
        "prefixOf" => arg::<PaletteMode>(args, 0).map(|m| json!(prefix_of(m).to_string())),
        "searchable" => (|| {
            let label = arg::<String>(args, 0)?;
            let rest: Vec<Option<&str>> = args.iter().skip(1).map(Value::as_str).collect();
            val(searchable(&label, &rest))
        })(),
        "matchText" => (|| val(match_text(&arg::<Vec<Searchable>>(args, 0)?, &arg::<String>(args, 1)?)))(),
        "cap" => (|| val(cap(&arg::<Vec<Value>>(args, 0)?, flag(args, 1), opt_arg::<usize>(args, 2)?.unwrap_or(GROUP_CAP))))(),
        "joinPath" => (|| Ok(json!(join_path(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?))))(),
        "matchFiles" => (|| {
            let files = arg::<Vec<String>>(args, 0)?;
            let o = opt_arg::<FileOpts>(args, 2)?.unwrap_or_default();
            val(match_files(&files, &arg::<String>(args, 1)?, o.min, o.limit))
        })(),
        "listSettings" => (|| {
            let all = arg::<Vec<SettingsEntry>>(args, 0)?;
            let env = arg::<SettingsEnv>(args, 1)?;
            let table = args.get(2).map(calls_of).unwrap_or_default();
            let t = |key: &str| table.iter().find(|(i, _)| i.first().and_then(Value::as_str) == Some(key)).and_then(|(_, o)| o.as_str().map(String::from)).unwrap_or_else(|| key.to_string());
            val(list_settings(&all, &env, &t))
        })(),
        _ => return None,
    })
}

fn next(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "bucketOf" => arg::<BucketInput>(args, 0).and_then(|b| val(bucket_of(&b))),
        "compareSessions" => (|| Ok(json!(compare_sessions(&arg::<Rankable>(args, 0)?, &arg::<Rankable>(args, 1)?))))(),
        "cycleNextScope" => (|| val(cycle_next_scope(arg::<NextScope>(args, 0)?, num(args, 1)? as i32)))(),
        "groupOfSession" => (|| val(group_of_session(arg::<SessionBucket>(args, 0)?, flag(args, 1))))(),
        "inNextScope" => (|| Ok(json!(in_next_scope(arg::<NextGroup>(args, 0)?, arg::<NextScope>(args, 1)?))))(),
        "parseNextPrefix" => arg::<String>(args, 0).and_then(|q| val(parse_next_prefix(&q))),
        "repoName" => opt_arg::<String>(args, 0).map(|c| json!(repo_name(c.as_deref()))),
        "sessionTerms" => arg::<TermSource>(args, 0).map(|s| json!(session_terms(&s))),
        _ => return None,
    })
}

pub fn call(module: &str, f: &str, args: &[Value]) -> Outcome {
    match module {
        "fuzzy" => fuzzy(f, args),
        "palette_search" => palette(f, args),
        "next_palette" => next(f, args),
        _ => None,
    }
}
