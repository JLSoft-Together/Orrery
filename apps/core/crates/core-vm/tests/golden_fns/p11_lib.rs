use core_store::extra::{ToolStatEntry, ToolStats, UsageHeatmap};
use core_vm::collate::locale_compare;
use core_vm::disk::apps::{filter_apps, format_pct, group_ram, ram_share, AppSort, InstalledApp, RamProc};
use core_vm::disk::build_clean::{busy_in, known_projects, unique_dirs, BuildBusy, ClusterLike};
use core_vm::disk::clean::{age_days, clamp_days, in_project, is_stale, lock_reason, open_roots, preselect, rel_to, under, CategoryPick, CleanItem, OpenSources};
use core_vm::disk::map::{breadcrumbs, format_duration, format_percent, format_size, group_of, is_under, parent_path, top_slices, volume_used_pct, DiskEntry};
use core_vm::disk::organize::{junk_preselect, rule_valid, JunkItem, OrganizeRule};
use core_vm::disk::search::{build_search_query, date_pattern, date_to_ms, format_date_input, has_criteria, mb_to_bytes, months_ago, ms_to_date, parse_date_input, short_path, DiskFilters, DiskMode, SearchCtx};
use core_vm::disk::snap::{clean_compare, clean_metas, clean_schedule, find_row, index_rows, size_sign, sort_by_delta, DiffIndex, DiffRow};
use core_vm::history::heatmap::{heat_grid, heat_level};
use core_vm::history::resume::{filter_sessions, resume_state, ResumeInput, SessionRow};
use core_vm::history::tool_stats::{bar_scale, error_rate, mcp_tool_name, total_calls, unused_items, ExtInventory};
use core_vm::resources::dev_server::{dev_url_label, strip_ansi, urls_in, DevServerDetector};
use core_vm::resources::dev_tools::{base64_decode, base64_encode, count_text, decode_jwt, parse_stamp, pretty_json, url_decode, url_encode};
use core_vm::resources::dev_url::normalize_dev_url;
use serde::Deserialize;
use serde_json::{json, Value};

use super::support::{arg, opt_arg, val, Env, Outcome};

fn fnum(v: Option<&Value>) -> Option<f64> {
    match v? {
        Value::Number(n) => n.as_f64(),
        Value::Object(o) => match o.get("$num").and_then(Value::as_str) {
            Some("NaN") => Some(f64::NAN),
            Some("Infinity") => Some(f64::INFINITY),
            Some("-Infinity") => Some(f64::NEG_INFINITY),
            _ => None,
        },
        _ => None,
    }
}

fn num(args: &[Value], i: usize) -> Result<f64, String> {
    fnum(args.get(i)).ok_or_else(|| format!("arg {i}: number"))
}

fn opt_num(args: &[Value], i: usize) -> Option<f64> {
    fnum(args.get(i))
}

fn opt_bool(args: &[Value], i: usize) -> bool {
    args.get(i).and_then(Value::as_bool).unwrap_or(false)
}

fn set_sorted(mut items: Vec<String>) -> Value {
    items.sort_by(|a, b| locale_compare(&json!(a).to_string(), &json!(b).to_string()));
    json!(items)
}

fn history(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "heatGrid" => opt_arg::<UsageHeatmap>(args, 0).and_then(|h| val(heat_grid(h.as_ref()))),
        "heatLevel" => (|| Ok(json!(heat_level(num(args, 0)?, num(args, 1)?))))(),
        "resumeState" => arg::<ResumeInput>(args, 0).and_then(|i| val(resume_state(&i))),
        "filterSessions" => (|| {
            let rows = arg::<Vec<SessionRow>>(args, 0)?;
            val(filter_sessions(&rows, &arg::<String>(args, 1)?))
        })(),
        "unusedItems" => (|| {
            let status = opt_arg::<ExtInventory>(args, 0)?;
            let stats = opt_arg::<ToolStats>(args, 1)?;
            val(unused_items(status.as_ref(), stats.as_ref()))
        })(),
        "mcpToolName" => arg::<String>(args, 0).map(|s| json!(mcp_tool_name(&s))),
        "errorRate" => arg::<ToolStatEntry>(args, 0).map(|e| json!(error_rate(&e))),
        "barScale" => (|| Ok(json!(bar_scale(num(args, 0)?, num(args, 1)?))))(),
        "totalCalls" => arg::<Vec<ToolStatEntry>>(args, 0).map(|l| json!(total_calls(&l))),
        _ => return None,
    })
}

fn dev_tools(f: &str, args: &[Value], env: &Env) -> Option<Result<Value, String>> {
    Some(match f {
        "base64Encode" => arg::<String>(args, 0).map(|s| json!(base64_encode(&s, opt_bool(args, 1)))),
        "base64Decode" => arg::<String>(args, 0).map(|s| json!(base64_decode(&s))),
        "urlEncode" => arg::<String>(args, 0).map(|s| json!(url_encode(&s))),
        "urlDecode" => arg::<String>(args, 0).map(|s| json!(url_decode(&s, opt_bool(args, 1)))),
        "decodeJwt" => (|| val(decode_jwt(&arg::<String>(args, 0)?, num(args, 1)?)))(),
        "prettyJson" => Ok(json!(pretty_json(args.first().unwrap_or(&Value::Null)))),
        "parseStamp" => arg::<String>(args, 0).and_then(|s| val(parse_stamp(&s, &|u| env.offset_min(u)))),
        "countText" => arg::<String>(args, 0).and_then(|s| val(count_text(&s))),
        _ => return None,
    })
}

fn dev_server(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "scanLog" => arg::<Vec<String>>(args, 0).map(|chunks| {
            let mut d = DevServerDetector::new();
            json!(chunks.iter().map(|c| d.feed(c)).collect::<Vec<_>>())
        }),
        "scanForget" => (|| {
            let chunks = arg::<Vec<String>>(args, 0)?;
            let mut d = DevServerDetector::new();
            let before: Vec<String> = chunks.iter().flat_map(|c| d.feed(c)).collect();
            d.forget(&arg::<String>(args, 1)?);
            Ok(json!({ "before": before, "after": d.feed(&arg::<String>(args, 2)?) }))
        })(),
        "ansiStrip" => arg::<String>(args, 0).map(|s| json!(strip_ansi(&s))),
        "urlsOfLine" => arg::<String>(args, 0).map(|s| json!(urls_in(&s))),
        "normalizeUrl" => arg::<String>(args, 0).map(|s| json!(normalize_dev_url(&s))),
        "urlLabel" => arg::<String>(args, 0).map(|s| json!(dev_url_label(&s))),
        _ => return None,
    })
}

#[derive(Deserialize)]
struct GroupArg {
    #[serde(default)]
    dir: bool,
    #[serde(default)]
    name: String,
    kind: Option<String>,
}

#[derive(Deserialize)]
struct Vol {
    total: f64,
    free: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CtxArg {
    now: f64,
    path: String,
    old_months: i64,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct StaleArg {
    last_touched: Option<f64>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ProjArg {
    path: String,
    project: Option<String>,
}

fn disk_map(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "formatSize" => Ok(json!(format_size(opt_num(args, 0), &opt_arg::<String>(args, 1).ok().flatten().unwrap_or_else(|| "en".into())))),
        "formatDuration" => num(args, 0).map(|m| json!(format_duration(m))),
        "formatPercent" => (|| Ok(json!(format_percent(num(args, 0)?, num(args, 1)?))))(),
        "groupOf" => arg::<GroupArg>(args, 0).and_then(|g| val(group_of(g.dir, &g.name, g.kind.as_deref()))),
        "topSlices" => (|| val(top_slices(&arg::<Vec<DiskEntry>>(args, 0)?, num(args, 1)? as usize, num(args, 2)?)))(),
        "parentPath" => arg::<String>(args, 0).map(|p| json!(parent_path(&p))),
        "breadcrumbs" => arg::<String>(args, 0).and_then(|p| val(breadcrumbs(&p))),
        "isUnder" => (|| Ok(json!(is_under(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?))))(),
        "volumeUsedPct" => arg::<Vol>(args, 0).map(|v| json!(volume_used_pct(v.total, v.free))),
        _ => return None,
    })
}

fn disk_search(f: &str, args: &[Value], env: &Env) -> Option<Result<Value, String>> {
    let off = |u: i64| env.offset_min(u);
    Some(match f {
        "buildSearchQuery" => (|| {
            let mode = arg::<DiskMode>(args, 0)?;
            let filters = arg::<DiskFilters>(args, 1)?;
            let c = arg::<CtxArg>(args, 2)?;
            val(build_search_query(mode, &filters, &SearchCtx { now: c.now, path: &c.path, old_months: c.old_months }, &off))
        })(),
        "hasCriteria" => arg::<DiskFilters>(args, 0).map(|f| json!(has_criteria(&f))),
        "monthsAgo" => (|| Ok(json!(months_ago(num(args, 0)?, num(args, 1)? as i64, &off))))(),
        "dateToMs" => arg::<String>(args, 0).map(|s| json!(date_to_ms(&s, opt_bool(args, 1), &off))),
        "msToDate" => Ok(json!(ms_to_date(opt_num(args, 0), opt_bool(args, 1), &off))),
        "datePattern" => arg::<String>(args, 0).map(|l| json!(date_pattern(&l))),
        "formatDateInput" => arg::<String>(args, 1).map(|l| json!(format_date_input(opt_num(args, 0), &l, opt_bool(args, 2), &off))),
        "parseDateInput" => (|| Ok(json!(parse_date_input(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?, opt_bool(args, 2), &off))))(),
        "mbToBytes" => num(args, 0).map(|m| json!(mb_to_bytes(m))),
        "shortPath" => arg::<String>(args, 0).map(|p| json!(short_path(&p, opt_num(args, 1).map_or(56, |m| m as usize)))),
        _ => return None,
    })
}

fn disk_clean(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "clampDays" => Ok(json!(clamp_days(args.first().unwrap_or(&Value::Null)))),
        "under" => (|| Ok(json!(under(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?))))(),
        "lockReason" => (|| Ok(json!(lock_reason(&arg::<CleanItem>(args, 0)?, &arg::<Vec<String>>(args, 1)?))))(),
        "isStale" => (|| Ok(json!(is_stale(arg::<StaleArg>(args, 0)?.last_touched, num(args, 1)?, num(args, 2)?))))(),
        "preselect" => (|| {
            let set = preselect(&arg::<Vec<CleanItem>>(args, 0)?, &arg::<Vec<CategoryPick>>(args, 1)?, num(args, 2)?, num(args, 3)?, &arg::<Vec<String>>(args, 4)?);
            Ok(set_sorted(set.into_iter().collect()))
        })(),
        "inProject" => (|| {
            let item = arg::<ProjArg>(args, 0)?;
            Ok(json!(in_project(&item.path, item.project.as_deref(), opt_arg::<String>(args, 1)?.as_deref())))
        })(),
        "openRoots" => arg::<OpenSources>(args, 0).map(|s| json!(open_roots(&s))),
        "relTo" => arg::<String>(args, 0).and_then(|p| Ok(json!(rel_to(&p, opt_arg::<String>(args, 1)?.as_deref())))),
        "ageDays" => num(args, 1).map(|now| json!(age_days(opt_num(args, 0), now))),
        _ => return None,
    })
}

fn disk_apps(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "filterApps" => (|| val(filter_apps(&arg::<Vec<InstalledApp>>(args, 0)?, &arg::<String>(args, 1)?, arg::<AppSort>(args, 2)?)))(),
        "groupRam" => arg::<Vec<RamProc>>(args, 0).and_then(|p| val(group_ram(&p))),
        "ramShare" => num(args, 1).map(|t| json!(ram_share(opt_num(args, 0), t))),
        "formatPct" => Ok(json!(format_pct(opt_num(args, 0)))),
        _ => return None,
    })
}

fn index_of(v: &Value) -> Result<DiffIndex, String> {
    serde_json::from_value(v.clone()).map_err(|e| e.to_string())
}

fn disk_snap(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    let first = args.first().unwrap_or(&Value::Null);
    Some(match f {
        "cleanMetas" => val(clean_metas(first)),
        "cleanCompare" => val(clean_compare(first)),
        "cleanSchedule" => val(clean_schedule(first)),
        "sizeSign" => num(args, 0).map(|d| json!(size_sign(d))),
        "indexRows" => arg::<Vec<DiffRow>>(args, 0).and_then(|r| val(index_rows(&r))),
        "findRow" => (|| val(find_row(&index_of(&args[0])?, &arg::<String>(args, 1)?)))(),
        "sortByDelta" => (|| val(sort_by_delta(&arg::<Vec<DiskEntry>>(args, 0)?, &index_of(&args[1])?)))(),
        _ => return None,
    })
}

#[derive(Deserialize)]
struct RuleArg {
    kind: String,
    value: Value,
    folder: Value,
}

fn js_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn disk_misc(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "uniqueDirs" => arg::<Vec<Option<String>>>(args, 0).map(|d| json!(unique_dirs(d.iter().map(Option::as_deref)))),
        "knownProjects" => (|| Ok(json!(known_projects(&arg::<Vec<ClusterLike>>(args, 0)?, &arg::<Vec<String>>(args, 1)?, opt_bool(args, 2)))))(),
        "busyIn" => (|| val(busy_in(&arg::<Vec<BuildBusy>>(args, 0)?, &arg::<String>(args, 1)?)))(),
        "ruleValid" => arg::<RuleArg>(args, 0).map(|r| json!(rule_valid(&OrganizeRule { kind: r.kind, value: js_str(&r.value), folder: js_str(&r.folder) }))),
        "junkPreselect" => arg::<Vec<JunkItem>>(args, 0).map(|i| set_sorted(junk_preselect(&i))),
        _ => return None,
    })
}

pub fn call(module: &str, f: &str, args: &[Value], env: &Env) -> Outcome {
    match module {
        "history_heatmap" | "resume_action" | "tool_stats" => history(f, args),
        "dev_tools" => dev_tools(f, args, env),
        "dev_server" => dev_server(f, args),
        "disk_map" => disk_map(f, args),
        "disk_search" => disk_search(f, args, env),
        "disk_clean" => disk_clean(f, args),
        "disk_apps" => disk_apps(f, args),
        "disk_snap" => disk_snap(f, args),
        "build_clean_lib" | "organize_lib" => disk_misc(f, args),
        _ => None,
    }
}
