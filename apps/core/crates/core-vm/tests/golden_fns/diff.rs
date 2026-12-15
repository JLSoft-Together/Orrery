use core_vm::diff::{first_changed_line, hunk_patch, parse_unified_diff, read_diff_opts, DiffFile, DiffHunk};
use serde_json::Value;

use super::support::{arg, out, Env, Outcome};

pub fn call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    match f {
        "parseUnifiedDiff" => match arg::<String>(args, 0) {
            Ok(t) => out(parse_unified_diff(&t)),
            Err(e) => Some(Err(e)),
        },
        "hunkPatch" => match (arg::<DiffFile>(args, 0), arg::<DiffHunk>(args, 1)) {
            (Ok(file), Ok(hunk)) => out(hunk_patch(&file, &hunk)),
            (Err(e), _) | (_, Err(e)) => Some(Err(e)),
        },
        "firstChangedLine" => match arg::<DiffFile>(args, 0) {
            Ok(file) => out(first_changed_line(&file)),
            Err(e) => Some(Err(e)),
        },
        "readDiffOpts" => match (arg::<Option<String>>(args, 0), arg::<Option<String>>(args, 1)) {
            (Ok(stored), Ok(old)) => out(read_diff_opts(stored.as_deref(), old.as_deref())),
            (Err(e), _) | (_, Err(e)) => Some(Err(e)),
        },
        _ => None,
    }
}
