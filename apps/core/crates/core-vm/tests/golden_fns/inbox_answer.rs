use core_vm::derive::inbox::InboxItem;
use core_vm::derive::inbox_answer::{clean_answer_text, inbox_answer_plan, option_label, InboxAnswerEntry, MenuKind};
use serde::Deserialize;
use serde_json::Value;

use super::support::{arg, opt_arg, val, Env, Outcome};

#[derive(Deserialize)]
struct KindOnly {
    kind: MenuKind,
}

#[derive(Deserialize)]
struct Opt {
    index: i64,
    label: String,
}

pub fn call(f: &str, args: &[Value], _env: &Env) -> Outcome {
    let run = || -> Result<Value, String> {
        match f {
            "inboxAnswerPlan" => {
                let item: InboxItem = arg(args, 0)?;
                let entry: Option<InboxAnswerEntry> = opt_arg(args, 1)?;
                val(inbox_answer_plan(&item, entry.as_ref(), arg(args, 2)?, true))
            }
            "optionLabel" => {
                let menu: KindOnly = arg(args, 0)?;
                let o: Opt = arg(args, 1)?;
                val(option_label(menu.kind, o.index, &o.label))
            }
            "cleanAnswerText" => val(clean_answer_text(&arg::<String>(args, 0)?)),
            _ => Err(String::new()),
        }
    };
    matches!(f, "inboxAnswerPlan" | "optionLabel" | "cleanAnswerText").then(run)
}
