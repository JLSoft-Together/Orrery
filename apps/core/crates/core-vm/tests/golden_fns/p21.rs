use core_vm::editor::colors::{css_color, find_colors, from_input_hex, replace_rgb, to_input_hex, Rgb, Rgba};
use core_vm::editor::encoding::{decode_text, detect_line_ending, encode_text, LineEnding, TextEncoding};
use core_vm::editor::minimap::{bands, line_at_fraction, visible_range, MinimapRow, MinimapTone};
use core_vm::editor::outline::{declaration_query, outline};
use core_vm::editor::send_selection::{format_selection, line_range, mask_secrets, SelectionInput};
use core_vm::editor::session::EditorSession;
use core_vm::explorer::entry_name::check_entry_name;
use core_vm::explorer::menu::{is_git_data_path, is_run_config_path, risk_hint_key};
use core_vm::file_icons::{file_icon, file_icon_name, folder_icon, folder_icon_name};
use core_vm::file_links::find::{file_url_to_path, find_links, is_loopback_url, join_path, osc_link_uri};
use core_vm::file_links::wrap::in_links;
use core_vm::json_tree::parse_tree;
use serde_json::{json, Value};

use super::support::{arg, opt_arg, val, Outcome};

fn num(args: &[Value], i: usize) -> Result<f64, String> {
    args.get(i).and_then(Value::as_f64).ok_or_else(|| format!("arg {i}: number"))
}

fn encoding_of(s: &str) -> TextEncoding {
    match s {
        "utf-8-bom" => TextEncoding::Utf8Bom,
        "utf-16-le" => TextEncoding::Utf16Le,
        "utf-16-be" => TextEncoding::Utf16Be,
        _ => TextEncoding::Utf8,
    }
}

fn ending_of(s: &str) -> LineEnding {
    match s {
        "crlf" => LineEnding::Crlf,
        "cr" => LineEnding::Cr,
        _ => LineEnding::Lf,
    }
}

fn tone_of(s: &str) -> MinimapTone {
    match s {
        "match" => MinimapTone::Matched,
        "added" => MinimapTone::Added,
        "removed" => MinimapTone::Removed,
        _ => MinimapTone::Plain,
    }
}

fn tone_name(t: MinimapTone) -> &'static str {
    match t {
        MinimapTone::Plain => "plain",
        MinimapTone::Matched => "match",
        MinimapTone::Added => "added",
        MinimapTone::Removed => "removed",
    }
}

fn colors(f: &str, args: &[Value]) -> Outcome {
    Some(match f {
        "findColors" => (|| val(find_colors(&arg::<String>(args, 0)?, opt_arg::<String>(args, 1)?.as_deref())))(),
        "cssColor" => arg::<Rgba>(args, 0).and_then(|c| val(css_color(&c))),
        "toInputHex" => arg::<Rgba>(args, 0).and_then(|c| val(to_input_hex(&c))),
        "fromInputHex" => arg::<String>(args, 0).and_then(|s| val(from_input_hex(&s))),
        "replaceRgb" => (|| val(replace_rgb(&arg::<String>(args, 0)?, &arg::<Rgb>(args, 1)?, opt_arg::<String>(args, 2)?.as_deref())))(),
        _ => return None,
    })
}

fn send(f: &str, args: &[Value]) -> Outcome {
    Some(match f {
        "lineRange" => (|| val(line_range(num(args, 0)? as usize, num(args, 1)? as usize)))(),
        "maskSecrets" => arg::<String>(args, 0).and_then(|s| val(mask_secrets(&s))),
        "formatSelection" => {
            let o = args.first().cloned().unwrap_or(Value::Null);
            let s = |k: &str| o.get(k).and_then(Value::as_str);
            let n = |k: &str| o.get(k).and_then(Value::as_u64).unwrap_or(0) as usize;
            val(format_selection(&SelectionInput { path: s("path").unwrap_or(""), cwd: s("cwd"), win: o.get("win").and_then(Value::as_bool).unwrap_or(false), from: n("from"), to: n("to"), code: s("code").unwrap_or(""), lang: s("lang") }))
        }
        _ => return None,
    })
}

fn links(f: &str, args: &[Value]) -> Outcome {
    Some(match f {
        "findLinks" => arg::<String>(args, 0).and_then(|t| val(find_links(&t))),
        "fileUrlToPath" => arg::<String>(args, 0).and_then(|t| val(file_url_to_path(&t))),
        "joinPath" => (|| val(join_path(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?)))(),
        "isLoopbackUrl" => arg::<String>(args, 0).and_then(|t| val(is_loopback_url(&t))),
        "oscLinkUri" => arg::<String>(args, 0).and_then(|t| val(osc_link_uri(&t))),
        "inLinks" => (|| val(in_links(&arg::<Vec<String>>(args, 0)?, &arg::<String>(args, 1)?, &arg::<String>(args, 2)?)))(),
        _ => return None,
    })
}

fn icons(f: &str, args: &[Value]) -> Outcome {
    Some(match f {
        "fileIconName" => (|| val(file_icon_name(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?)))(),
        "folderIconName" => arg::<String>(args, 0).and_then(|n| val(folder_icon_name(&n))),
        "fileIcon" => (|| val(file_icon(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?, arg::<bool>(args, 2)?)))(),
        "folderIcon" => (|| val(folder_icon(&arg::<String>(args, 0)?, arg::<bool>(args, 1)?)))(),
        _ => return None,
    })
}

fn explorer(f: &str, args: &[Value]) -> Outcome {
    Some(match f {
        "checkEntryName" => arg::<String>(args, 0).and_then(|n| val(check_entry_name(&n))),
        "isRunConfigPath" => arg::<String>(args, 0).and_then(|n| val(is_run_config_path(&n))),
        "isGitDataPath" => arg::<String>(args, 0).and_then(|n| val(is_git_data_path(&n))),
        "riskHintKey" => arg::<String>(args, 0).and_then(|n| val(risk_hint_key(&n))),
        _ => return None,
    })
}

fn encoding(f: &str, args: &[Value]) -> Outcome {
    Some(match f {
        "decodeText" => arg::<Vec<u8>>(args, 0).and_then(|b| {
            val(decode_text(&b).map(|d| json!({ "text": d.text, "encoding": d.encoding, "lineEnding": d.line_ending, "mixed": d.mixed_endings })))
        }),
        "encodeText" => (|| val(encode_text(&arg::<String>(args, 0)?, encoding_of(&arg::<String>(args, 1)?), ending_of(&arg::<String>(args, 2)?))))(),
        "detectLineEnding" => arg::<String>(args, 0).and_then(|t| {
            let (e, mixed) = detect_line_ending(&t);
            val(json!({ "ending": e, "mixed": mixed }))
        }),
        _ => return None,
    })
}

fn session(f: &str, args: &[Value]) -> Outcome {
    if f != "scenario" {
        return None;
    }
    Some((|| {
        let ops: Vec<Vec<Value>> = arg(args, 0)?;
        let mut s = EditorSession::new();
        let mut out = Vec::new();
        for op in &ops {
            let name = op.first().and_then(Value::as_str).unwrap_or("");
            let n = |i: usize| op.get(i).and_then(Value::as_f64).unwrap_or(0.0);
            let r = match name {
                "edit" => json!(s.edit(n(1))),
                "dueIn" => json!(s.due_in(n(1), n(2))),
                "shouldSave" => json!(s.should_save(n(1), n(2))),
                "begin" => json!(s.begin_save()),
                "finish" => {
                    s.finish_save(n(1) as u64, op.get(2).and_then(Value::as_bool).unwrap_or(false));
                    json!(s.is_dirty())
                }
                "clean" => {
                    s.mark_clean();
                    json!(s.is_dirty())
                }
                other => return Err(format!("unknown op {other}")),
            };
            out.push(r);
        }
        Ok(json!(out))
    })())
}

fn minimap(f: &str, args: &[Value]) -> Outcome {
    Some(match f {
        "bands" => (|| {
            let rows: Vec<(f64, String)> = arg(args, 0)?;
            let rows: Vec<MinimapRow> = rows.into_iter().map(|(l, t)| MinimapRow { length: l as usize, tone: tone_of(&t) }).collect();
            let b = bands(&rows, num(args, 1)? as usize);
            val(b.iter().map(|x| json!({ "first": x.first, "count": x.count, "weight": x.weight, "tone": tone_name(x.tone) })).collect::<Vec<_>>())
        })(),
        "lineAtFraction" => (|| val(line_at_fraction(num(args, 0)?, num(args, 1)? as usize)))(),
        "visibleRange" => (|| {
            let r = visible_range(num(args, 0)? as usize, num(args, 1)?, num(args, 2)?, num(args, 3)? as usize);
            val(json!([r.start, r.end]))
        })(),
        _ => return None,
    })
}

pub fn call(module: &str, f: &str, args: &[Value]) -> Outcome {
    match module {
        "editor_colors" => colors(f, args),
        "editor_send" => send(f, args),
        "editor_outline" => match f {
            "outline" => Some((|| val(outline(&arg::<String>(args, 0)?, opt_arg::<String>(args, 1)?.as_deref())))()),
            "declarationQuery" => Some(arg::<String>(args, 0).and_then(|w| val(declaration_query(&w)))),
            _ => None,
        },
        "file_links" => links(f, args),
        "file_icons" => icons(f, args),
        "explorer_misc" => explorer(f, args),
        "editor_encoding" => encoding(f, args),
        "editor_session" => session(f, args),
        "editor_minimap" => minimap(f, args),
        "json_tree" if f == "parseTree" => Some((|| {
            let r = parse_tree(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?);
            Ok(match r {
                Ok(v) => json!({ "ok": v }),
                Err(_) => json!({ "error": true }),
            })
        })()),
        _ => None,
    }
}
