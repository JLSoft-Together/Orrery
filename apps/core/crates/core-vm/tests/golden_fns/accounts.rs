use core_vm::accounts::expiry::{login_expiry, parse_expires_at};
use core_vm::accounts::pick::{out_of_quota, pick_account, pick_candidates, PickContext, PickLimit};
use core_vm::accounts::switch_gate::{open_elsewhere, switch_block, SessionOwner, SwitchInput};
use core_vm::accounts::view::{account_of, auto_target, can_auto, chip_label, effective_account, empty_group, limit_pct, near_limit, normalize_group, row_tags, selected_id, show_switcher, signed_in, AccountGroup, AccountInfo, AccountLimit, LimitsByHome};
use serde_json::{json, Value};
use std::collections::BTreeMap;

use super::support::{arg, opt_arg, val, Env, Outcome};

type R = Result<Value, String>;

fn raw(args: &[Value], i: usize) -> Value {
    args.get(i).cloned().unwrap_or(Value::Null)
}

fn now_at(args: &[Value], i: usize, env: &Env) -> Result<f64, String> {
    Ok(opt_arg::<f64>(args, i)?.unwrap_or(env.now_ms as f64))
}

fn view(f: &str, args: &[Value], env: &Env) -> Option<R> {
    let group = || arg::<AccountGroup>(args, 0);
    let limits = || -> Result<LimitsByHome, String> { Ok(opt_arg(args, 1)?.unwrap_or_default()) };
    let r = match f {
        "normalizeGroup" => val(normalize_group(&raw(args, 0))),
        "emptyGroup" => val(empty_group()),
        "showSwitcher" => group().map(|g| json!(show_switcher(&g))),
        "canAuto" => group().map(|g| json!(can_auto(&g))),
        "selectedId" => group().map(|g| json!(selected_id(&g))),
        "signedIn" => group().and_then(|g| val(signed_in(&g))),
        "accountOf" => (|| val(account_of(&group()?, &arg::<String>(args, 1)?)))(),
        "autoTarget" => (|| val(auto_target(&group()?, &limits()?, now_at(args, 2, env)?)))(),
        "effectiveAccount" => (|| val(effective_account(&group()?, &limits()?, now_at(args, 2, env)?)))(),
        "nearLimit" => (|| Ok(json!(near_limit(&group()?, &limits()?, now_at(args, 2, env)?))))(),
        "chipLabel" => (|| val(chip_label(&group()?, &limits()?, now_at(args, 2, env)?)))(),
        "rowTags" => (|| val(row_tags(&arg::<AccountInfo>(args, 0)?, arg(args, 1)?, &opt_arg(args, 2)?.unwrap_or_default(), now_at(args, 3, env)?)))(),
        "limitPct" => arg::<AccountLimit>(args, 0).map(|l| json!(limit_pct(&l))),
        _ => return None,
    };
    Some(r)
}

fn pick(f: &str, args: &[Value], env: &Env) -> Option<R> {
    let r = match f {
        "pickAccount" => arg::<PickContext>(args, 0).and_then(|c| {
            let now = c.now.unwrap_or(env.now_ms as f64);
            val(pick_account(&c, now))
        }),
        "pickCandidates" => arg::<PickContext>(args, 0).and_then(|c| {
            let now = c.now.unwrap_or(env.now_ms as f64);
            val(pick_candidates(&c, now))
        }),
        "outOfQuota" => (|| {
            let a = arg::<AccountInfo>(args, 0)?;
            let ctx = raw(args, 1);
            let limits: BTreeMap<String, PickLimit> = serde_json::from_value(ctx.get("limits").cloned().unwrap_or(json!({}))).map_err(|e| e.to_string())?;
            let hits: Option<BTreeMap<String, Option<f64>>> = match ctx.get("hits") {
                None | Some(Value::Null) => None,
                Some(h) => Some(serde_json::from_value(h.clone()).map_err(|e| e.to_string())?),
            };
            let now = ctx.get("now").and_then(Value::as_f64).unwrap_or(env.now_ms as f64);
            Ok(json!(out_of_quota(&a, &limits, hits.as_ref(), now)))
        })(),
        _ => return None,
    };
    Some(r)
}

fn gate(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "switchBlock" => arg::<SwitchInput>(args, 0).and_then(|i| val(switch_block(&i))),
        "openElsewhere" => (|| Ok(json!(open_elsewhere(&arg::<String>(args, 0)?, opt_arg::<String>(args, 1)?.as_deref(), &arg::<Vec<SessionOwner>>(args, 2)?))))(),
        _ => return None,
    };
    Some(r)
}

fn expiry(f: &str, args: &[Value], env: &Env) -> Option<R> {
    let r = match f {
        "parseExpiresAt" => Ok(parse_expires_at(&raw(args, 0)).map_or(Value::Null, super::support::num)),
        "loginExpiry" => (|| val(login_expiry(raw(args, 0).as_f64(), now_at(args, 1, env)?)))(),
        _ => return None,
    };
    Some(r)
}

pub fn call(module: &str, f: &str, args: &[Value], env: &Env) -> Outcome {
    match module {
        "acct_view" => view(f, args, env),
        "acct_pick" => pick(f, args, env),
        "acct_switch_gate" => gate(f, args),
        "acct_expiry" => expiry(f, args, env),
        _ => return None,
    }
    .or_else(|| Some(Err(format!("{module}: unknown fn {f}"))))
}
