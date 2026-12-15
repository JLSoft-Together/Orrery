use core_vm::focus::wrap_index;
use core_vm::shortcuts::{
    app_shortcuts, chord_from_event, chord_id, chord_keys, code_to_token, command_of, default_keys, default_workspace_shortcuts, event_chord_id, format_keys, is_term_palette_chord, key_combo, keys_id, mru_order, mru_start, mru_step, parse_chord, reserved_reason,
    token_to_code, view_shortcuts, Bindings, Chord, KeyLike, PaletteChordEvent, GLOBAL_DEFAULTS,
};
use serde_json::{json, Map, Value};

use super::support::{arg, val, Env, FnTable, Outcome};

type R = Result<Value, String>;

fn flag(args: &[Value], i: usize) -> bool {
    args.get(i).and_then(Value::as_bool).unwrap_or(false)
}

fn strs(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

fn key_like(v: &Value) -> KeyLike {
    let mut k: KeyLike = serde_json::from_value(v.clone()).unwrap_or_default();
    k.alt_graph = FnTable::read(v.get("getModifierState")).is_some_and(|t| t.get(&[json!("AltGraph")]) == json!(true));
    k
}

fn keys_mod(f: &str, args: &[Value]) -> Option<R> {
    let s0 = || args.first().and_then(Value::as_str).unwrap_or("").to_string();
    let r = match f {
        "tokenToCode" => Ok(json!(token_to_code(&s0()))),
        "codeToToken" => Ok(json!(code_to_token(&s0()))),
        "parseChord" => val(parse_chord(&strs(args.first()), flag(args, 1))),
        "chordId" => arg::<Chord>(args, 0).map(|c| json!(chord_id(&c))),
        "keysId" => Ok(json!(keys_id(&strs(args.first()), flag(args, 1)))),
        "chordKeys" => arg::<Chord>(args, 0).map(|c| json!(chord_keys(&c))),
        "chordFromEvent" => val(chord_from_event(&key_like(args.first().unwrap_or(&Value::Null)), flag(args, 1))),
        "eventChordId" => Ok(json!(event_chord_id(&key_like(args.first().unwrap_or(&Value::Null)), flag(args, 1)))),
        _ => return None,
    };
    Some(r)
}

fn mru_mod(f: &str, args: &[Value]) -> Option<R> {
    let n = |i: usize| args.get(i).and_then(Value::as_i64).unwrap_or(0);
    let r = match f {
        "mruOrder" => {
            let table = FnTable::read(args.get(2));
            let stamp = |k: &str| table.as_ref().and_then(|t| t.get(&[json!(k)]).as_f64()).unwrap_or(f64::NAN);
            Ok(json!(mru_order(&strs(args.first()), args.get(1).and_then(Value::as_str), stamp)))
        }
        "mruStart" => Ok(json!(mru_start(n(0), n(1)))),
        "mruStep" => Ok(json!(mru_step(n(0), n(1), n(2)))),
        _ => return None,
    };
    Some(r)
}

fn step(b: &mut Bindings, s: &Value) -> R {
    let mac = s.get("mac").and_then(Value::as_bool).unwrap_or(false);
    let id = s.get("id").and_then(Value::as_str).unwrap_or("");
    let keys = strs(s.get("keys"));
    let action = s.get("action").cloned().unwrap_or(Value::Null);
    let t = action.get("t").and_then(Value::as_str).unwrap_or("");
    let dir = action.get("dir").and_then(Value::as_str);
    let e = || key_like(s.get("e").unwrap_or(&Value::Null));
    match s.get("op").and_then(Value::as_str).unwrap_or("") {
        "set" => val(b.set_binding(id, &keys, mac)),
        "validate" => val(b.validate_binding(id, &keys, mac)),
        "conflict" => Ok(json!(b.find_conflict(id, &keys, mac))),
        "reset" => {
            b.reset_binding(id);
            Ok(Value::Null)
        }
        "resetAll" => {
            b.reset_all();
            Ok(Value::Null)
        }
        "effective" => Ok(json!(b.effective_keys(id, mac))),
        "defaults" => Ok(json!(default_keys(id, mac))),
        "overridden" => Ok(json!(b.is_overridden(id))),
        "available" => Ok(json!(Bindings::available_commands(mac))),
        "commandOf" => Ok(json!(command_of(t, dir))),
        "rebound" => Ok(json!(b.is_rebound(t, dir, mac))),
        "action" => val(b.override_action(&e(), mac)),
        "palette" => Ok(json!(b.override_palette(&e(), mac))),
        "workspace" => val(b.workspace_shortcuts(mac)),
        _ => Ok(Value::Null),
    }
}

fn bindings_mod(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "bindingsScenario" => (|| -> R {
            let raw = args.first().and_then(Value::as_str);
            let mut b = Bindings::load(raw);
            let mut saved = raw.map(str::to_string);
            let mut out = Vec::new();
            for s in args.get(1).and_then(Value::as_array).cloned().unwrap_or_default() {
                out.push(step(&mut b, &s)?);
                if b.take_dirty() {
                    saved = b.stored();
                }
            }
            let ids: Vec<&str> = b.overrides().iter().map(|(k, _)| k.as_str()).collect();
            Ok(json!({ "out": out, "stored": saved, "ids": ids }))
        })(),
        "shortcutTables" => {
            let globals: Map<String, Value> = GLOBAL_DEFAULTS.iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
            Ok(json!({ "app": app_shortcuts(), "view": view_shortcuts(flag(args, 0)), "globals": globals }))
        }
        _ => return None,
    };
    Some(r)
}

pub fn call(module: &str, f: &str, args: &[Value], _env: &Env) -> Outcome {
    match module {
        "sk_keys" => keys_mod(f, args),
        "sk_reserved" if f == "reservedReason" => Some(val(reserved_reason(&strs(args.first()), flag(args, 1)))),
        "sk_defaults" if f == "defaultWorkspaceShortcuts" => Some(val(default_workspace_shortcuts(flag(args, 0)))),
        "sk_mru" => mru_mod(f, args),
        "sk_palette_chord" if f == "isTermPaletteChord" => Some(arg::<PaletteChordEvent>(args, 0).map(|e| json!(is_term_palette_chord(&e, flag(args, 1))))),
        "sk_format" => match f {
            "formatKeys" => Some(Ok(json!(format_keys(&strs(args.first()), flag(args, 1))))),
            "keyCombo" => Some(Ok(json!(key_combo(&strs(args.first()), flag(args, 1))))),
            _ => None,
        },
        "sk_bindings" => bindings_mod(f, args),
        "fx_focus" if f == "wrapIndex" => {
            let n = |i: usize| args.get(i).and_then(Value::as_i64).unwrap_or(0);
            Some(Ok(json!(wrap_index(n(0), n(1), n(2)))))
        }
        _ => None,
    }
}
