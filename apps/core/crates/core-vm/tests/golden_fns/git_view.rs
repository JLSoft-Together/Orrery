use std::collections::BTreeSet;

use core_vm::collate::locale_compare;
use core_vm::diff::{text_diff, DiffFile, TEXT_DIFF_CONTEXT};
use core_vm::git_view::{
    absolute_in, blame_rows, can_offer_undo, changes_tree, clamp_percent, default_stash_name, dir_of_rel, file_step_key, git_marks, group_changes, hide_import_changes, image_sides, import_syntax,
    is_image_path, max_columns, path_key, prefix_offsets, read_mode, row_at_offset, same_path, stage_state, staged_count, stash_error_key, stash_title, undo_error_key, uniform_range, window_range,
    BlameData, ChangeEntry, ChangeKind, Mods,
};
use serde_json::{json, Map, Value};

use super::support::{arg, num, opt_arg, parse_iso_ms, val, Env, FnTable, Outcome};

type R = Result<Value, String>;

fn s(args: &[Value], i: usize) -> Result<String, String> {
    arg::<String>(args, i)
}

fn fl(args: &[Value], i: usize) -> f64 {
    args.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN)
}

fn kind_of(v: &Value) -> Result<ChangeKind, String> {
    serde_json::from_value(v.get("kind").cloned().unwrap_or(Value::Null)).map_err(|e| e.to_string())
}

fn str_of<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn offsets(v: &Value) -> Vec<f64> {
    match v {
        Value::Array(a) => a.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect(),
        Value::Object(o) => {
            let mut out = vec![0.0; o.len()];
            for (k, x) in o {
                if let Ok(i) = k.parse::<usize>() {
                    if i < out.len() {
                        out[i] = x.as_f64().unwrap_or(0.0);
                    }
                }
            }
            out
        }
        _ => Vec::new(),
    }
}

fn changes(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "stageState" => {
            let e = args.first().cloned().unwrap_or(Value::Null);
            kind_of(&e).and_then(|k| val(stage_state(k, str_of(&e, "x"), str_of(&e, "y"))))
        }
        "stagedCount" => arg::<Vec<ChangeEntry>>(args, 0).map(|l| json!(staged_count(&l))),
        "groupChanges" => arg::<Vec<ChangeEntry>>(args, 0).and_then(|l| val(group_changes(&l))),
        "absoluteIn" => s(args, 0).and_then(|r| s(args, 1).map(|p| json!(absolute_in(&r, &p)))),
        "dirOfRel" => s(args, 0).map(|p| json!(dir_of_rel(&p))),
        "samePath" => s(args, 0).and_then(|a| s(args, 1).map(|b| json!(same_path(&a, &b, false)))),
        "pathKey" => s(args, 0).map(|p| json!(path_key(&p, false))),
        "gitMarks" => s(args, 0).and_then(|root| {
            let l = arg::<Vec<ChangeEntry>>(args, 1)?;
            let m = git_marks(&root, &l, false);
            let mut dirs: Vec<String> = m.dirs.into_iter().collect();
            dirs.sort_by(|a, b| locale_compare(&json!(a).to_string(), &json!(b).to_string()));
            Ok(json!({ "files": m.files, "dirs": dirs }))
        }),
        "fileStepKey" => {
            let e = args.first().cloned().unwrap_or(Value::Null);
            let b = |k: &str| e.get(k).and_then(Value::as_bool).unwrap_or(false);
            Ok(json!(file_step_key(str_of(&e, "key"), Mods { ctrl: b("ctrlKey"), meta: b("metaKey"), alt: b("altKey"), shift: b("shiftKey") })))
        }
        _ => return None,
    };
    Some(r)
}

fn tree(f: &str, args: &[Value]) -> Option<R> {
    match f {
        "changesTree" => Some(arg::<Vec<ChangeEntry>>(args, 0).and_then(|l| {
            let collapsed: BTreeSet<String> = opt_arg::<Vec<String>>(args, 1)?.unwrap_or_default().into_iter().collect();
            val(changes_tree(&l, &collapsed))
        })),
        _ => None,
    }
}

fn imports(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "hideImportChanges" => arg::<DiffFile>(args, 0).map(|file| {
            let (out, hidden) = hide_import_changes(&file);
            json!({ "file": out, "hidden": hidden })
        }),
        "importSyntax" => s(args, 0).map(|p| match import_syntax(&p) {
            None => Value::Null,
            Some(syn) => {
                let mut o = Map::new();
                o.insert("line".into(), json!({}));
                if syn.has_item() {
                    o.insert("item".into(), json!({}));
                }
                if syn.has_opener() {
                    o.insert("opener".into(), json!({}));
                }
                Value::Object(o)
            }
        }),
        _ => return None,
    };
    Some(r)
}

fn blame(f: &str, args: &[Value], env: &Env) -> Option<R> {
    match f {
        "blameRows" => Some(arg::<BlameData>(args, 0).and_then(|res| {
            let zone = |ms: i64| env.offset_min(ms);
            val(blame_rows(&res, &s(args, 1)?, &s(args, 2)?, &zone))
        })),
        _ => None,
    }
}

fn image(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "isImagePath" => s(args, 0).map(|p| json!(is_image_path(&p))),
        "imageSides" => {
            let e = args.first().cloned().unwrap_or(Value::Null);
            kind_of(&e).and_then(|k| val(image_sides(k, str_of(&e, "path"), e.get("origPath").and_then(Value::as_str))))
        }
        "clampPercent" => Ok(num(clamp_percent(fl(args, 0)))),
        "readMode" => opt_arg::<String>(args, 0).and_then(|m| val(read_mode(m.as_deref()))),
        _ => return None,
    };
    Some(r)
}

fn stash(f: &str, args: &[Value], env: &Env) -> Option<R> {
    let r = match f {
        "defaultStashName" => opt_arg::<String>(args, 0).and_then(|b| {
            let ms = parse_iso_ms(&s(args, 1)?).ok_or("bad date")?;
            let zone = |t: i64| env.offset_min(t);
            Ok(json!(default_stash_name(b.as_deref(), ms, &zone)))
        }),
        "stashTitle" => {
            let e = args.first().cloned().unwrap_or(Value::Null);
            Ok(json!(stash_title(str_of(&e, "message"), e.get("index").and_then(Value::as_i64).unwrap_or(0))))
        }
        "stashErrorKey" => s(args, 0).map(|e| json!(stash_error_key(&e))),
        "undoErrorKey" => s(args, 0).map(|e| json!(undo_error_key(&e))),
        "canOfferUndo" => {
            let c = args.first().cloned().unwrap_or(Value::Null);
            let commit = c.get("hash").and_then(Value::as_str).map(|h| (h, c.get("parents").and_then(Value::as_array).map_or(0, Vec::len)));
            let head = args.get(1).and_then(Value::as_str);
            Ok(json!(can_offer_undo(commit, head, args.get(2).and_then(Value::as_i64).unwrap_or(0), args.get(3).and_then(Value::as_bool).unwrap_or(false))))
        }
        _ => return None,
    };
    Some(r)
}

fn rows(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "prefixOffsets" => {
            let n = args.first().and_then(Value::as_u64).unwrap_or(0) as usize;
            let table = FnTable::read(args.get(1));
            let mut h = |i: usize| table.as_ref().map_or(0.0, |t| t.get(&[json!(i)]).as_f64().unwrap_or(0.0));
            let out = prefix_offsets(n, &mut h);
            Ok(Value::Object(out.iter().enumerate().map(|(i, x)| (i.to_string(), num(*x))).collect()))
        }
        "rowAtOffset" => Ok(json!(row_at_offset(&offsets(args.first().unwrap_or(&Value::Null)), fl(args, 1)))),
        "windowRange" => val(window_range(&offsets(args.first().unwrap_or(&Value::Null)), fl(args, 1), fl(args, 2))),
        "uniformRange" => val(uniform_range(args.first().and_then(Value::as_u64).unwrap_or(0) as usize, fl(args, 1), fl(args, 2), fl(args, 3))),
        "maxColumns" => arg::<Vec<String>>(args, 0).map(|l| json!(max_columns(&l))),
        _ => return None,
    };
    Some(r)
}

fn text(f: &str, args: &[Value]) -> Option<R> {
    match f {
        "textDiff" => Some(s(args, 0).and_then(|a| {
            let b = s(args, 1)?;
            let path = opt_arg::<String>(args, 2)?.unwrap_or_else(|| "file".into());
            let ctx = args.get(3).and_then(Value::as_u64).map_or(TEXT_DIFF_CONTEXT, |c| c as usize);
            let d = text_diff(&a, &b, &path, ctx);
            Ok(json!({ "file": d.file, "identical": d.identical }))
        })),
        _ => None,
    }
}

pub fn call(module: &str, f: &str, args: &[Value], env: &Env) -> Outcome {
    match module {
        "git_changes" => changes(f, args),
        "git_tree" => tree(f, args),
        "diff_imports" => imports(f, args),
        "blame" => blame(f, args, env),
        "image_compare" => image(f, args),
        "stash" => stash(f, args, env),
        "row_window" => rows(f, args),
        "text_diff" => text(f, args),
        _ => None,
    }
}
