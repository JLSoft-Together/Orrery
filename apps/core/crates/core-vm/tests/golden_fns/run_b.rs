use core_vm::run::crash::{crash_blocks, crash_prompt, file_index, frame_file, group_crashes, redact_line, CrashBlock, CrashFrame, CrashGroup, FileIndex, LogLine, OwnFrame};
use core_vm::run::i18n_report::{has_issues, i18n_report_text, i18n_totals, I18nLocale, I18nSet};
use core_vm::run::mcp::is_error_line;
use core_vm::run::memory_doctor::{doctor_prompt, group_findings, MemFinding};
use serde_json::{json, Value};
use std::collections::BTreeMap;

use super::agent_tools::{by_first, calls_of, opt_str, raw, R};
use super::support::{arg, opt_arg, val, Env, Outcome};

fn crash(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "crashBlocks" => arg::<Vec<LogLine>>(args, 0).and_then(|l| val(crash_blocks(&l))),
        "groupCrashes" => arg::<Vec<CrashBlock>>(args, 0).and_then(|b| val(group_crashes(&b))),
        "fileIndex" => arg::<Vec<String>>(args, 0).and_then(|l| val(file_index(&l))),
        "frameFile" => (|| val(frame_file(&arg::<CrashFrame>(args, 0)?, &arg::<FileIndex>(args, 1)?, &arg::<String>(args, 2)?)))(),
        "redactLine" => (|| Ok(json!(redact_line(&arg::<String>(args, 0)?, opt_arg::<usize>(args, 1)?.unwrap_or(300)))))(),
        _ => return None,
    };
    Some(r)
}

fn prompt(f: &str, args: &[Value], env: &Env) -> Option<R> {
    if f != "crashPrompt" {
        return None;
    }
    Some((|| {
        let group = arg::<CrashGroup>(args, 0)?;
        let own = arg::<Vec<OwnFrame>>(args, 1)?;
        let table = calls_of(&raw(args, 2));
        let mention = |p: &str| by_first(&table, p).as_str().unwrap_or("").to_string();
        let at = group.block.at;
        let offset = if env.tz == "Asia/Ho_Chi_Minh" && at < 100_000_000_000 { 480 } else { env.offset_min(at) };
        Ok(json!(crash_prompt(&group, &own, &mention, offset)))
    })())
}

fn mcp(f: &str, args: &[Value]) -> Option<R> {
    match f {
        "isErrorLine" => Some(arg::<LogLine>(args, 0).map(|l| json!(is_error_line(&l)))),
        _ => None,
    }
}

fn doctor(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "groupFindings" => (|| val(group_findings(&arg::<Vec<MemFinding>>(args, 0)?, &arg::<String>(args, 1)?, opt_str(args, 2).as_deref())))(),
        "doctorPrompt" => (|| val(doctor_prompt(&arg::<Vec<MemFinding>>(args, 0)?, &arg::<String>(args, 1)?, opt_str(args, 2).as_deref())))(),
        _ => return None,
    };
    Some(r)
}

fn i18n(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "i18nTotals" => arg::<Vec<I18nSet>>(args, 0).and_then(|s| val(i18n_totals(&s))),
        "hasIssues" => arg::<I18nLocale>(args, 0).map(|l| json!(has_issues(&l))),
        "i18nReportText" => (|| Ok(json!(i18n_report_text(&arg::<Vec<I18nSet>>(args, 0)?, &arg::<BTreeMap<String, String>>(args, 1)?)))) (),
        _ => return None,
    };
    Some(r)
}

pub fn call(module: &str, f: &str, args: &[Value], env: &Env) -> Outcome {
    match module {
        "run_crash" => crash(f, args),
        "run_crash_prompt" => prompt(f, args, env),
        "run_mcp" => mcp(f, args),
        "run_memory_doctor" => doctor(f, args),
        "run_i18n_report" => i18n(f, args),
        _ => return None,
    }
    .or_else(|| Some(Err(format!("{module}: unknown fn {f}"))))
}
