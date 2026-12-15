use std::collections::BTreeMap;

use core_vm::devices::a11y::{a11y_check, a11y_counts, a11y_prompt, contrast_ratio, estimate_contrast, is_black, node_ref, A11yFinding, A11yInput, Pixels};
use core_vm::devices::actions::{compare_versions, installed_version, is_older, is_x86_emulator, row_action, ActionContext, DeviceRow};
use core_vm::devices::apk_size::{bar_segments, delta_class, delta_of, fmt_delta, fmt_size, is_apk_path, ApkGroup, ApkGroupDelta, SizeBy};
use core_vm::devices::inspect::{bounds_text, id_name, node_at, node_prompt, node_search, path_to, short_class, DevUiNode};
use core_vm::devices::model::DevPkgVersion;
use core_vm::devices::perf::{comparable, compare_samples, default_base, fmt_delta as perf_delta, fmt_value, perf_prompt, PerfSample, PerfUnit};
use core_vm::devices::ui_test::{density_steps, density_value, font_value, is_launch_uri, is_package_name, launch_rows, short_activity, DevDeepLink, DevUiState};
use serde_json::{json, Value};

use super::agent_tools::{opt_str, R};
use super::support::{arg, opt_arg, val, Env, Outcome};

fn apk(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "barSegments" => (|| val(bar_segments(&arg::<Vec<ApkGroup>>(args, 0)?, arg(args, 1)?)))(),
        "fmtSize" => (|| Ok(json!(fmt_size(arg(args, 0)?, &arg::<String>(args, 1)?))))(),
        "fmtDelta" => (|| Ok(json!(fmt_delta(arg(args, 0)?, &arg::<String>(args, 1)?))))(),
        "deltaOf" => (|| {
            let d = arg::<ApkGroupDelta>(args, 0)?;
            val(delta_of(d.before.as_ref(), d.after.as_ref(), arg::<SizeBy>(args, 1)?))
        })(),
        "deltaClass" => arg::<f64>(args, 0).map(|n| json!(delta_class(n))),
        "isApkPath" => arg::<String>(args, 0).map(|p| json!(is_apk_path(&p))),
        _ => return None,
    };
    Some(r)
}

fn perf(f: &str, args: &[Value]) -> Option<R> {
    let sample = |i: usize| arg::<PerfSample>(args, i);
    let r = match f {
        "compareSamples" => (|| val(compare_samples(&sample(0)?, &sample(1)?)))(),
        "defaultBase" => (|| {
            let list = arg::<Vec<PerfSample>>(args, 0)?;
            val(default_base(&list, &sample(1)?))
        })(),
        "comparable" => (|| {
            let list = arg::<Vec<PerfSample>>(args, 0)?;
            val(comparable(&list, &sample(1)?))
        })(),
        "fmtValue" => (|| Ok(json!(fmt_value(arg(args, 0)?, arg::<PerfUnit>(args, 1)?))))(),
        "fmtDelta" => (|| Ok(json!(perf_delta(arg(args, 0)?, arg::<PerfUnit>(args, 1)?))))(),
        "perfPrompt" => (|| Ok(json!(perf_prompt(&sample(0)?, opt_arg::<PerfSample>(args, 1)?.as_ref()))))(),
        _ => return None,
    };
    Some(r)
}

fn inspect(f: &str, args: &[Value]) -> Option<R> {
    let nodes = || arg::<Vec<DevUiNode>>(args, 0);
    let node = || arg::<DevUiNode>(args, 0);
    let r = match f {
        "nodeAt" => (|| Ok(json!(node_at(&nodes()?, arg(args, 1)?, arg(args, 2)?))))(),
        "idName" => arg::<String>(args, 0).map(|s| json!(id_name(&s))),
        "shortClass" => arg::<String>(args, 0).map(|s| json!(short_class(&s))),
        "boundsText" => arg::<[f64; 4]>(args, 0).map(|b| json!(bounds_text(&b))),
        "pathTo" => (|| Ok(json!(path_to(&nodes()?, arg(args, 1)?))))(),
        "nodeSearch" => node().and_then(|n| val(node_search(&n))),
        "nodePrompt" => (|| Ok(json!(node_prompt(&node()?, &arg::<String>(args, 1)?))))(),
        _ => return None,
    };
    Some(r)
}

fn ui_test(f: &str, args: &[Value]) -> Option<R> {
    let r = match f {
        "densitySteps" => (|| val(density_steps(opt_arg(args, 0)?)))(),
        "densityValue" => arg::<DevUiState>(args, 0).and_then(|s| val(density_value(&s))),
        "fontValue" => arg::<f64>(args, 0).and_then(|s| val(font_value(s))),
        "launchRows" => arg::<Vec<DevDeepLink>>(args, 0).and_then(|a| val(launch_rows(&a))),
        "shortActivity" => (|| Ok(json!(short_activity(&arg::<String>(args, 0)?, opt_str(args, 1).as_deref()))))(),
        "isLaunchUri" => arg::<String>(args, 0).map(|s| json!(is_launch_uri(&s))),
        "isPackageName" => arg::<String>(args, 0).map(|s| json!(is_package_name(&s))),
        _ => return None,
    };
    Some(r)
}

fn a11y(f: &str, args: &[Value]) -> Option<R> {
    let nodes = || arg::<Vec<DevUiNode>>(args, 0);
    let r = match f {
        "a11yCheck" => (|| val(a11y_check(&nodes()?, &arg::<A11yInput>(args, 1)?)))(),
        "a11yCounts" => arg::<Vec<A11yFinding>>(args, 0).and_then(|l| val(a11y_counts(&l))),
        "a11yPrompt" => (|| {
            let hits = opt_arg::<BTreeMap<String, Vec<String>>>(args, 3)?.unwrap_or_default();
            Ok(json!(a11y_prompt(&nodes()?, &arg::<Vec<A11yFinding>>(args, 1)?, &arg::<String>(args, 2)?, &hits)))
        })(),
        "contrastRatio" => (|| Ok(json!(contrast_ratio(arg(args, 0)?, arg(args, 1)?))))(),
        "estimateContrast" => (|| val(estimate_contrast(&arg::<Pixels>(args, 0)?, arg(args, 1)?)))(),
        "isBlack" => arg::<Pixels>(args, 0).map(|p| json!(is_black(&p))),
        "nodeRef" => arg::<DevUiNode>(args, 0).map(|n| json!(node_ref(&n))),
        _ => return None,
    };
    Some(r)
}

fn actions(f: &str, args: &[Value]) -> Option<R> {
    let row = || arg::<DeviceRow>(args, 0);
    let r = match f {
        "compareVersions" => (|| Ok(json!(compare_versions(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?))))(),
        "isOlder" => (|| Ok(json!(is_older(&arg::<String>(args, 0)?, &arg::<String>(args, 1)?))))(),
        "isX86Emulator" => row().map(|r| json!(is_x86_emulator(&r))),
        "installedVersion" => (|| Ok(json!(installed_version(&row()?, opt_arg::<DevPkgVersion>(args, 1)?.as_ref()))))(),
        "rowAction" => (|| val(row_action(&row()?, &arg::<ActionContext>(args, 1)?)))(),
        _ => return None,
    };
    Some(r)
}

pub fn call(module: &str, f: &str, args: &[Value], _env: &Env) -> Outcome {
    match module {
        "dv_apk_size" => apk(f, args),
        "dv_perf" => perf(f, args),
        "dv_inspect" => inspect(f, args),
        "dv_ui_test" => ui_test(f, args),
        "dv_a11y" => a11y(f, args),
        "dv_actions" => actions(f, args),
        _ => return None,
    }
    .or_else(|| Some(Err(format!("{module}: unknown fn {f}"))))
}
