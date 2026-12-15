use core_vm::remote::connect_check::{is_unknown_check, parse_check, summarize_check, unknown_check, CheckReply, CheckSummary};
use core_vm::remote::connect_flow::{connect_step, find_new_device, is_linked, is_qr_install, is_wizard_open, pair_baseline, reduce_connect, ConnectEvent, ConnectName, ConnectState, PairBaseline};
use core_vm::remote::connect_usb::{abi_hint, best_usb_target, check_device, map_install_error, usb_targets, AdbProbe};
use core_vm::remote::guard::{looks_like_rule, not_me_op, split_rules};
use core_vm::remote::install::{format_size, install_url, is_https_url, parse_saved, parse_state, parse_ticket, relay_app_url, ticket_left_ms};
use core_vm::remote::menu::{pick_for_phone, remote_menu_of, MenuLike};
use core_vm::remote::push::{has_push_phone, parse_send_pane};
use serde_json::{json, Value};

use super::support::{arg, num, opt_arg, val, Env, Outcome};

type R = Result<Value, String>;

fn raw(args: &[Value], i: usize) -> Value {
    args.get(i).cloned().unwrap_or(Value::Null)
}

fn list(args: &[Value], i: usize) -> Result<Vec<Value>, String> {
    Ok(opt_arg::<Vec<Value>>(args, i)?.unwrap_or_default())
}

fn flow(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "reduceConnect" => (|| val(reduce_connect(&arg::<ConnectState>(args, 0)?, &arg::<ConnectEvent>(args, 1)?)))(),
        "connectStep" => arg::<ConnectName>(args, 0).map(|n| json!(connect_step(n))),
        "isWizardOpen" => arg::<ConnectName>(args, 0).map(|n| json!(is_wizard_open(n))),
        "isLinked" => arg::<ConnectName>(args, 0).map(|n| json!(is_linked(n))),
        "isQrInstall" => arg::<ConnectName>(args, 0).map(|n| json!(is_qr_install(n))),
        "pairBaseline" => list(args, 0).and_then(|d| val(pair_baseline(&d))),
        "findNewDevice" => (|| val(find_new_device(&list(args, 0)?, &arg::<PairBaseline>(args, 1)?)))(),
        _ => return None,
    };
    Some(r)
}

fn check(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "parseCheck" => val(parse_check(&raw(args, 0))),
        "summarizeCheck" => arg::<CheckReply>(args, 0).and_then(|r| val(summarize_check(&r))),
        "unknownCheck" => val(unknown_check()),
        "isUnknownCheck" => arg::<CheckSummary>(args, 0).map(|s| json!(is_unknown_check(&s))),
        _ => return None,
    };
    Some(r)
}

fn usb(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "abiHint" => arg::<AdbProbe>(args, 0).and_then(|d| val(abi_hint(&d))),
        "checkDevice" => arg::<AdbProbe>(args, 0).and_then(|d| val(check_device(&d))),
        "usbTargets" => list(args, 0).and_then(|d| val(usb_targets(&d))),
        "bestUsbTarget" => list(args, 0).and_then(|d| val(best_usb_target(&d))),
        "mapInstallError" => arg::<String>(args, 0).and_then(|e| val(map_install_error(&e))),
        _ => return None,
    };
    Some(r)
}

fn guard(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "looksLikeRule" => arg::<String>(args, 0).map(|t| json!(looks_like_rule(&t))),
        "notMeOp" => val(not_me_op(&raw(args, 0))),
        "splitRules" => arg::<String>(args, 0).map(|t| json!(split_rules(&t))),
        _ => return None,
    };
    Some(r)
}

fn install(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "parseState" => val(parse_state(&raw(args, 0))),
        "parseSaved" => val(parse_saved(&raw(args, 0))),
        "parseTicket" => val(parse_ticket(&raw(args, 0))),
        "installUrl" => (|| Ok(json!(install_url(&arg::<String>(args, 0)?, arg(args, 1)?, &arg::<String>(args, 2)?))))(),
        "ticketLeftMs" => (|| Ok(num(ticket_left_ms(arg(args, 0)?, arg(args, 1)?))))(),
        "isHttpsUrl" => arg::<String>(args, 0).map(|t| json!(is_https_url(&t))),
        "relayAppUrl" => opt_arg::<String>(args, 0).map(|u| json!(relay_app_url(u.as_deref()))),
        "formatSize" => arg::<f64>(args, 0).map(|b| json!(format_size(b))),
        _ => return None,
    };
    Some(r)
}

fn menu(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "remoteMenuOf" => opt_arg::<MenuLike>(args, 0).and_then(|e| val(remote_menu_of(e.as_ref()))),
        "pickForPhone" => (|| val(pick_for_phone(opt_arg::<MenuLike>(args, 0)?.as_ref(), &arg::<String>(args, 1)?, arg(args, 2)?)))(),
        _ => return None,
    };
    Some(r)
}

fn push(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "parseSendPane" => val(parse_send_pane(&raw(args, 0))),
        "hasPushPhone" => list(args, 0).map(|d| json!(has_push_phone(&d))),
        _ => return None,
    };
    Some(r)
}

pub fn call(module: &str, f: &str, args: &[Value], _env: &Env) -> Outcome {
    match module {
        "remote_connect_flow" => flow(f, args),
        "remote_connect_check" => check(f, args),
        "remote_connect_usb" => usb(f, args),
        "remote_guard" => guard(f, args),
        "remote_install" => install(f, args),
        "remote_menu" => menu(f, args),
        "remote_push" => push(f, args),
        _ => return None,
    }
    .or_else(|| Some(Err(format!("{module}: unknown fn {f}"))))
}
