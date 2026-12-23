use super::gate::{self, denied};
use super::ipc_git::MODULE;
use super::ipc_wt::{confirm_run, field};
use super::wt_take;
use super::wt_take_undo::TakeUndo;
use crate::{arg, Desk};
use serde_json::json;
use std::sync::Arc;

pub fn register(desk: &mut Desk) {
    let undo = Arc::new(TakeUndo::default());
    let u = undo.clone();
    desk.on(MODULE, "ccm:wt-take", move |ctx, args| {
        let req = arg(args, 0);
        let Ok(repo) = gate::register_repo(ctx, field(req, "dir")) else { return Ok(denied()) };
        if !gate::has_cap(&gate::caps(ctx), "confirmRun") {
            return Ok(denied());
        }
        let delete = field(req, "delete") == &json!(true);
        let trash = gate::has_cap(&gate::caps(ctx), "trash");
        let (mut res, taken) = wt_take::take(&repo, field(req, "from"), field(req, "path"), delete, &|kind, lines, branch, file| confirm_run(ctx, kind, file, branch, lines.to_vec()));
        if let Some(t) = taken {
            let hard = t.before.is_none() && !trash;
            if let Some(token) = u.remember(t) {
                res["undo"] = json!(token);
                if hard {
                    res["undoDeletes"] = json!(true);
                }
            }
        }
        Ok(res)
    });
    desk.on(MODULE, "ccm:wt-take-undo", move |ctx, args| {
        let req = arg(args, 0);
        let Ok(repo) = gate::register_repo(ctx, field(req, "dir")) else { return Ok(denied()) };
        let caps = gate::caps(ctx);
        if !gate::has_cap(&caps, "confirmRun") {
            return Ok(denied());
        }
        let trash = gate::has_cap(&caps, "trash");
        let res = undo.undo(&repo, field(req, "token"), &|p| if trash { gate::trash(ctx, p) } else { std::fs::remove_file(p).map_err(|e| e.to_string()) });
        gate::invalidate(ctx, &repo);
        Ok(res)
    });
}
