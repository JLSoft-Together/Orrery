use core_vm::diff::{connector_path, map_row, mid_row, scroll_top_for, split_model, visible_fragments, Block, DiffFile, Fragment, Side, SplitOpts};
use serde_json::Value;

use super::support::{arg, num, out, Env, Outcome};

pub fn call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    match f {
        "splitModel" => match (arg::<DiffFile>(args, 0), arg::<Vec<Block>>(args, 1), arg::<SplitOpts>(args, 2)) {
            (Ok(file), Ok(blocks), Ok(opts)) => out(split_model(&file, &blocks, &opts)),
            (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => Some(Err(e)),
        },
        "mapRow" => match (arg::<f64>(args, 0), arg::<Vec<Fragment>>(args, 1), arg::<Side>(args, 2)) {
            (Ok(row), Ok(frags), Ok(side)) => Some(Ok(num(map_row(row, &frags, side)))),
            (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => Some(Err(e)),
        },
        "connectorPath" => match (arg::<Fragment>(args, 0), rest(args, 1, 4)) {
            (Ok(f), Ok(n)) => out(connector_path(&f, n[0], n[1], n[2], n[3])),
            (Err(e), _) | (_, Err(e)) => Some(Err(e)),
        },
        "visibleFragments" => match (arg::<Vec<Fragment>>(args, 0), rest(args, 1, 4)) {
            (Ok(frags), Ok(n)) => out(visible_fragments(&frags, n[0], n[1], n[2], n[3])),
            (Err(e), _) | (_, Err(e)) => Some(Err(e)),
        },
        "midRow" => match rest(args, 0, 3) {
            Ok(n) => Some(Ok(num(mid_row(n[0], n[1], n[2])))),
            Err(e) => Some(Err(e)),
        },
        "scrollTopFor" => match rest(args, 0, 3) {
            Ok(n) => Some(Ok(num(scroll_top_for(n[0], n[1], n[2])))),
            Err(e) => Some(Err(e)),
        },
        _ => None,
    }
}

fn rest(args: &[Value], skip: usize, n: usize) -> Result<Vec<f64>, String> {
    let v: Vec<f64> = arg(&[Value::Array(args.iter().skip(skip).cloned().collect())], 0)?;
    if v.len() == n {
        Ok(v)
    } else {
        Err(format!("expected {n} numbers, got {}", v.len()))
    }
}
