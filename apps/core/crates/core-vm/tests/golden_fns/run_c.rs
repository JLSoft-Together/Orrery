use core_vm::devices::app_data::{cell_text, pref_from_input, pref_input, pref_valid, same_pref, schema_prompt, AppDbCell, AppDbTable, PrefEntry, PrefType, PrefValue};
use core_vm::devices::dev_files::{crumbs, fmt_bytes, join_path, parent_of, progress_pct, valid_name};
use core_vm::devices::emulators::{avd_details, avd_state, emulator_key};
use core_vm::devices::merge::{choose, close_names, count_filters, forget_choice, matches_filter, merge_devices, pair_key, parse_choices, same_model, AdbDevice, AvdInfo, DeviceRow, MergeChoices, MergeInput, RowFilter};
use core_vm::run::lib_versions::rows::DepRef;
use core_vm::run::lib_versions::{
    depfile_kind, fixed_all, lib_page, lib_rows, osv_page, parse_gradle_deps, parse_package_json, parse_pubspec, parse_versions_toml, queries_of, range_base, row_vulns, sort_vulns, upgrade_prompt, vuln_map, vuln_queries_of, Dep, LibLookup, LibRow, LibVuln,
    LibVulnLookup, VulnMap,
};
use core_vm::run::release_check::{count_status, fix_prompt, group_findings, ReleaseApp, ReleaseFinding};
use serde_json::{json, Value};

use super::agent_tools::{opt_str, raw, R};
use super::support::{arg, opt_arg, val, Env, FnTable, Outcome};

fn text(args: &[Value]) -> Result<String, String> {
    arg::<String>(args, 0)
}

fn lib_versions(f: &str, args: &[Value]) -> Option<R> {
    let deps = |i: usize| arg::<Vec<Dep>>(args, i);
    let r = match f {
        "depFileKind" => text(args).and_then(|n| val(depfile_kind(&n))),
        "rangeBase" => text(args).and_then(|s| val(range_base(&s))),
        "parseVersionsToml" => text(args).and_then(|t| val(parse_versions_toml(&t))),
        "parseGradleDeps" => text(args).and_then(|t| val(parse_gradle_deps(&t))),
        "parsePubspec" => text(args).and_then(|t| val(parse_pubspec(&t))),
        "parsePackageJson" => text(args).and_then(|t| val(parse_package_json(&t))),
        "libRows" => (|| val(lib_rows(&deps(0)?, opt_arg::<Vec<LibLookup>>(args, 1)?.as_deref())))(),
        "queriesOf" => deps(0).and_then(|d| val(queries_of(&d))),
        "libPage" => (|| val(lib_page(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?, opt_str(args, 2).as_deref())))(),
        "vulnQueriesOf" => deps(0).and_then(|d| val(vuln_queries_of(&d))),
        "vulnMap" => opt_arg::<Vec<LibVulnLookup>>(args, 0).and_then(|l| val(vuln_map(l.as_deref()))),
        "rowVulns" => (|| {
            let map = arg::<VulnMap>(args, 1)?;
            val(row_vulns(&arg::<DepRef>(args, 0)?, &map))
        })(),
        "sortVulns" => arg::<Vec<LibVuln>>(args, 0).and_then(|l| val(sort_vulns(&l))),
        "fixedAll" => arg::<Vec<LibVuln>>(args, 0).and_then(|l| val(fixed_all(&l))),
        "osvPage" => text(args).and_then(|id| val(osv_page(&id))),
        "upgradePrompt" => (|| {
            let vulns = opt_arg::<VulnMap>(args, 2)?.unwrap_or_default();
            val(upgrade_prompt(&arg::<String>(args, 0)?, &arg::<Vec<LibRow>>(args, 1)?, &vulns))
        })(),
        _ => return None,
    };
    Some(r)
}

fn release_check(f: &str, args: &[Value]) -> Option<R> {
    let findings = |i: usize| arg::<Vec<ReleaseFinding>>(args, i);
    let r = match f {
        "groupFindings" => findings(0).and_then(|l| val(group_findings(&l))),
        "countStatus" => findings(0).and_then(|l| val(count_status(&l))),
        "fixPrompt" => (|| {
            let table = FnTable::read(args.get(3));
            let describe = |f: &ReleaseFinding| -> String {
                let input = serde_json::to_value(f).unwrap_or(Value::Null);
                table.as_ref().map_or(Value::Null, |t| t.get(&[input])).as_str().unwrap_or("").to_string()
            };
            val(fix_prompt(&arg::<ReleaseApp>(args, 0)?, &findings(1)?, &arg::<String>(args, 2)?, &describe))
        })(),
        _ => return None,
    };
    Some(r)
}

fn merge(f: &str, args: &[Value]) -> Option<R> {
    let choices = || arg::<MergeChoices>(args, 0);
    let r = match f {
        "mergeDevices" => arg::<MergeInput>(args, 0).and_then(|i| val(merge_devices(&i))),
        "choose" => (|| val(choose(&choices()?, &arg::<String>(args, 1)?, arg(args, 2)?)))(),
        "forgetChoice" => (|| val(forget_choice(&choices()?, &arg::<String>(args, 1)?)))(),
        "pairKey" => (|| Ok(json!(pair_key(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?))))(),
        "parseChoices" => val(parse_choices(opt_str(args, 0).as_deref())),
        "sameModel" => Ok(json!(same_model(opt_str(args, 0).as_deref(), opt_str(args, 1).as_deref()))),
        "closeNames" => (|| Ok(json!(close_names(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?))))(),
        "countFilters" => arg::<Vec<DeviceRow>>(args, 0).and_then(|r| val(count_filters(&r))),
        "matchesFilter" => (|| Ok(json!(matches_filter(&arg::<DeviceRow>(args, 0)?, arg::<RowFilter>(args, 1)?))))(),
        _ => return None,
    };
    Some(r)
}

fn emulators(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "emulatorKey" => arg::<Vec<AdbDevice>>(args, 0).map(|d| json!(emulator_key(&d))),
        "avdDetails" => (|| {
            let table = FnTable::read(args.get(1));
            let label = |n: i64| table.as_ref().map_or(Value::Null, |t| t.get(&[json!(n)])).as_str().unwrap_or("").to_string();
            Ok(json!(avd_details(&arg::<AvdInfo>(args, 0)?, &label)))
        })(),
        "avdState" => (|| val(avd_state(&arg::<AvdInfo>(args, 0)?, &arg::<Vec<String>>(args, 1)?.into_iter().collect())))(),
        _ => return None,
    };
    Some(r)
}

fn app_data(f: &str, args: &[Value]) -> Option<R> {
    let entry = || arg::<PrefEntry>(args, 0);
    let r = match f {
        "schemaPrompt" => (|| Ok(json!(schema_prompt(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?, &arg::<AppDbTable>(args, 2)?))))(),
        "cellText" => arg::<AppDbCell>(args, 0).map(|c| json!(cell_text(&c))),
        "prefInput" => entry().map(|e| json!(pref_input(&e))),
        "prefFromInput" => (|| val(pref_from_input(&entry()?, &arg::<String>(args, 1)?)))(),
        "prefValid" => (|| Ok(json!(pref_valid(arg::<PrefType>(args, 0)?, &arg::<PrefValue>(args, 1)?))))(),
        "samePref" => (|| Ok(json!(same_pref(&arg::<PrefValue>(args, 0)?, &arg::<PrefValue>(args, 1)?))))(),
        _ => return None,
    };
    Some(r)
}

fn dev_files(f: &str, args: &[Value]) -> Option<R> {
    let s = |i: usize| arg::<String>(args, i);
    let r = match f {
        "crumbs" => (|| val(crumbs(&s(0)?, &s(1)?)))(),
        "parentOf" => (|| val(parent_of(&s(0)?, &s(1)?)))(),
        "joinPath" => (|| Ok(json!(join_path(&s(0)?, &s(1)?))))(),
        "validName" => s(0).map(|n| json!(valid_name(&n))),
        "fmtBytes" => arg::<f64>(args, 0).map(|n| json!(fmt_bytes(n))),
        "progressPct" => {
            let p = raw(args, 0);
            let done = p.get("done").and_then(Value::as_f64).unwrap_or(0.0);
            val(progress_pct(done, p.get("total").and_then(Value::as_f64)))
        }
        _ => return None,
    };
    Some(r)
}

pub fn call(module: &str, f: &str, args: &[Value], _env: &Env) -> Outcome {
    let r = match module {
        "run_lib_versions" => lib_versions(f, args),
        "run_release_check" => release_check(f, args),
        "dv_merge" => merge(f, args),
        "dv_emulators" => emulators(f, args),
        "dv_app_data" => app_data(f, args),
        "dv_dev_files" => dev_files(f, args),
        _ => return None,
    };
    Some(r.unwrap_or_else(|| Err(format!("{module}: unknown fn {f}"))))
}
