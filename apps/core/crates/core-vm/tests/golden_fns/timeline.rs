use core_store::extra::ToolSpan;
use core_vm::derive::timeline::{format_ms, lane_layout, lanes_for, percentile, spans_in_window, ticks, tool_stats};
use serde_json::Value;

use super::rows::rows;
use super::support::{arg, val, Env, Outcome};

pub fn call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        match f {
            "spansInWindow" => {
                let spans: Vec<ToolSpan> = arg(args, 0)?;
                val(spans_in_window(&spans, arg(args, 1)?))
            }
            "laneLayout" => {
                let spans: Vec<ToolSpan> = arg(args, 0)?;
                let refs: Vec<&ToolSpan> = spans.iter().collect();
                val(lane_layout(&refs, arg(args, 1)?, arg(args, 2)?))
            }
            "lanesFor" => {
                let spans: Vec<ToolSpan> = arg(args, 0)?;
                let agents = rows(args, 1)?;
                val(lanes_for(&spans, &agents))
            }
            "percentile" => {
                let list: Vec<f64> = arg(args, 0)?;
                val(percentile(&list, arg(args, 1)?))
            }
            "toolStats" => {
                let spans: Vec<ToolSpan> = arg(args, 0)?;
                let refs: Vec<&ToolSpan> = spans.iter().collect();
                val(tool_stats(&refs, arg(args, 1)?))
            }
            "ticks" => val(ticks(arg(args, 0)?, arg(args, 1)?, arg(args, 2)?)),
            "formatMs" => val(format_ms(arg(args, 0)?)),
            _ => Err(String::new()),
        }
    };
    matches!(f, "spansInWindow" | "laneLayout" | "lanesFor" | "percentile" | "toolStats" | "ticks" | "formatMs").then(run)
}
