use core_vm::graph::{clamp_lane, extend_graph, flat_rows, graph_width, CommitLink, GraphRow, GraphState};
use serde_json::Value;

use super::support::{arg, out, Env, Outcome};

pub fn call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    match f {
        "extendGraph" => {
            let state: GraphState = match arg(args, 0) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let commits: Vec<CommitLink> = match arg(args, 1) {
                Ok(c) => c,
                Err(e) => return Some(Err(e)),
            };
            out(extend_graph(&state, &commits))
        }
        "clampLane" => match arg::<usize>(args, 0) {
            Ok(i) => out(clamp_lane(i)),
            Err(e) => Some(Err(e)),
        },
        "flatRows" => match arg::<usize>(args, 0) {
            Ok(n) => out(flat_rows(n)),
            Err(e) => Some(Err(e)),
        },
        "graphWidth" => match arg::<Vec<GraphRow>>(args, 0) {
            Ok(rows) => out(graph_width(&rows)),
            Err(e) => Some(Err(e)),
        },
        _ => None,
    }
}
