use core_vm::settings::backup::{local_writes, read_reminder, toggle_section, TOKEN_REMINDER_KEY};
use core_vm::settings::bug_report::SEEN_KEY;
use core_vm::settings::{
    can_offer_whats_new, diff_crashes, entries, format_bytes, group_items, is_noise, is_settings_page, load_page, locked_pages, next_entries, over_limit, page_available, page_lock, page_visible, pending_setup, read_seen, resolve_page, search_settings,
    take_legacy_reminders, total_bytes, tour, tour_for, write_seen, BugReportItem, ErrorLog, SettingsEntry, SettingsEnv, SetupItemState, UiErrorGate, WhatsNewGate, NOTIFY_ROWS, SETTINGS_PAGES,
};
use serde_json::{json, Value};

use super::support::{arg, days_from_civil, val, Env, FnTable, Outcome};

type R = Result<Value, String>;

fn env_of(args: &[Value], i: usize) -> SettingsEnv {
    serde_json::from_value(args.get(i).cloned().unwrap_or(Value::Null)).unwrap_or_default()
}

fn s(args: &[Value], i: usize) -> String {
    args.get(i).and_then(Value::as_str).unwrap_or("").to_string()
}

fn flag(args: &[Value], i: usize) -> bool {
    args.get(i).and_then(Value::as_bool).unwrap_or(false)
}

fn strs(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

fn stored(storage: Option<&Value>, key: &str) -> Option<String> {
    FnTable::read(storage?.get("getItem")).and_then(|t| t.get(&[json!(key)]).as_str().map(str::to_string))
}

fn registry(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "resolvePage" => Ok(json!(resolve_page(args.first().and_then(Value::as_str)))),
        "isSettingsPage" => Ok(json!(args.first().and_then(Value::as_str).is_some_and(is_settings_page))),
        "pageVisible" => Ok(json!(page_visible(&s(args, 0), &env_of(args, 1)))),
        "pageAvailable" => Ok(json!(page_available(&s(args, 0), &env_of(args, 1)))),
        "searchSettings" => arg::<Vec<SettingsEntry>>(args, 1).and_then(|all| {
            let table = FnTable::read(args.get(3));
            let t = |k: &str| table.as_ref().and_then(|tb| tb.get(&[json!(k)]).as_str().map(str::to_string)).unwrap_or_default();
            val(search_settings(&s(args, 0), &all, &env_of(args, 2), &t))
        }),
        _ => return None,
    };
    Some(r)
}

fn bug(f: &str, args: &[Value]) -> Option<R> {
    let items = || arg::<Vec<BugReportItem>>(args, 0);
    let n = |i: usize| args.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
    let r = match f {
        "formatBytes" => Ok(json!(format_bytes(n(0), args.get(1).and_then(Value::as_str).unwrap_or("en")))),
        "groupItems" => items().and_then(|i| val(group_items(&i))),
        "totalBytes" => items().map(|i| json!(total_bytes(&i, flag(args, 1)))),
        "overLimit" => Ok(json!(over_limit(n(0), n(1)))),
        "diffCrashes" => items().and_then(|i| {
            let seen: Option<Vec<String>> = args.get(1).and_then(Value::as_array).map(|_| strs(args.get(1)));
            let mut d = diff_crashes(&i, seen.as_deref());
            d.next.sort();
            val(d)
        }),
        "isNoise" => Ok(json!(is_noise(&s(args, 0), args.get(1).and_then(Value::as_str).unwrap_or("")))),
        "readSeen" => Ok(match read_seen(stored(args.first(), SEEN_KEY).as_deref()) {
            Some(mut v) => {
                v.sort();
                json!(v)
            }
            None => Value::Null,
        }),
        _ => return None,
    };
    Some(r)
}

fn backup(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "readReminder" => Ok(json!(read_reminder(stored(args.first(), TOKEN_REMINDER_KEY).as_deref()))),
        "toggleSection" => {
            let mut out = toggle_section(&strs(args.first()), &s(args, 1));
            out.sort();
            Ok(json!(out))
        }
        "writeLocal" => Ok(json!(args.first().and_then(Value::as_object).map_or(0, |m| local_writes(m.iter().map(|(k, v)| (k.as_str(), v))).len()))),
        _ => return None,
    };
    Some(r)
}

fn iso(ms: i64) -> String {
    let days = ms.div_euclid(86_400_000);
    let rem = ms.rem_euclid(86_400_000);
    let mut y = 1970 + days / 366;
    while days_from_civil(y + 1, 1, 1) <= days {
        y += 1;
    }
    let mut m = 1;
    while m < 12 && days_from_civil(y, m + 1, 1) <= days {
        m += 1;
    }
    let d = days - days_from_civil(y, m, 1) + 1;
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z", rem / 3_600_000, rem / 60_000 % 60, rem / 1000 % 60, rem % 1000)
}

fn error_log(steps: &[Value], env: &Env) -> R {
    let at = iso(env.now_ms);
    let mut log = ErrorLog::default();
    let mut out = Vec::new();
    for st in steps {
        let g = |k: &str| st.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        match g("op").as_str() {
            "record" => {
                let kind = st.get("kind").and_then(Value::as_str).unwrap_or("error");
                let stack = strs(st.get("stack"));
                match st.get("repeat").and_then(Value::as_u64) {
                    Some(n) if n > 0 => (0..n).for_each(|i| log.record(&at, kind, &format!("{} {i}", g("message")), &stack)),
                    _ => log.record(&at, kind, &g("message"), &stack),
                }
                out.push(Value::Null);
            }
            "clear" => {
                log.clear();
                out.push(Value::Null);
            }
            "count" => out.push(json!(log.count())),
            _ => out.push(json!(log.text())),
        }
    }
    Ok(json!(out))
}

fn misc(f: &str, args: &[Value], env: &Env) -> Option<R> {
    let r = match f {
        "pageFrom" => {
            let raw = args.first().and_then(Value::as_str);
            let took = take_legacy_reminders(raw);
            Ok(json!({ "load": load_page(raw), "took": took.is_some(), "stored": took.or(raw) }))
        }
        "errorLogScenario" => error_log(args.first().and_then(Value::as_array).map_or(&[][..], Vec::as_slice), env),
        "uiGateScenario" => {
            let start = args.first().and_then(Value::as_f64).unwrap_or(0.0);
            let grace = args.get(1).and_then(Value::as_f64).unwrap_or(3000.0);
            let mut gate = UiErrorGate::new(start, grace);
            let calls = args.get(2).and_then(Value::as_array).cloned().unwrap_or_default();
            Ok(json!(calls.iter().map(|c| gate.allow(c.get("now").and_then(Value::as_f64).unwrap_or(0.0), c.get("message").and_then(Value::as_str).unwrap_or(""))).collect::<Vec<_>>()))
        }
        "writeSeenTo" => {
            let mut uniq: Vec<String> = Vec::new();
            for x in strs(args.first()) {
                if !uniq.contains(&x) {
                    uniq.push(x);
                }
            }
            Ok(json!(write_seen(&uniq)))
        }
        "registryTables" => {
            let mac = flag(args, 0);
            Ok(json!({ "entries": entries(mac), "next": next_entries(mac), "pages": SETTINGS_PAGES, "notifyRows": NOTIFY_ROWS }))
        }
        "tourInfo" => arg::<WhatsNewGate>(args, 2).map(|g| {
            json!({ "tours": { "monitor": tour("monitor"), "workspace": tour("workspace") }, "tourFor": tour_for(&s(args, 0), flag(args, 1)), "offer": can_offer_whats_new(&g) })
        }),
        _ => return None,
    };
    Some(r)
}

pub fn call(module: &str, f: &str, args: &[Value], env: &Env) -> Outcome {
    match module {
        "set_registry" => registry(f, args),
        "set_lock" => match f {
            "pageLock" => Some(val(page_lock(&s(args, 0), &env_of(args, 1)))),
            "lockedPages" => Some(Ok(json!(locked_pages(&strs(args.first()), &env_of(args, 1))))),
            _ => None,
        },
        "set_setup" if f == "pendingSetup" => Some(arg::<Vec<SetupItemState>>(args, 0).map(|i| json!(pending_setup(&i)))),
        "set_bug_report" => bug(f, args),
        "set_backup" => backup(f, args),
        "set_misc" => misc(f, args, env),
        _ => None,
    }
}
