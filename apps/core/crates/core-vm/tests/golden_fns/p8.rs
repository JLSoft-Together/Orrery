use core_vm::prompts::insert::{plan_insert, InsertTarget};
use core_vm::prompts::legacy::legacy_rows;
use core_vm::prompts::model::{auto_title, base_name, export_text, fits_draft, has_control_chars, looks_secret, normalize_body, parse_import, scope_matches, strip_control_chars, to_prompt_error, SavedPrompt};
use core_vm::prompts::palette::{first_line, palette_rows};
use core_vm::prompts::vars::{expand_vars, used_vars, VarContext};
use core_vm::deepseek::gate::{auto_sync_after_login, deepseek_blocker, setup_steps, DeepSeekStatus};
use core_vm::secret::{group_hits, is_empty_block, is_secret_block, kind_key, without_path, SecretBlock, SecretHit};
use serde::Deserialize;
use serde_json::{json, Value};

use super::support::{arg, opt_arg, val, Outcome};

#[derive(Deserialize)]
struct Draft {
    title: String,
    body: String,
    scope: String,
}

fn text(args: &[Value], i: usize) -> Result<String, String> {
    arg::<String>(args, i)
}

fn prompts(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "fitsDraft" => arg::<Draft>(args, 0).and_then(|d| val(fits_draft(&d.title, &d.body, &d.scope))),
        "autoTitle" => text(args, 0).map(|s| json!(auto_title(&s))),
        "baseName" => text(args, 0).map(|s| json!(base_name(&s))),
        "scopeMatches" => (|| Ok(json!(scope_matches(&text(args, 0)?, opt_arg::<String>(args, 1)?.as_deref()))))(),
        "exportText" => (|| {
            let at = arg::<String>(args, 1)?;
            Ok(json!(export_text(&arg::<Vec<SavedPrompt>>(args, 0)?, &at)))
        })(),
        "parseImport" => val(parse_import(args.first().unwrap_or(&Value::Null))),
        "looksSecret" => text(args, 0).map(|s| json!(looks_secret(&s))),
        "hasControlChars" => text(args, 0).map(|s| json!(has_control_chars(&s))),
        "stripControlChars" => text(args, 0).map(|s| json!(strip_control_chars(&s))),
        "normalizeBody" => text(args, 0).map(|s| json!(normalize_body(&s))),
        "toPromptError" => val(to_prompt_error(args.first().unwrap_or(&Value::Null))),
        "expandVars" => (|| val(expand_vars(&text(args, 0)?, &arg::<VarContext>(args, 1)?)))(),
        "usedVars" => text(args, 0).and_then(|s| val(used_vars(&s))),
        "legacyRows" => opt_arg::<String>(args, 0).and_then(|raw| val(legacy_rows(raw.as_deref()))),
        "paletteRows" => (|| val(palette_rows(&arg::<Vec<SavedPrompt>>(args, 0)?, &text(args, 1)?, opt_arg::<String>(args, 2)?.as_deref())))(),
        "firstLine" => (|| Ok(json!(first_line(&text(args, 0)?, opt_arg::<usize>(args, 1)?.unwrap_or(90)))))(),
        "planInsert" => (|| val(plan_insert(opt_arg::<InsertTarget>(args, 0)?.as_ref(), &text(args, 1)?, &arg::<VarContext>(args, 2)?)))(),
        _ => return None,
    })
}

fn secret(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "isSecretBlock" => Ok(json!(is_secret_block(args.first().unwrap_or(&Value::Null)))),
        "kindKey" => text(args, 0).map(|k| json!(kind_key(&k))),
        "groupHits" => arg::<Vec<SecretHit>>(args, 0).and_then(|h| val(group_hits(&h))),
        "withoutPath" => (|| val(without_path(&arg::<SecretBlock>(args, 0)?, &text(args, 1)?)))(),
        "isEmptyBlock" => arg::<SecretBlock>(args, 0).map(|b| json!(is_empty_block(&b))),
        _ => return None,
    })
}

fn deepseek(f: &str, args: &[Value]) -> Option<Result<Value, String>> {
    Some(match f {
        "deepseekBlocker" => opt_arg::<DeepSeekStatus>(args, 0).and_then(|s| val(deepseek_blocker(s.as_ref()))),
        "setupSteps" => opt_arg::<DeepSeekStatus>(args, 0).and_then(|s| val(setup_steps(s.as_ref()))),
        "autoSyncAfterLogin" => opt_arg::<DeepSeekStatus>(args, 0).map(|s| json!(auto_sync_after_login(s.as_ref()))),
        _ => return None,
    })
}

pub fn call(module: &str, f: &str, args: &[Value]) -> Outcome {
    match module {
        "secret_guard" => secret(f, args),
        "deepseek_gate" => deepseek(f, args),
        "prompt_model" | "prompt_vars" | "legacy_prompts" | "palette_prompts" | "insert_prompt" => prompts(f, args),
        _ => None,
    }
}
